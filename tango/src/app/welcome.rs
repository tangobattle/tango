//! The first run: before anything else, where the ROMs go and the nickname
//! to fight by.

#[cfg(not(target_arch = "wasm32"))]
use super::report;
use super::App;
use crate::t;
use slint::ComponentHandle;
use tango_ui::{Control, Screen, Shell};
use tango_window::WelcomeView;

impl App {
    /// Open the first run's questions.
    pub(super) fn welcome(&mut self) {
        self.screen = Screen::Welcome;
        self.ui.global::<Shell>().set_screen(Screen::Welcome);
        self.nav.enter(Screen::Welcome, Control::WelcomeNickname);
        self.show_welcome();
    }

    pub(super) fn show_welcome(&self) {
        if self.screen != Screen::Welcome {
            return;
        }
        let lang = &self.config.language;
        let view = self.ui.global::<WelcomeView>();
        let roms = self.library.catalog.roms.read().len();
        view.set_language(super::settings::language_name(lang).into());
        view.set_folder(self.config.library.roms_path().display().to_string().into());
        view.set_roms(roms as i32);
        view.set_detected(t!(lang, "welcome-step-roms-detected", count = roms as i64).into());
        view.set_scanning(self.scanning);
        view.set_nickname(self.welcome_name.trim().into());
    }

    pub(super) fn activate_welcome(&mut self, id: Control) {
        match id {
            Control::WelcomeLanguage => self.pick_language(),
            // (On a first run the folder may not be there yet: it's made.)
            #[cfg(not(target_arch = "wasm32"))]
            Control::WelcomeFolder => report(
                "open the folder",
                crate::host::open_folder(&self.config.library.roms_path()),
            ),
            // (A page has no folders: the ROMs are picked from the
            // player's own.)
            #[cfg(target_arch = "wasm32")]
            Control::WelcomeFolder => self.add_files(),
            Control::WelcomeRescan => self.rescan(),
            Control::WelcomeContinue => self.welcomed(),
            _ => {}
        }
    }

    /// The nickname, as it is typed; Enter goes on, if it can.
    pub(super) fn edited_welcome(&mut self, text: String, done: bool) {
        self.welcome_name = text;
        self.show_welcome();
        if done {
            self.welcomed();
        }
    }

    /// Done with the questions, if they are answered: on to Play.
    fn welcomed(&mut self) {
        let name = self.welcome_name.trim();
        if name.is_empty() || self.library.catalog.roms.read().is_empty() {
            return;
        }
        self.config.host.nickname = Some(name.to_string());
        self.config.changed("nickname");
        self.config.save(&crate::library::STORAGE);
        self.go_to(Screen::Play);
        self.focus_save();
        self.show();
    }
}
