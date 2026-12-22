//! A save's build, through its game's UI: the tab of it shown, the build
//! copied, and who plays it. What each tab is and how it's checked are
//! `common-ui`'s ([`view`], [`rules`]); the faces the game's text is in are
//! the app's.

use crate::i18n::{self, Script};
use crate::{fonts, games};
use std::collections::HashSet;
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_ui::{rules, view, BuildData, Identity};
use unic_langid::LanguageIdentifier;

pub use tango_gamesupport_common_ui::rows::{list, picture};
pub use tango_gamesupport_common_ui::Tab;
pub use view::nothing;

/// The save's tabs, as its game has them.
pub fn tabs(model: &SaveModel) -> Vec<Tab> {
    games::of(model).map(|game| game.tabs()).unwrap_or_default()
}

/// The tabs with something in them that breaks the game's rules.
pub fn broken(model: &SaveModel) -> HashSet<Tab> {
    let game = games::of(model);
    game.map(|game| view::broken(model, game.as_ref())).unwrap_or_default()
}

/// Every rule the build breaks, a line each.
pub fn problems(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<String> {
    rules::listed(lang, model, games::of(model).as_deref())
}

/// The script of what the game wrote: its region's, unless the patch says
/// it is in another language.
fn script(model: &SaveModel) -> Script {
    let patched = model.patch.as_ref().and_then(|p| p.rom_overrides.language.clone());
    i18n::script(&patched.unwrap_or_else(|| tango_library::game::region_to_language(model.game.region())))
}

/// The face the game's text is shown in.
pub fn face(model: &SaveModel) -> &'static str {
    fonts::family(script(model))
}

/// Tab `tab` (an index into [`tabs`]) of a build, to show.
pub fn data(lang: &LanguageIdentifier, model: &SaveModel, tab: usize, grouped: bool) -> BuildData {
    let Some(game) = games::of(model) else {
        return nothing(lang);
    };
    BuildData {
        face: face(model).into(),
        ..view::data(lang, model, game.as_ref(), tab, grouped)
    }
}

/// What a tab is as text, and as rich text where it has that.
pub fn copied_text(
    lang: &LanguageIdentifier,
    model: &SaveModel,
    tab: usize,
    grouped: bool,
) -> Option<(String, Option<String>)> {
    view::copied_text(lang, model, games::of(model)?.as_ref(), tab, grouped)
}

/// A tab's picture, if it has one.
pub fn copied_image(model: &SaveModel, tab: usize) -> Option<image::RgbaImage> {
    let font = fonts::data(script(model));
    view::copied_image(model, games::of(model)?.as_ref(), tab, font)
}

/// The navi a save plays, for the line under its name.
pub fn identity(lang: &LanguageIdentifier, model: &SaveModel) -> Identity {
    view::identity(lang, model, games::of(model).as_deref())
}
