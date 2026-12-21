//! The games whose saves have something no other's do: each has a UI crate of
//! its own, `tango-gamesupport-<game>-ui`, asked here for what is in a save.

use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_ui::GameUi;

type Open = for<'a> fn(&'a SaveModel) -> Option<Box<dyn GameUi + 'a>>;

static GAMES: &[Open] = &[
    #[cfg(feature = "gamesupport-bcc")]
    tango_gamesupport_bcc_ui::open,
    #[cfg(feature = "gamesupport-bn4")]
    tango_gamesupport_bn4_ui::open,
    #[cfg(feature = "gamesupport-bn5ds")]
    tango_gamesupport_bn5ds_ui::open,
];

/// What `model`'s game has of its own, if it has anything.
pub fn of(model: &SaveModel) -> Option<Box<dyn GameUi + '_>> {
    GAMES.iter().find_map(|open| open(model))
}
