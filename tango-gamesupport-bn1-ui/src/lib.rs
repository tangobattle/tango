//! BN1's saves, as the window shows and edits them: with the tabs that
//! games share, and over its folder MegaMan's armor. Its markup is in `ui/`.

use std::sync::Arc;
use tango_gamesupport_bn1_dataview::edit::SetArmor;
use tango_gamesupport_bn1_dataview::rom::Assets;
use tango_gamesupport_bn1_dataview::save::{Save, ARMORS};
use tango_gamesupport_common_dataview::model::{Edit, SaveModel};
use tango_gamesupport_common_ui::{shared_tabs, Choices, Extras, GameUi, Tab};
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

/// The library's Rust (see `ui/lib.slint`).
pub mod markup {
    slint::include_modules!();
}

/// BN1's UI over `model`, if its save is BN1's.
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
        let armors = ARMORS.map(|armor| {
            let name = self.assets.armor_name(armor).unwrap_or_else(|| format!("#{armor}"));
            (name, armor == self.save.armor(), Edit::Game(Arc::new(SetArmor(armor))))
        });
        Some(Extras {
            settings: vec![(t!(lang, "edit-armor"), Choices::new(armors))],
            bugs: None,
        })
    }
}
