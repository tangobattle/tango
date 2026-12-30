//! Game-specific staged edits, without a frontend dependency.

use crate::save;
use tango_gamesupport_common_dataview::model::edit::{GameEdit, Invalidation};
use tango_gamesupport_common_dataview::model::SaveModel;

/// Put MegaMan in a style, as [`crate::rom::is_style`] has them.
#[derive(Debug, Clone)]
pub struct SetStyle(pub u8);

impl GameEdit for SetStyle {
    fn apply(&self, model: &mut SaveModel) -> Invalidation {
        if let Some(save) = model.save.as_mut().as_any_mut().downcast_mut::<save::Save>() {
            save.set_style(self.0);
        }
        Invalidation::default()
    }
}
