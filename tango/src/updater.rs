//! Self-updater: Velopack packages from the project's GitHub releases.
//!
//! Updates happen as the app starts, and never after that:
//!
//!   1. [`startup`] runs first thing in `main`. Run by Velopack's
//!      installer as a hook, it does its part and the process ends there.
//!   2. [`check`] asks GitHub for a newer release with a package on this
//!      build's channel, as the window opens. If there
//!      is none, or GitHub doesn't answer within [`CHECK_TIMEOUT`], the app
//!      goes on.
//!   3. Otherwise the app asks the player whether to install it.
//!      If so, [`Update::install`] downloads the package, Velopack verifies
//!      it, and the app quits ([`Status::Installing`]): Velopack's own
//!      updater waits for it to exit, swaps the new version in, and starts
//!      it.
//!
//! The downloading is ours rather than Velopack's (its `GithubSource`) so
//! that it goes through the system's certificates and proxy. It lands in a
//! staging folder that Velopack reads as a local release feed.
//!
//! Only a packaged app (`win/`, `macos/`, `linux/`) can do any of this; a
//! build run from the source tree asks nothing.

use crate::platform::crash;
use anyhow::Context;
use futures::channel::mpsc;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use velopack::locator::{auto_locate_app_manifest, LocationContext, VelopackLocator};
use velopack::sources::FileSource;
use velopack::{UpdateCheck, UpdateInfo, UpdateManager, UpdateOptions};

// `per_page` trims the response; 10 is plenty, since we only ever act
// on the newest release we can run (the page would have to be
// all-prereleases-newer-than-latest-stable to hide anything from a
// stable-channel user, and then only until the next stable).
const GITHUB_RELEASES_URL: &str = "https://api.github.com/repos/tangobattle/tango/releases?per_page=10";

/// How long the app waits at startup to hear whether there is an update.
const CHECK_TIMEOUT: Duration = Duration::from_secs(5);

/// How long a download may go without receiving anything.
const STALL_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone)]
pub enum Status {
    /// No word on whether there is a newer version: this isn't a packaged
    /// app, or it couldn't be asked.
    Unknown,
    Checking,
    UpToDate,
    /// Waiting for the player to say whether to install it.
    Available {
        update: Arc<Update>,
        /// They already said yes once, and it didn't work.
        failed: bool,
    },
    /// The player would rather not, this time.
    Skipped {
        version: String,
    },
    Downloading {
        version: String,
        percent: u64,
    },
    /// Velopack's updater is waiting for the app to exit.
    Installing {
        version: String,
    },
}

/// The channel to update from: the one with the packages for the system and
/// processor this app was built for (`macos-arm64`, `win-x64`), whichever its
/// own package was on. A Mac's was `macos-universal` up to 5.2.2, and an app
/// from there takes its processor's at its next update.
fn channel(os: &str, arch: &str) -> String {
    let os = match os {
        "windows" => "win",
        os => os,
    };
    let arch = match arch {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        arch => arch,
    };
    format!("{os}-{arch}")
}

/// Velopack's part of process startup. Has to come before anything else in
/// `main`, in the supervisor and the child alike: the installer runs the app
/// as a hook with whatever environment it was itself started in, and on
/// Windows this also gives the process the taskbar identity its shortcuts
/// carry.
pub fn startup() {
    velopack::VelopackApp::build()
        // Velopack relaunches the app in the environment of the process that
        // started the update, which is the supervised child. That launch is a
        // new supervisor, not a child.
        .on_first_run(|_| crash::clear_child_env())
        .on_restarted(|_| crash::clear_child_env())
        // Would install a package left over from an update that failed. The
        // player gets asked again instead.
        .set_auto_apply_on_startup(false)
        .run();
}

/// Look for an update. `None` when this isn't a packaged app, which has
/// nothing to update.
pub fn check(allow_prerelease: bool) -> Option<impl std::future::Future<Output = Status>> {
    let locator = match auto_locate_app_manifest(LocationContext::FromCurrentExe) {
        Ok(locator) => locator,
        Err(e) => {
            log::info!("not a packaged app, so not checking for updates: {e}");
            return None;
        }
    };
    Some(async move {
        let found = tokio::time::timeout(CHECK_TIMEOUT, Update::find(&locator, allow_prerelease))
            .await
            .context("GitHub didn't answer in time")
            .flatten();
        match found {
            Ok(Some(update)) => Status::Available {
                update: Arc::new(update),
                failed: false,
            },
            Ok(None) => Status::UpToDate,
            Err(e) => {
                log::warn!("could not check for updates: {e:?}");
                Status::Unknown
            }
        }
    })
}

#[derive(serde::Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(serde::Deserialize)]
struct GithubRelease {
    tag_name: String,
    assets: Vec<GithubAsset>,
    prerelease: bool,
}

impl GithubRelease {
    fn version(&self) -> Option<semver::Version> {
        self.tag_name.strip_prefix('v')?.parse().ok()
    }

    fn asset(&self, name: &str) -> Option<&GithubAsset> {
        self.assets.iter().find(|a| a.name == name)
    }
}

/// The newest release carrying `feed_name`, which is what says a release has
/// a package for us: each platform's is uploaded as its build finishes.
fn newest_release(releases: Vec<GithubRelease>, feed_name: &str, allow_prerelease: bool) -> Option<GithubRelease> {
    releases
        .into_iter()
        .filter(|r| r.asset(feed_name).is_some())
        .filter_map(|r| Some((r.version()?, r)))
        .filter(|(v, r)| allow_prerelease || !(r.prerelease || !v.pre.is_empty()))
        .max_by(|(a, _), (b, _)| a.cmp(b))
        .map(|(_, r)| r)
}

/// A newer version than this one, ready to be downloaded.
pub struct Update {
    client: reqwest::Client,
    release: GithubRelease,
    manager: UpdateManager,
    info: Box<UpdateInfo>,
    /// What `manager` reads as its release feed.
    staging_dir: PathBuf,
}

impl std::fmt::Debug for Update {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Update").field(&self.version()).finish()
    }
}

impl Update {
    /// The newest version, if this isn't it.
    async fn find(locator: &VelopackLocator, allow_prerelease: bool) -> anyhow::Result<Option<Self>> {
        let client = client()?;
        let releases = client
            .get(GITHUB_RELEASES_URL)
            .header("User-Agent", "tango")
            .send()
            .await?
            .error_for_status()?
            .json::<Vec<GithubRelease>>()
            .await?;
        let channel = channel(std::env::consts::OS, std::env::consts::ARCH);
        let feed_name = format!("releases.{channel}.json");
        let release = newest_release(releases, &feed_name, allow_prerelease)
            .with_context(|| format!("no release has a {feed_name}"))?;

        let staging_dir = locator.get_packages_dir().join("staging");
        tokio::fs::create_dir_all(&staging_dir).await?;
        download(&client, &release, &feed_name, &staging_dir, |_| {}).await?;
        let options = UpdateOptions {
            ExplicitChannel: Some(channel),
            ..Default::default()
        };
        let manager = UpdateManager::new(FileSource::new(&staging_dir), Some(options), None)?;
        Ok(match manager.check_for_updates()? {
            UpdateCheck::UpdateAvailable(info) => Some(Self {
                client,
                release,
                manager,
                info,
                staging_dir,
            }),
            UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty => None,
        })
    }

    pub fn version(&self) -> String {
        self.info.TargetFullRelease.Version.clone()
    }

    /// Download and install the update. The app should quit on
    /// [`Status::Installing`]; if it doesn't get that far, the last status is
    /// [`Status::Available`] again.
    pub fn install(self: Arc<Self>) -> mpsc::UnboundedReceiver<Status> {
        let (tx, statuses) = mpsc::unbounded();
        tokio::spawn(async move {
            let last = match self.download_and_hand_over(&tx).await {
                Ok(()) => Status::Installing {
                    version: self.version(),
                },
                Err(e) => {
                    log::warn!("could not update to v{}: {e:?}", self.version());
                    Status::Available {
                        update: self,
                        failed: true,
                    }
                }
            };
            let _ = tx.unbounded_send(last);
        });
        statuses
    }

    async fn download_and_hand_over(&self, status: &mpsc::UnboundedSender<Status>) -> anyhow::Result<()> {
        let package = &self.info.TargetFullRelease;
        download(
            &self.client,
            &self.release,
            &package.FileName,
            &self.staging_dir,
            |percent| {
                let _ = status.unbounded_send(Status::Downloading {
                    version: self.version(),
                    percent,
                });
            },
        )
        .await?;
        // Checks the package against the feed's hash and takes it out of
        // staging.
        let (manager, info) = (self.manager.clone(), self.info.clone());
        tokio::task::spawn_blocking(move || manager.download_updates(&info, None)).await??;
        // The feed stays, for another try.
        let _ = tokio::fs::remove_file(self.staging_dir.join(&package.FileName)).await;

        // Not silent: it may have to ask for permission to replace the app.
        // The arguments keep a `join` link code across the restart.
        let args = std::env::args_os().skip(1);
        self.manager.wait_exit_then_apply_updates(package, false, true, args)?;
        Ok(())
    }
}

/// On rustls, unlike the rest of the app's HTTP: under Wine, Windows' own TLS
/// takes half a minute to get an answer out of github.com.
///
/// It trusts the system's certificates, which is where an antivirus or a
/// company proxy puts its own, and a bundled set (both are reqwest features):
/// Windows only fetches some of its roots once its own TLS asks for them.
fn client() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder().use_rustls_tls().build()
}

/// Download one of `release`'s assets into `dir`, reporting each whole
/// percent.
async fn download(
    client: &reqwest::Client,
    release: &GithubRelease,
    name: &str,
    dir: &Path,
    progress: impl Fn(u64),
) -> anyhow::Result<()> {
    let asset = release
        .asset(name)
        .with_context(|| format!("{} has no {name}", release.tag_name))?;
    let request = client.get(&asset.browser_download_url).send();
    let mut response = tokio::time::timeout(STALL_TIMEOUT, request)
        .await??
        .error_for_status()?;
    let total = response.content_length().unwrap_or(0);
    let mut file = tokio::fs::File::create(dir.join(name)).await?;
    let mut current = 0;
    let mut percent = 0;
    while let Some(chunk) = tokio::time::timeout(STALL_TIMEOUT, response.chunk()).await?? {
        file.write_all(&chunk).await?;
        current += chunk.len() as u64;
        let now = (current * 100).checked_div(total).unwrap_or(0);
        if now != percent {
            percent = now;
            progress(percent);
        }
    }
    file.flush().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = "releases.win-x64.json";

    fn release(tag: &str, prerelease: bool, assets: &[&str]) -> GithubRelease {
        GithubRelease {
            tag_name: tag.to_owned(),
            prerelease,
            assets: assets
                .iter()
                .map(|name| GithubAsset {
                    name: name.to_string(),
                    browser_download_url: String::new(),
                })
                .collect(),
        }
    }

    fn newest(releases: Vec<GithubRelease>, allow_prerelease: bool) -> Option<String> {
        newest_release(releases, FEED, allow_prerelease).map(|r| r.tag_name)
    }

    /// As the build scripts name them.
    #[test]
    fn each_build_has_a_channel() {
        assert_eq!(channel("macos", "aarch64"), "macos-arm64");
        assert_eq!(channel("macos", "x86_64"), "macos-x64");
        assert_eq!(channel("windows", "x86_64"), "win-x64");
        assert_eq!(channel("windows", "aarch64"), "win-arm64");
        assert_eq!(channel("linux", "x86_64"), "linux-x64");
        assert_eq!(channel("linux", "aarch64"), "linux-arm64");
    }

    #[test]
    fn takes_the_highest_version_not_the_first_listed() {
        let releases = vec![
            release("v5.1.9", false, &[FEED]),
            release("v5.1.10", false, &[FEED]),
            release("nightly", false, &[FEED]),
        ];
        assert_eq!(newest(releases, false).as_deref(), Some("v5.1.10"));
    }

    #[test]
    fn skips_a_release_whose_package_is_not_up_yet() {
        let releases = vec![
            release("v5.1.54", false, &["releases.linux-x64.json"]),
            release("v5.1.53", false, &[FEED]),
        ];
        assert_eq!(newest(releases, false).as_deref(), Some("v5.1.53"));
    }

    #[test]
    fn prereleases_are_opt_in() {
        let releases = || {
            vec![
                release("v5.2.0", true, &[FEED]),
                release("v5.2.0-beta.1", false, &[FEED]),
                release("v5.1.53", false, &[FEED]),
            ]
        };
        assert_eq!(newest(releases(), false).as_deref(), Some("v5.1.53"));
        assert_eq!(newest(releases(), true).as_deref(), Some("v5.2.0"));
    }
}
