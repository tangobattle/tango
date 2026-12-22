//! The app's own updates, asked about as it starts (see `crate::updater`):
//! the question waits for GitHub's answer, then for the player's.

use super::{with, App, Ask, Over};
use crate::nav::Key;
use crate::t;
use crate::updater::Status;
use futures::StreamExt;
use slint::ComponentHandle;
use std::sync::Arc;
use tango_ui::Part;
use tango_ui::{Control, Shell};

impl App {
    /// Look for a newer version, if this app was installed from a package.
    pub(super) fn check_for_update(&mut self) {
        let Some(check) = crate::updater::check(self.config.host.allow_prerelease_upgrades) else {
            return;
        };
        self.update = Status::Checking;
        self.show_update();
        self.after(check, |app, status| {
            app.update = status;
            app.show_update();
        });
    }

    /// Whether the question is up to the player now.
    pub(super) fn update_asked(&self) -> bool {
        matches!(self.update, Status::Available { .. })
    }

    /// The question as the update stands; once nothing is left to ask, it
    /// goes.
    fn show_update(&mut self) {
        let lang = &self.config.language;
        let (title, progress) = match &self.update {
            Status::Checking => (t!(lang, "updater-checking"), 0.0),
            Status::Available { update, failed } => {
                let version = update.version();
                let title = if *failed {
                    t!(lang, "updater-failed", version = version)
                } else {
                    t!(lang, "updater-available", version = version)
                };
                (title, -1.0)
            }
            Status::Downloading { version, percent } => (
                t!(lang, "updater-updating", version = version.clone()),
                *percent as f32 / 100.0,
            ),
            Status::Installing { version } => (t!(lang, "updater-updating", version = version.clone()), 1.0),
            Status::Unknown | Status::UpToDate | Status::Skipped { .. } => {
                if matches!(self.over, Over::Ask(Ask::Update)) {
                    self.close();
                    // (It can close with no control of its own going, and
                    // from outside any key's handling.)
                    self.settle();
                }
                self.show_settings();
                return;
            }
        };
        let asked = self.update_asked();
        let shell = self.ui.global::<Shell>();
        shell.set_ask_title(title.into());
        shell.set_ask_body("".into());
        shell.set_ask_confirm(t!(lang, "updater-update-now").into());
        shell.set_ask_cancel(t!(lang, "updater-not-now").into());
        shell.set_ask_danger(false);
        shell.set_ask_field(false);
        shell.set_ask_ready(true);
        shell.set_ask_error("".into());
        shell.set_ask_progress(progress);
        shell.set_asking(true);
        if !matches!(self.over, Over::Ask(Ask::Update)) {
            // (Whatever else was open gives way.)
            self.close();
            self.over = Over::Ask(Ask::Update);
            self.nav.open(Part::Dialog, Key::new(Control::DialogConfirm, 0));
        } else if asked {
            self.nav.focus(Control::DialogConfirm, 0);
        }
        self.show_hints();
        self.settle();
    }

    /// Yes: the update is downloaded, and the app quits for it to go in.
    pub(super) fn install_update(&mut self) {
        let Status::Available { update, .. } = &self.update else {
            return;
        };
        let update = Arc::clone(update);
        self.update = Status::Downloading {
            version: update.version(),
            percent: 0,
        };
        self.show_update();
        let mut statuses = update.install();
        let me = self.me.clone();
        let follow = async move {
            while let Some(status) = statuses.next().await {
                let installing = matches!(status, Status::Installing { .. });
                with(&me, |app| {
                    app.update = status;
                    app.show_update();
                });
                if installing {
                    // (Velopack's updater waits for the app to exit.)
                    let _ = slint::quit_event_loop();
                    return;
                }
            }
        };
        if let Err(e) = slint::spawn_local(follow) {
            log::error!("nothing follows the update: {e}");
        }
    }

    /// Not now: the app goes on as it is.
    pub(super) fn skip_update(&mut self) {
        let Status::Available { update, .. } = &self.update else {
            return;
        };
        self.update = Status::Skipped {
            version: update.version(),
        };
        self.show_update();
    }

    /// The version readout under About: this one, and the newest if
    /// GitHub said.
    pub(super) fn version_text(&self) -> String {
        let lang = &self.config.language;
        let current = env!("CARGO_PKG_VERSION");
        let mut text = t!(lang, "updater-current-version", version = format!("v{current}"));
        let latest = match &self.update {
            Status::UpToDate => Some(t!(lang, "updater-up-to-date", version = current)),
            Status::Skipped { version } => Some(format!("v{version}")),
            _ => None,
        };
        if let Some(latest) = latest {
            text.push_str("  ·  ");
            text.push_str(&t!(lang, "updater-latest-version", version = latest));
        }
        text
    }
}
