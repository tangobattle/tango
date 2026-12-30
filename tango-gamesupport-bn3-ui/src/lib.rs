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
use tango_gamesupport_common_ui::{shared_tabs, Choices, Extras, GameUi, Tab};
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

/// Whether style `style` can be had in `variant`: Ground is White's alone, and
/// Shadow is Blue's.
fn is_had_in(style: u8, variant: Variant) -> bool {
    match style >> 3 {
        5 => variant == Variant::White,
        6 => variant == Variant::Blue,
        _ => true,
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
    /// The normal style, and each other in each of its elements.
    fn styles(&self, lang: &LanguageIdentifier) -> Choices {
        let now = self.save.style();
        let had = |&style: &u8| style == now || is_had_in(style, self.save.game_info().variant);
        let styles: Vec<u8> = (0..0x40).filter(|&style| is_style(style)).filter(had).collect();
        let name = |style: u8| {
            let name = self.model.assets.style_name(style as usize);
            name.unwrap_or_else(|| format!("#{style}"))
        };
        let row = |&style: &u8| (name(style), style == now, edit(NavicustEdit::SetStyle(style)));
        let mut choices = Choices::new(styles.iter().map(row));
        for (row, &style) in choices.rows.iter_mut().zip(&styles) {
            if style != now && !self.save.style_takes_parts(style, self.assets) {
                row.enabled = false;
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
}
