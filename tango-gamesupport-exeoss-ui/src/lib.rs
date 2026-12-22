//! Operate Shooting Star's saves, as the window shows and edits them: with the tabs that
//! games share, and nothing of the game's own. Its markup is in `ui/`.

use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_ui::{shared_tabs, GameUi, Tab};
use tango_gamesupport_exeoss_dataview::save::Save;

/// The library's Rust (see `ui/lib.slint`).
pub mod markup {
    slint::include_modules!();
}

/// Operate Shooting Star's UI over `model`, if its save is Operate Shooting Star's.
pub fn open(model: &SaveModel) -> Option<Box<dyn GameUi + '_>> {
    model.save.as_any().downcast_ref::<Save>()?;
    Some(Box::new(Ui { model }))
}

struct Ui<'a> {
    model: &'a SaveModel,
}

impl GameUi for Ui<'_> {
    fn key(&self) -> &'static str {
        env!("CARGO_PKG_NAME")
    }

    fn tabs(&self) -> Vec<Tab> {
        shared_tabs(self.model, false)
    }
}
