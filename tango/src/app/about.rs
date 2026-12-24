//! About, in the settings' place: who made Tango, and the software and the
//! fonts it is made of, each with its license's texts as its package ships
//! them (`build.rs` finds them).

use super::App;
use crate::nav::Direction;
use crate::t;
use slint::{ComponentHandle, ModelRc, VecModel};
use tango_ui::{Control, Screen, Shell};
use tango_window::{AboutView, LicensePart, SettingsView, SoftwareRow};
use tayne::Scroll;

mod licenses {
    include!(concat!(env!("OUT_DIR"), "/licenses.rs"));
}

use licenses::{Software, FONTS, PACKAGES, TEXTS};

#[derive(Default)]
pub(super) struct About {
    /// It is shown.
    open: bool,
    /// The row of the list that is read: the credits, the fonts, the
    /// packages.
    chosen: usize,
}

/// What is on a row of the list; none for the first, the credits.
fn software(row: usize) -> Option<&'static Software> {
    FONTS.iter().chain(PACKAGES).nth(row.checked_sub(1)?)
}

fn rows() -> usize {
    1 + FONTS.len() + PACKAGES.len()
}

/// A license in pieces: each file's name, then its text, a paragraph a
/// piece, its lines as they are.
fn parts(software: &Software) -> Vec<LicensePart> {
    let mut parts = vec![];
    for &(file, text) in software.texts {
        parts.push(LicensePart {
            heading: true,
            text: file.into(),
        });
        let mut paragraph: Vec<&str> = vec![];
        for line in TEXTS[text].lines().map(str::trim_end).chain([""]) {
            if !line.is_empty() {
                paragraph.push(line);
            } else if !paragraph.is_empty() {
                parts.push(LicensePart {
                    heading: false,
                    text: paragraph.join("\n").into(),
                });
                paragraph.clear();
            }
        }
    }
    parts
}

impl App {
    /// About's list, in the language chosen, and what is read of it.
    pub(super) fn show_about(&self) {
        let lang = &self.config.language;
        let credits = SoftwareRow {
            name: t!(lang, "about-credits").into(),
            license: t!(lang, "about-credits-note").into(),
            ..Default::default()
        };
        let row = |s: &Software| SoftwareRow {
            name: s.name.into(),
            version: match s.version {
                "" => t!(lang, "about-font").into(),
                version => version.into(),
            },
            license: match s.license {
                "" => t!(lang, "about-no-license").into(),
                license => license.into(),
            },
            repository: s.repository.into(),
        };
        let list = std::iter::once(credits).chain(FONTS.iter().chain(PACKAGES).map(row));
        let view = self.ui.global::<AboutView>();
        view.set_rows(crate::build_view::list(list.collect()));
        view.set_version(concat!("v", env!("CARGO_PKG_VERSION")).into());
        view.set_credits(crate::markdown::styled(include_str!("../../../CREDITS.md")));
        self.show_software();
    }

    fn show_software(&self) {
        let view = self.ui.global::<AboutView>();
        view.set_chosen(self.about.chosen as i32);
        let parts = software(self.about.chosen).map(parts).unwrap_or_default();
        view.set_parts(ModelRc::new(VecModel::from(parts)));
    }

    /// About, in the settings' place, the focus on the row it was on last.
    pub(super) fn open_about(&mut self) {
        self.about.open = true;
        self.ui.global::<SettingsView>().set_about(true);
        self.nav.focus(Control::AboutList, self.about.chosen as i32);
    }

    /// The settings again, if About is in their place.
    pub(super) fn close_about(&mut self) {
        if std::mem::take(&mut self.about.open) {
            self.ui.global::<Shell>().set_detail(false);
            self.ui.global::<SettingsView>().set_about(false);
        }
    }

    /// Back, in About: from what is read to the list, and from the list to
    /// the settings. False if it isn't shown.
    pub(super) fn about_back(&mut self) -> bool {
        if !self.about.open || self.screen != Screen::Settings {
            return false;
        }
        let shell = self.ui.global::<Shell>();
        let reading = self.reading_software();
        let covered = !self.in_panes() && shell.get_detail();
        if reading || covered {
            shell.set_detail(false);
            self.nav.focus(Control::AboutList, self.about.chosen as i32);
        } else {
            self.close_about();
            self.nav.focus(Control::SettingsAbout, 0);
        }
        true
    }

    /// Whether the focus is on what is read, rather than on the list.
    pub(super) fn reading_software(&self) -> bool {
        matches!(self.over, super::Over::Nothing) && self.nav.focused().is_some_and(|key| key.id == Control::AboutText)
    }

    /// Up or Down on what is read: it scrolls a step.
    pub(super) fn scroll_software(&mut self, dir: Direction) {
        let step = if dir == Direction::Up {
            -Scroll::STEP
        } else {
            Scroll::STEP
        };
        self.nav.scroll(&self.ui, Scroll::By(step));
    }

    /// A row chosen: what it is is read, with the keys where they chose it.
    pub(super) fn choose_software(&mut self, row: usize) {
        self.read_software(row);
        self.show_chosen();
        if !self.nav.pointing() {
            self.nav.focus(Control::AboutText, 0);
        }
    }

    /// Beside the list, what is read is what the focus is on.
    pub(super) fn show_software_seen(&mut self) {
        let row = self.nav.focused().filter(|key| key.id == Control::AboutList);
        if let Some(row) = row.map(|key| key.index as usize) {
            self.read_software(row);
        }
    }

    fn read_software(&mut self, row: usize) {
        if row < rows() && row != self.about.chosen {
            self.about.chosen = row;
            self.show_software();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_has_the_emulators_and_slint_with_their_licenses() {
        let find = |name: &str| {
            PACKAGES
                .iter()
                .find(|p| p.name == name)
                .unwrap_or_else(|| panic!("no {name}"))
        };
        assert!(!find("mgba").texts.is_empty());
        assert!(!find("melonds-sys").texts.is_empty());
        assert!(find("slint").license.contains("GPL-3.0"));
        assert!(!PACKAGES.iter().any(|p| p.name == "tango" || p.name == "tango-ui"));
        assert!(FONTS.iter().all(|f| !f.texts.is_empty()));
    }

    #[test]
    fn a_license_is_its_files_names_over_their_paragraphs() {
        let slint = PACKAGES.iter().find(|p| p.name == "slint").expect("Slint is built in");
        let parts = parts(slint);
        assert!(parts[0].heading);
        assert_eq!(parts.iter().filter(|p| p.heading).count(), slint.texts.len());
        assert!(parts.iter().all(|p| !p.text.is_empty() && !p.text.contains("\n\n")));
    }

    #[test]
    fn the_credits_are_the_lists_first_row() {
        assert!(software(0).is_none());
        assert_eq!(software(1).map(|s| s.name), Some(FONTS[0].name));
        assert!(software(rows() - 1).is_some() && software(rows()).is_none());
    }
}
