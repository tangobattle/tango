//! The app's own updates, asked about as it starts ([`kickup`], from the
//! project's GitHub releases): the question waits for GitHub's answer, then
//! for the player's. Only an app installed from a release's package has any:
//! a page is always its newest version, iOS's app is brought up to date by
//! what installed it, and a build run from the source tree asks nothing.

use super::{with, App, Ask, Over};
use crate::nav::Key;
use crate::t;
use kickup::Status;
use slint::ComponentHandle;
use std::time::Duration;
use tango_ui::Part;
use tango_ui::{Control, Shell};

/// How often the update is looked in on while something of it goes on.
const POLL_EVERY: Duration = Duration::from_millis(50);

/// Whether there is a newer version of the app, and what of it.
pub(super) struct Update {
    updater: kickup::Updater,
    /// Where it stands, as the player sees it.
    status: Status,
    /// The version the player would rather not have, this time.
    skipped: Option<String>,
    clock: slint::Timer,
}

impl Update {
    pub(super) fn new(prereleases: bool) -> Update {
        let releases = kickup::Config::github("tango", "tangobattle", "tango")
            .prereleases(prereleases)
            // (They keep a `join` link code across the restart.)
            .restart_args(std::env::args_os().skip(1));
        Update {
            updater: kickup::Updater::new(releases),
            status: Status::Idle,
            skipped: None,
            clock: slint::Timer::default(),
        }
    }
}

impl App {
    /// Look for a newer version, if this app has an updater.
    pub(super) fn check_for_update(&mut self) {
        self.update.updater.check();
        self.follow_update();
    }

    /// Show where the update stands, until it waits for the player or
    /// nothing more comes of it.
    fn follow_update(&mut self) {
        let status = self.update.updater.poll();
        let going = matches!(
            status,
            Status::Checking | Status::Downloading { .. } | Status::Installing { .. }
        );
        if !going {
            self.update.clock.stop();
        } else if !self.update.clock.running() {
            let me = self.me.clone();
            self.update
                .clock
                .start(slint::TimerMode::Repeated, POLL_EVERY, move || {
                    with(&me, |app| app.follow_update());
                });
        }
        if status == self.update.status {
            return;
        }
        let quit = matches!(status, Status::Quit { .. });
        self.update.status = status;
        self.show_update();
        if quit {
            // (Velopack's updater waits for the app to exit.)
            let _ = slint::quit_event_loop();
        }
    }

    /// Whether the question is up to the player now.
    pub(super) fn update_asked(&self) -> bool {
        matches!(self.update.status, Status::Available { .. } | Status::Failed { .. })
    }

    /// The question as the update stands; once nothing is left to ask, it
    /// goes.
    fn show_update(&mut self) {
        let lang = &self.config.language;
        let (title, progress) = match &self.update.status {
            Status::Checking => (t!(lang, "updater-checking"), 0.0),
            Status::Available { version } => (t!(lang, "updater-available", version = version.clone()), -1.0),
            Status::Failed { version } => (t!(lang, "updater-failed", version = version.clone()), -1.0),
            Status::Downloading { version, progress } => {
                (t!(lang, "updater-updating", version = version.clone()), *progress)
            }
            Status::Installing { version } | Status::Quit { version } => {
                (t!(lang, "updater-updating", version = version.clone()), 1.0)
            }
            Status::Idle | Status::UpToDate => {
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
        self.update.updater.install();
        self.follow_update();
    }

    /// Not now: the app goes on as it is.
    pub(super) fn skip_update(&mut self) {
        let (Status::Available { version } | Status::Failed { version }) = &self.update.status else {
            return;
        };
        self.update.skipped = Some(version.clone());
        self.update.updater.dismiss();
        self.follow_update();
    }

    /// The version readout under About: this one, and the newest if
    /// GitHub said.
    pub(super) fn version_text(&self) -> String {
        let lang = &self.config.language;
        let current = env!("CARGO_PKG_VERSION");
        let mut text = t!(lang, "updater-current-version", version = format!("v{current}"));
        let latest = match (&self.update.status, &self.update.skipped) {
            (Status::UpToDate, _) => Some(t!(lang, "updater-up-to-date", version = current)),
            (_, Some(version)) => Some(format!("v{version}")),
            _ => None,
        };
        if let Some(latest) = latest {
            text.push_str("  ·  ");
            text.push_str(&t!(lang, "updater-latest-version", version = latest));
        }
        text
    }
}
