//! Game-specific staged edits, without a frontend dependency.

use crate::{rom, save};
use tango_gamesupport_common_dataview::model::edit::{GameEdit, Invalidation};
use tango_gamesupport_common_dataview::model::SaveModel;

/// What goes with BN3's NaviCust, besides its parts.
#[derive(Debug, Clone)]
pub enum NavicustEdit {
    /// Change MegaMan's style. Nothing happens if the parts installed
    /// can't go with it: see [`save::Save::style_takes_parts`].
    SetStyle(u8),
    /// Enter an EX Code, or take it back.
    SetExCode(Option<u8>),
}

impl GameEdit for NavicustEdit {
    fn apply(&self, model: &mut SaveModel) -> Invalidation {
        let Some(assets) = model.assets.underlying_any().downcast_ref::<rom::Assets>() else {
            return Invalidation::default();
        };
        let Some(save) = model.save.as_mut().as_any_mut().downcast_mut::<save::Save>() else {
            return Invalidation::default();
        };
        let done = match *self {
            NavicustEdit::SetStyle(style) => save.style_takes_parts(style, assets) && save.set_style(style),
            NavicustEdit::SetExCode(code) => save.set_ex_code(code),
        };
        if !done {
            return Invalidation::default();
        }
        save.rebuild(assets);
        Invalidation::navicust_render()
    }
}
