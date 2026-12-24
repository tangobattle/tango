//! Game-specific staged edits, without a frontend dependency.
use crate::{
    rom,
    save::{Cross, Save, SaveSet},
};
use tango_gamesupport_common_dataview::{
    model::edit::{GameEdit, Invalidation},
    save::Save as _,
};

/// Play the cartridge's other in-game file: point the editor at it, and
/// stamp it as the cartridge's most recently saved file so everything
/// that reads these bytes — a session, a recording, the priming walk's
/// file select — lands on it too.
///
/// Re-reads the set from the dump the loaded save carries, staged edits
/// included, since they live in those bytes.
#[derive(Debug)]
pub struct PlayFile(pub u8);

impl GameEdit for PlayFile {
    fn apply(&self, model: &mut tango_gamesupport_common_dataview::model::SaveModel) -> Invalidation {
        let Some(mut next) = model
            .save
            .as_any()
            .downcast_ref::<Save>()
            .and_then(|save| SaveSet::parse(&save.to_sram_dump()).ok())
            .and_then(|set| set.save(self.0))
        else {
            return Invalidation::default();
        };
        next.make_current();
        model.save = Box::new(next);
        // A different file can differ in what it offers to edit, so the
        // cached capability flags are re-probed against the new save.
        tango_gamesupport_common_dataview::model::refresh_editability(model);
        Invalidation::default()
    }
}

/// Set the cross the played file brings.
#[derive(Debug)]
pub struct SetCross(pub Cross);

impl GameEdit for SetCross {
    fn apply(&self, model: &mut tango_gamesupport_common_dataview::model::SaveModel) -> Invalidation {
        if let Some(save) = model.save.as_any_mut().downcast_mut::<Save>() {
            save.set_cross(self.0);
        }
        Invalidation::default()
    }
}

/// Make the party `members`: each a navi, and the programs it carries, in
/// their order. A navi that is in no more has its programs taken back off,
/// and the slots the members don't reach are emptied; the save layer
/// re-syncs the mirror bits the load checks a team against, and packs the
/// pair the way the game's own machine compacts it.
///
/// The editor offers only navis this file recruited, none twice. Gauge and
/// copy-limit errors block Save until the user corrects them.
#[derive(Debug)]
pub struct SetParty {
    pub members: Vec<(usize, Vec<usize>)>,
}

impl GameEdit for SetParty {
    fn apply(&self, model: &mut tango_gamesupport_common_dataview::model::SaveModel) -> Invalidation {
        let Some(assets) = model.assets.underlying_any().downcast_ref::<rom::Assets>() else {
            return Invalidation::default();
        };
        if let Some(save) = model.save.as_any_mut().downcast_mut::<Save>() {
            save.view_party_mut().set(&self.members, assets);
        }
        Invalidation::default()
    }
}
