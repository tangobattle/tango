//! Game-specific staged edits, without a frontend dependency.

use crate::save;
use tango_gamesupport_common_dataview::model::edit::{GameEdit, Invalidation};
use tango_gamesupport_common_dataview::model::SaveModel;

/// Put on an armor, of [`save::ARMORS`].
#[derive(Debug, Clone)]
pub struct SetArmor(pub u8);

impl GameEdit for SetArmor {
    fn apply(&self, model: &mut SaveModel) -> Invalidation {
        if let Some(save) = model.save.as_mut().as_any_mut().downcast_mut::<save::Save>() {
            save.set_armor(self.0);
        }
        Invalidation::default()
    }
}
