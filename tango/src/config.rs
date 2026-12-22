//! The settings, in the file Tango keeps them in.
//!
//! The app reads the part it knows, and writes back into the file, as it
//! finds it then, the library's part and whatever else it changed, so it
//! drops nothing an older or newer Tango keeps there.

use crate::bindings::Mapping;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use tango_library::config::Config as Library;
use tango_library::storage::{self, Storage};
use unic_langid::LanguageIdentifier;

pub struct Config {
    pub library: Library,
    pub language: LanguageIdentifier,
    /// Whether the list of patches is kept up to date.
    pub patch_updates: bool,
    /// The rest of the settings this app knows.
    pub host: Host,
    /// Where they are kept; `None` where that isn't known, or where the
    /// file there couldn't be read: it is left alone then.
    path: Option<PathBuf>,
    /// The keys of `host` changed here, which a save writes.
    changed: BTreeSet<&'static str>,
}

/// How the opponent's screen shows in training.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum OpponentView {
    #[default]
    Off,
    PictureInPicture,
    StackHorizontally,
    StackVertically,
}

impl OpponentView {
    pub const ALL: [OpponentView; 4] = [
        OpponentView::Off,
        OpponentView::PictureInPicture,
        OpponentView::StackHorizontally,
        OpponentView::StackVertically,
    ];
}

/// How a DS's two screens are laid out.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum DsScreenStacking {
    #[default]
    Vertical,
    Horizontal,
    PrimaryOnly,
}

/// Which of a DS's screens comes first.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum DsPrimaryScreen {
    #[default]
    Upper,
    Touch,
}

/// Dark or light.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum ThemeMode {
    Light,
    #[default]
    Dark,
}

/// The color the chrome runs in; the cursor stays gold whatever it is.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum AccentColor {
    #[default]
    TangoGreen,
    MegaManBlue,
    ProtoManRed,
    RollPink,
    GutsManYellow,
    #[serde(alias = "BassGold")]
    BassPurple,
}

impl AccentColor {
    pub const ALL: [AccentColor; 6] = [
        AccentColor::TangoGreen,
        AccentColor::MegaManBlue,
        AccentColor::ProtoManRed,
        AccentColor::RollPink,
        AccentColor::GutsManYellow,
        AccentColor::BassPurple,
    ];
}

/// When a connection goes through a relay.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum RelayMode {
    #[default]
    Auto,
    Always,
    Never,
}

/// What the settings hold beside the library's, by the keys earlier Tangos
/// kept them under.
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Host {
    language: Option<String>,
    enable_patch_autoupdate: bool,
    /// Whether an update can be to a prerelease.
    pub allow_prerelease_upgrades: bool,
    pub nickname: Option<String>,
    pub streamer_mode: bool,
    /// When a replay runs out, the next queued plays.
    pub replay_autoplay_queue: bool,
    /// A replay shows the buttons each side holds.
    pub show_replay_inputs: bool,
    /// A replay runs at least 2× while either side's custom screen is open.
    pub replay_custom_screen_speedup: bool,
    pub fullscreen: bool,
    pub relay_mode: RelayMode,
    pub show_opponent_setup: bool,
    /// A match's build drawers' widths (logical pixels): mine, theirs.
    pub pvp_setup_pane_widths: [f32; 2],
    pub volume: f32,
    pub input_mapping: Mapping,
    #[serde(alias = "show_opponent_pip", deserialize_with = "opponent_view")]
    pub opponent_view: OpponentView,
    pub ds_screen_stacking: DsScreenStacking,
    pub ds_primary_screen: DsPrimaryScreen,
    pub fractional_scaling: bool,
    /// How large the screens are drawn, beside the size that fits them to
    /// the window: 1 is that size.
    #[serde(deserialize_with = "ui_scale")]
    pub ui_scale: f32,
    /// A fight's frame delay, kept within what a match takes.
    #[serde(deserialize_with = "frame_delay")]
    pub frame_delay: u32,
    /// Whether the last fight hid this side's setup.
    pub last_blind_setup: bool,
    pub theme: ThemeMode,
    pub accent: AccentColor,
    /// The filter the picture is scaled up through: "" for none.
    pub video_filter: String,
    /// Whether the picture goes on black instead of the game's art.
    pub hide_emulator_border: bool,
    /// The window's size, as it was last left (logical pixels), unless it
    /// filled the screen; and whether it was maximized.
    pub last_window_size: Option<(f32, f32)>,
    pub last_window_maximized: bool,
    /// Where a fullscreen window was last, so it opens fullscreen on the
    /// same screen (a window's own place isn't kept: on another set of
    /// screens it can land off all of them).
    pub last_window_position: Option<(f32, f32)>,
    /// Set just before the window opens with the size above, and cleared
    /// as it does: still set at a start, the last one never got its
    /// window up (a size too big for the screen it landed on can do
    /// that), so the size is dropped rather than tried again.
    pub window_geometry_unverified: bool,
}

impl Default for Host {
    fn default() -> Host {
        Host {
            language: None,
            enable_patch_autoupdate: true,
            allow_prerelease_upgrades: false,
            nickname: None,
            streamer_mode: false,
            replay_autoplay_queue: true,
            show_replay_inputs: false,
            replay_custom_screen_speedup: false,
            fullscreen: false,
            relay_mode: RelayMode::Auto,
            show_opponent_setup: false,
            pvp_setup_pane_widths: [420.0; 2],
            volume: 1.0,
            input_mapping: Mapping::default(),
            opponent_view: OpponentView::Off,
            ds_screen_stacking: DsScreenStacking::Vertical,
            ds_primary_screen: DsPrimaryScreen::Upper,
            fractional_scaling: false,
            ui_scale: 1.0,
            frame_delay: tango_session::pvp::DEFAULT_FRAME_DELAY,
            last_blind_setup: false,
            theme: ThemeMode::Dark,
            accent: AccentColor::TangoGreen,
            video_filter: String::new(),
            hide_emulator_border: false,
            last_window_size: None,
            last_window_maximized: false,
            last_window_position: None,
            window_geometry_unverified: false,
        }
    }
}

fn ui_scale<'de, D: serde::Deserializer<'de>>(d: D) -> Result<f32, D::Error> {
    // (The nearest offered: an older Tango's went up to 200%.)
    let scale = f32::deserialize(d)?;
    Ok(UI_SCALES
        .into_iter()
        .min_by(|a, b| (a - scale).abs().total_cmp(&(b - scale).abs()))
        .filter(|_| scale.is_finite())
        .unwrap_or(1.0))
}

/// The UI scales offered. (None past 1: the screens are drawn as large as
/// the window lets them be already.)
pub const UI_SCALES: [f32; 6] = [0.5, 0.6, 0.7, 0.8, 0.9, 1.0];

fn frame_delay<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u32, D::Error> {
    Ok(tango_session::pvp::clamp_frame_delay(u32::deserialize(d)?))
}

impl RelayMode {
    /// What a connection is asked: `None` leaves it to the connection.
    pub fn use_relay(self) -> Option<bool> {
        match self {
            RelayMode::Auto => None,
            RelayMode::Always => Some(true),
            RelayMode::Never => Some(false),
        }
    }
}

/// The opponent's view as it is kept, or as it was: a yes or a no to a
/// picture in the picture.
fn opponent_view<'de, D: serde::Deserializer<'de>>(d: D) -> Result<OpponentView, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Kept {
        View(OpponentView),
        Pip(bool),
    }
    Ok(match Kept::deserialize(d)? {
        Kept::View(view) => view,
        Kept::Pip(true) => OpponentView::PictureInPicture,
        Kept::Pip(false) => OpponentView::Off,
    })
}

impl Config {
    #[cfg(desktop)]
    pub fn load(storage: &dyn Storage) -> Config {
        let dirs = directories_next::ProjectDirs::from("net", "n1gp", "Tango");
        let path = dirs.as_ref().map(|d| d.config_dir().join("config.json"));
        // (Linux may have none registered. Not beside the program instead: an
        // AppImage can't be written to.)
        let documents = directories_next::UserDirs::new().map(|u| {
            u.document_dir()
                .map_or_else(|| u.home_dir().join("Documents"), Path::to_path_buf)
        });
        let data = documents.map_or_else(|| "./tango-data".into(), |d| d.join("Tango"));
        let mut config = Config::read(storage, path, data);
        config.library.cache_dir = dirs.map(|d| d.cache_dir().to_path_buf());
        config
    }

    /// On a phone, the app's own folders. (Where they are changes as the app
    /// is updated: the data's is never taken from the settings.)
    #[cfg(phone)]
    pub fn load(storage: &dyn Storage) -> Config {
        let folders = crate::phone::folders();
        let path = folders.settings.join("config.json");
        let mut config = Config::read(storage, Some(path), folders.data.clone());
        config.library.data_path = folders.data;
        config.library.cache_dir = Some(folders.cache);
        config
    }

    /// In a page, the page's store, where Tango's earlier web app kept
    /// them too (see [`crate::web`]).
    #[cfg(target_arch = "wasm32")]
    pub fn load(storage: &dyn Storage) -> Config {
        let path = PathBuf::from(crate::web::CONFIG_PATH);
        Config::read(storage, Some(path), crate::web::DATA_ROOT.into())
    }

    fn read(storage: &dyn Storage, path: Option<PathBuf>, data: PathBuf) -> Config {
        let defaults = || Library::with_data_path(data.clone());
        let language = tango_library::lang::FALLBACK_LANG;
        let fresh = |path| Config {
            library: defaults(),
            language: language.clone(),
            patch_updates: true,
            host: Host::default(),
            path,
            changed: BTreeSet::new(),
        };
        let raw = match path.as_deref().map(|p| storage::read_opt(storage, p)) {
            Some(Ok(Some(raw))) => raw,
            Some(Err(e)) => {
                log::warn!("the settings can't be read and won't be written: {e}");
                return fresh(None);
            }
            Some(Ok(None)) | None => return fresh(path),
        };
        match (
            serde_json::from_slice::<Library>(&raw),
            serde_json::from_slice::<Host>(&raw),
        ) {
            (Ok(library), Ok(host)) => Config {
                library,
                language: host
                    .language
                    .as_deref()
                    .and_then(|l| l.parse().ok())
                    .unwrap_or(language),
                patch_updates: host.enable_patch_autoupdate,
                host,
                path,
                changed: BTreeSet::new(),
            },
            (Err(e), _) | (_, Err(e)) => {
                log::warn!("the settings can't be understood and won't be written: {e}");
                fresh(None)
            }
        }
    }

    pub fn set_language(&mut self, language: LanguageIdentifier) {
        self.host.language = Some(language.to_string());
        self.language = language;
        self.changed("language");
    }

    pub fn set_patch_updates(&mut self, on: bool) {
        self.host.enable_patch_autoupdate = on;
        self.patch_updates = on;
        self.changed("enable_patch_autoupdate");
    }

    /// Say `key` of [`Host`] was changed: the next save writes it.
    pub fn changed(&mut self, key: &'static str) {
        self.changed.insert(key);
    }

    /// Write the library's part back, and what was changed of the rest:
    /// on the writer's thread, in the order they were asked for, so a slow
    /// disk doesn't hold up the window. ([`flush`] waits for them.) In a
    /// page, there and then: its store is memory, kept behind.
    pub fn save(&self, storage: &'static dyn Storage) {
        let Some(path) = &self.path else { return };
        let ours = serde_json::to_value(&self.library);
        let host = serde_json::to_value(&self.host);
        let (Ok(serde_json::Value::Object(ours)), Ok(serde_json::Value::Object(host))) = (ours, host) else {
            log::error!("the settings couldn't be put in writing");
            return;
        };
        let host = host
            .into_iter()
            .filter(|(k, _)| self.changed.contains(k.as_str()))
            .collect();
        #[cfg(target_arch = "wasm32")]
        if let Err(e) = write_into(storage, path, ours, host) {
            log::error!("the settings weren't saved: {e}");
        }
        #[cfg(not(target_arch = "wasm32"))]
        writer().send(Job::Write {
            storage,
            path: path.clone(),
            ours,
            host,
        });
    }
}

/// What the writer's thread is given: settings to merge into the file, or
/// word to send once those before it are written.
#[cfg(not(target_arch = "wasm32"))]
enum Job {
    Write {
        storage: &'static dyn Storage,
        path: PathBuf,
        ours: serde_json::Map<String, serde_json::Value>,
        host: serde_json::Map<String, serde_json::Value>,
    },
    Flush(std::sync::mpsc::Sender<()>),
}

#[cfg(not(target_arch = "wasm32"))]
struct Writer(std::sync::Mutex<std::sync::mpsc::Sender<Job>>);

#[cfg(not(target_arch = "wasm32"))]
impl Writer {
    fn send(&self, job: Job) {
        let _ = self.0.lock().unwrap().send(job);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn writer() -> &'static Writer {
    static WRITER: std::sync::OnceLock<Writer> = std::sync::OnceLock::new();
    WRITER.get_or_init(|| {
        let (send, jobs) = std::sync::mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("config writer".into())
            .spawn(move || {
                for job in jobs {
                    match job {
                        Job::Write {
                            storage,
                            path,
                            ours,
                            host,
                        } => {
                            if let Err(e) = write_into(storage, &path, ours, host) {
                                log::error!("the settings weren't saved: {e}");
                            }
                        }
                        Job::Flush(done) => {
                            let _ = done.send(());
                        }
                    }
                }
            })
            .expect("the config writer's thread");
        Writer(std::sync::Mutex::new(send))
    })
}

/// Wait for the settings asked to be saved to be written (as the app
/// closes).
#[cfg(not(target_arch = "wasm32"))]
pub fn flush() {
    let (done, wait) = std::sync::mpsc::channel();
    writer().send(Job::Flush(done));
    let _ = wait.recv();
}

/// The file as it is now, with the library's part and the host's changed
/// keys over it.
fn write_into(
    storage: &dyn Storage,
    path: &Path,
    ours: serde_json::Map<String, serde_json::Value>,
    host: serde_json::Map<String, serde_json::Value>,
) -> std::io::Result<()> {
    let mut all = match storage::read_opt(storage, path)? {
        Some(raw) => serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(&raw)?,
        None => Default::default(),
    };
    all.extend(ours);
    all.extend(host);
    tango_library::config::save_json(storage, path, &all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tango_library::storage::StdStorage;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tango-config-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// What is written keeps every setting the other app has in the file,
    /// what it changed since this one read it included.
    #[test]
    fn the_other_apps_settings_are_kept() {
        let dir = scratch("keeps");
        let path = dir.join("config.json");
        std::fs::write(
            &path,
            r#"{"language":"ja-JP","volume":0.5,"last_family":"bn6","data_path":"/data"}"#,
        )
        .unwrap();
        let mut config = Config::read(&StdStorage, Some(path.clone()), "/data".into());
        assert_eq!(config.language.to_string(), "ja-JP");
        assert_eq!(config.library.last_family.as_deref(), Some("bn6"));
        std::fs::write(
            &path,
            r#"{"language":"ja-JP","volume":0.8,"last_family":"bn6","data_path":"/data"}"#,
        )
        .unwrap();
        config.library.last_family = Some("bn3".into());
        config.host.opponent_view = OpponentView::StackVertically;
        config.save(&StdStorage);
        flush();
        let back: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(back["volume"], 0.8);
        // (Changed here, but not said to be: not written.)
        assert!(back.get("opponent_view").is_none());
        assert_eq!(back["language"], "ja-JP");
        assert_eq!(back["last_family"], "bn3");
        assert_eq!(back["data_path"], "/data");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// What is said to be changed is written, by its key.
    #[test]
    fn what_was_changed_is_written() {
        let dir = scratch("changed");
        let path = dir.join("config.json");
        std::fs::write(&path, r#"{"show_opponent_pip":true,"volume":0.5}"#).unwrap();
        let mut config = Config::read(&StdStorage, Some(path.clone()), "/data".into());
        assert_eq!(config.host.opponent_view, OpponentView::PictureInPicture);
        config.host.opponent_view = OpponentView::StackHorizontally;
        config.changed("opponent_view");
        config.save(&StdStorage);
        flush();
        let back: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(back["opponent_view"], "StackHorizontally");
        assert_eq!(back["volume"], 0.5);
        assert!(back.get("input_mapping").is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A UI scale read is one offered: an older Tango's larger ones are the
    /// largest now.
    #[test]
    fn a_ui_scale_is_one_offered() {
        let scale = |json: &str| serde_json::from_str::<Host>(json).unwrap().ui_scale;
        assert_eq!(scale("{}"), 1.0);
        assert_eq!(scale(r#"{"ui_scale":1.75}"#), 1.0);
        assert_eq!(scale(r#"{"ui_scale":0.62}"#), 0.6);
        assert_eq!(scale(r#"{"ui_scale":0.1}"#), 0.5);
    }

    /// A file that can't be understood is never written over.
    #[test]
    fn a_broken_file_is_left_alone() {
        let dir = scratch("broken");
        let path = dir.join("config.json");
        std::fs::write(&path, "{not json").unwrap();
        Config::read(&StdStorage, Some(path.clone()), "/data".into()).save(&StdStorage);
        flush();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{not json");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
