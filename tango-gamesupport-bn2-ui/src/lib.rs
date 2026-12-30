//! BN2's saves, as the window shows and edits them: with the tabs that
//! games share, and over its folder MegaMan's style. Its markup is in `ui/`.

use std::sync::Arc;
use tango_gamesupport_bn2_dataview::edit::SetStyle;
use tango_gamesupport_bn2_dataview::rom::is_style;
use tango_gamesupport_bn2_dataview::save::Save;
use tango_gamesupport_common_dataview::model::{Edit, SaveModel};
use tango_gamesupport_common_ui::{shared_tabs, Choices, Extras, GameUi, Tab};
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

/// The library's Rust (see `ui/lib.slint`).
pub mod markup {
    slint::include_modules!();
}

/// BN2's UI over `model`, if its save is BN2's.
pub fn open(model: &SaveModel) -> Option<Box<dyn GameUi + '_>> {
    Some(Box::new(Ui {
        model,
        save: model.save.as_any().downcast_ref()?,
    }))
}

struct Ui<'a> {
    model: &'a SaveModel,
    save: &'a Save,
}

impl GameUi for Ui<'_> {
    fn key(&self) -> &'static str {
        env!("CARGO_PKG_NAME")
    }

    fn tabs(&self) -> Vec<Tab> {
        shared_tabs(self.model, false)
    }

    fn extras(&self, tab: Tab, lang: &LanguageIdentifier) -> Option<Extras> {
        if tab != Tab::Folder {
            return None;
        }
        let styles = (0..0x40).filter(|&style| is_style(style)).map(|style| {
            let name = self.model.assets.style_name(style as usize);
            let name = name.unwrap_or_else(|| format!("#{style}"));
            (
                name,
                style as usize == self.save.style(),
                Edit::Game(Arc::new(SetStyle(style))),
            )
        });
        Some(Extras {
            settings: vec![(t!(lang, "edit-style"), Choices::new(styles))],
            bugs: None,
        })
    }
}
