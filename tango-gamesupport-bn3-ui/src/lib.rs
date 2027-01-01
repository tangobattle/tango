//! BN3's saves, as the window shows and edits them: with the tabs that
//! games share, and around its NaviCust MegaMan's style, the EX Code and the
//! bugs. Its markup is in `ui/`.

use std::sync::Arc;
use tango_gamesupport_bn3_dataview::edit::NavicustEdit;
use tango_gamesupport_bn3_dataview::rom::ex_codes::{ExCode, ExCodeBug, ExCodeEffect, EX_CODES};
use tango_gamesupport_bn3_dataview::rom::navicust::NavicustBug;
use tango_gamesupport_bn3_dataview::rom::{is_style, Assets};
use tango_gamesupport_bn3_dataview::save::{Save, Variant};
use tango_gamesupport_common_dataview::model::{Edit, SaveModel};
use tango_gamesupport_common_ui::rules::{self, Problem};
use tango_gamesupport_common_ui::{shared_tabs, words, Choices, Extras, GameUi, Tab};
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

/// The library's Rust (see `ui/lib.slint`).
pub mod markup {
    slint::include_modules!();
}

/// BN3's UI over `model`, if its save is BN3's.
pub fn open(model: &SaveModel) -> Option<Box<dyn GameUi + '_>> {
    Some(Box::new(Ui {
        model,
        save: model.save.as_any().downcast_ref()?,
        assets: model.assets.underlying_any().downcast_ref()?,
    }))
}

struct Ui<'a> {
    model: &'a SaveModel,
    save: &'a Save,
    assets: &'a Assets,
}

fn edit(edit: NavicustEdit) -> Edit {
    Edit::Game(Arc::new(edit))
}

/// The one version style `style` can be had in, if it is one's alone: Ground is
/// White's, and Shadow is Blue's.
fn only_in(style: u8) -> Option<Variant> {
    match style >> 3 {
        5 => Some(Variant::White),
        6 => Some(Variant::Blue),
        _ => None,
    }
}

/// A bug, said, with how far it has gone where it goes further than once.
fn bug(lang: &LanguageIdentifier, bug: NavicustBug, level: u8) -> String {
    use NavicustBug as B;
    let (name, levels) = match bug {
        B::PlayerMovement => ("movement", true),
        B::BattleHpDrain => ("hp", true),
        B::CustomHpDrain => ("custom-hp", true),
        B::PanelChange => ("panel", true),
        B::Buster => ("buster", true),
        B::ModifiedShot => ("shot", true),
        B::CustomGauge => ("gauge", false),
        B::EncounterRate => ("encounters", false),
        B::Support => ("support", false),
        B::BattleResult => ("result", false),
        B::AutoChipUse => ("auto-chips", false),
        B::SwampPanel => ("poison-step", false),
        B::HalveHp => ("half-hp", false),
        B::LoseCustomSlot => ("custom", false),
    };
    let said = t!(lang, "navicust-bug", bug = name, amount = level as i64);
    match levels {
        true => format!("{said} {level}"),
        false => said,
    }
}

impl Ui<'_> {
    fn style_name(&self, style: u8) -> String {
        let name = self.model.assets.style_name(style as usize);
        name.unwrap_or_else(|| format!("#{style}"))
    }

    /// The other version style `style` is had in, if it isn't in this one.
    fn other_version(&self, style: u8) -> Option<Variant> {
        only_in(style).filter(|&only| only != self.save.game_info().variant)
    }

    fn version_name(&self, lang: &LanguageIdentifier, version: Variant) -> String {
        rules::version_name(lang, self.model, version as u8)
    }

    /// The normal style, and each other in each of its elements: this
    /// version's first.
    fn styles(&self, lang: &LanguageIdentifier) -> Choices {
        let now = self.save.style();
        let mut styles: Vec<u8> = (0..0x40).filter(|&style| is_style(style)).collect();
        styles.sort_by_key(|&style| self.other_version(style).is_some());
        let row = |&style: &u8| {
            (
                self.style_name(style),
                style == now,
                edit(NavicustEdit::SetStyle(style)),
            )
        };
        let mut choices = Choices::new(styles.iter().map(row));
        for (row, &style) in choices.rows.iter_mut().zip(&styles) {
            if let Some(version) = self.other_version(style) {
                row.side = self.version_name(lang, version).into();
            } else if !self.save.excess_off_color(style, self.assets).is_empty() {
                row.side = t!(lang, "edit-style-off-color").into();
            }
        }
        choices
    }

    fn ex_code_effect(&self, lang: &LanguageIdentifier, effect: ExCodeEffect) -> String {
        match effect {
            ExCodeEffect::MaxHp(by) => t!(lang, "mod-card-max-hp", amount = by as i64),
            ExCodeEffect::MegaFolder(by) => t!(lang, "mod-card-mega-folder", amount = by as i64),
            ExCodeEffect::GigaFolder(by) => t!(lang, "mod-card-giga-folder", amount = by as i64),
            // (Any other is a program's, which has a name in the game.)
            _ => {
                let part = effect.program().and_then(|at| self.model.assets.navicust_part(at * 4));
                part.and_then(|part| part.name())
                    .unwrap_or_else(|| format!("{effect:?}"))
            }
        }
    }

    fn ex_codes(&self, lang: &LanguageIdentifier) -> Choices {
        let now = self.save.ex_code().map(|code| code.code);
        let said = |code: &ExCode| {
            let effect = self.ex_code_effect(lang, code.effect);
            match code.bug {
                None => effect,
                Some(ExCodeBug::Custom(by)) => format!("{effect} · {}", bug(lang, NavicustBug::LoseCustomSlot, by)),
                Some(ExCodeBug::PoisonPanelStep) => format!("{effect} · {}", bug(lang, NavicustBug::SwampPanel, 1)),
            }
        };
        let none = (
            t!(lang, "edit-ex-code-none"),
            now.is_none(),
            edit(NavicustEdit::SetExCode(None)),
        );
        let codes = EX_CODES.iter().map(|code| {
            let to = edit(NavicustEdit::SetExCode(Some(code.code)));
            (said(code), now == Some(code.code), to)
        });
        Choices::new([none].into_iter().chain(codes))
    }
}

impl GameUi for Ui<'_> {
    fn key(&self) -> &'static str {
        env!("CARGO_PKG_NAME")
    }

    fn tabs(&self) -> Vec<Tab> {
        shared_tabs(self.model, false)
    }

    fn extras(&self, tab: Tab, lang: &LanguageIdentifier) -> Option<Extras> {
        if tab != Tab::Navicust {
            return None;
        }
        let bugs = self.save.bugs();
        let bugs: Vec<String> = bugs.into_iter().map(|(of, level)| bug(lang, of, level)).collect();
        Some(Extras {
            settings: vec![
                (t!(lang, "edit-style"), self.styles(lang)),
                (t!(lang, "edit-ex-code"), self.ex_codes(lang)),
            ],
            bugs: Some(match bugs.is_empty() {
                true => String::new(),
                false => format!("{}: {}", t!(lang, "edit-bugs"), bugs.join(", ")),
            }),
        })
    }

    fn problems(&self, lang: &LanguageIdentifier) -> Vec<Problem> {
        let mut lines = vec![];
        let style = self.save.style();
        if let Some(version) = self.other_version(style) {
            let reason = t!(
                lang,
                "build-violation-chip-other-version",
                other = self.version_name(lang, version),
                version = self.version_name(lang, self.save.game_info().variant)
            );
            lines.push(words::said(lang, &self.style_name(style), reason));
        }
        let parts = self.save.excess_off_color(style, self.assets);
        if !parts.is_empty() {
            let name = |id: u8| {
                let part = self.model.assets.navicust_part(id.into());
                part.and_then(|part| part.name()).unwrap_or_else(|| format!("#{id}"))
            };
            let parts = words::named(parts.into_iter().map(name));
            lines.push(words::said(lang, &parts, t!(lang, "edit-style-off-color")));
        }
        let warning = |line| Problem::warning(Tab::Navicust, line);
        lines.into_iter().map(warning).collect()
    }
}
