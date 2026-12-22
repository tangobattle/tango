//! The games' UIs: each game the app is built with has a crate of its own,
//! `tango-gamesupport-<game>-ui`, asked here for what a save of its has.

use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_ui::GameUi;

type Open = for<'a> fn(&'a SaveModel) -> Option<Box<dyn GameUi + 'a>>;

static GAMES: &[Open] = &[
    #[cfg(feature = "gamesupport-bcc")]
    tango_gamesupport_bcc_ui::open,
    #[cfg(feature = "gamesupport-bn1")]
    tango_gamesupport_bn1_ui::open,
    #[cfg(feature = "gamesupport-bn2")]
    tango_gamesupport_bn2_ui::open,
    #[cfg(feature = "gamesupport-bn3")]
    tango_gamesupport_bn3_ui::open,
    #[cfg(feature = "gamesupport-bn4")]
    tango_gamesupport_bn4_ui::open,
    #[cfg(feature = "gamesupport-bn5")]
    tango_gamesupport_bn5_ui::open,
    #[cfg(feature = "gamesupport-bn5ds")]
    tango_gamesupport_bn5ds_ui::open,
    #[cfg(feature = "gamesupport-bn6")]
    tango_gamesupport_bn6_ui::open,
    #[cfg(feature = "gamesupport-exe45")]
    tango_gamesupport_exe45_ui::open,
    #[cfg(feature = "gamesupport-exeoss")]
    tango_gamesupport_exeoss_ui::open,
];

/// The UI of `model`'s game.
pub fn of(model: &SaveModel) -> Option<Box<dyn GameUi + '_>> {
    GAMES.iter().find_map(|open| open(model))
}
