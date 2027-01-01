//! A save's build to look at, a tab at a time, and as it is copied. Each
//! tab games share is shown by its own module; a game's own tab, by the
//! game ([`OwnTab::show`](crate::OwnTab::show)).

use crate::rows::{self, list};
use crate::{auto_battle_data, cards, folder, navicust, rules};
use crate::{BuildData, BuildPage, BuildProblem, GameUi, Identity, Tab};
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

/// Tab `tab` (a place among `game`'s tabs) of a build, to show.
pub fn data(lang: &LanguageIdentifier, model: &SaveModel, game: &dyn GameUi, tab: usize, grouped: bool) -> BuildData {
    let mut data = BuildData {
        game: game.key().into(),
        ..Default::default()
    };
    let all = game.tabs();
    let found = rules::found(lang, model, Some(game));
    let any = |tab: &Tab, blocks: bool| found.iter().any(|p| p.tab == *tab && p.blocks == blocks);
    let tab_rows = all.iter().map(|t| tango_ui::Tab {
        text: t.title(lang, game).into(),
        enabled: true,
        flagged: any(t, true),
        warned: any(t, false),
        ..Default::default()
    });
    data.tabs = list(tab_rows.collect());
    data.tab = tab as i32;
    let tab = all.get(tab).copied();
    let here = found.iter().filter(|problem| Some(problem.tab) == tab);
    let mut problems: Vec<BuildProblem> = here
        .map(|problem| BuildProblem {
            text: problem.line.as_str().into(),
            warned: !problem.blocks,
        })
        .collect();
    // (What can't be saved goes first.)
    problems.sort_by_key(|problem| problem.warned);
    data.problems = list(problems);
    data.can_copy = tab.is_some();
    data.can_copy_image = tab == Some(Tab::Navicust);
    data.can_group = tab == Some(Tab::Folder);
    data.grouped = grouped;
    match (tab, game.own()) {
        (Some(Tab::Folder), _) => folder::show(&mut data, lang, model, grouped),
        (Some(Tab::AutoBattleData), _) => auto_battle_data::show(&mut data, lang, model),
        (Some(Tab::PatchCards), _) => cards::show(&mut data, lang, model),
        (Some(Tab::Navicust), _) => navicust::show(&mut data, lang, model),
        (Some(Tab::Own), Some(own)) => own.show(lang, &mut data),
        (Some(Tab::Own | Tab::Navi) | None, _) => {
            data.counts = Default::default();
            data.empty = t!(lang, "save-empty").into();
            data.page = BuildPage::None;
        }
    }
    data
}

/// Nothing to show: no save is chosen, or it can't be read.
pub fn nothing(lang: &LanguageIdentifier) -> BuildData {
    BuildData {
        empty: t!(lang, "save-empty").into(),
        page: BuildPage::None,
        ..Default::default()
    }
}

/// What a tab is as text, and as rich text where it has that.
pub fn copied_text(
    lang: &LanguageIdentifier,
    model: &SaveModel,
    game: &dyn GameUi,
    tab: usize,
    grouped: bool,
) -> Option<(String, Option<String>)> {
    Some(match *game.tabs().get(tab)? {
        // (Only edited.)
        Tab::Navi => return None,
        Tab::Navicust => (navicust::text(lang, model), None),
        Tab::Folder => (
            folder::text(lang, model, grouped),
            Some(folder::html(lang, model, grouped)),
        ),
        Tab::PatchCards => (cards::text(model), None),
        Tab::AutoBattleData => (auto_battle_data::text(lang, model), None),
        Tab::Own => (game.own()?.text(lang), None),
    })
}

/// A tab's picture: the NaviCust's, the one tab that has one. `font` is the
/// face of the game's own script, for a style's name.
pub fn copied_image(model: &SaveModel, game: &dyn GameUi, tab: usize, font: &[u8]) -> Option<image::RgbaImage> {
    match game.tabs().get(tab)? {
        Tab::Navicust => navicust::Grid::of(model)?.picture(font),
        _ => None,
    }
}

/// The navi a save plays, for the line under its name. (`game` is its
/// game's UI, if the app has it.)
pub fn identity(lang: &LanguageIdentifier, model: &SaveModel, game: Option<&dyn GameUi>) -> Identity {
    let assets = model.assets.as_ref();
    let Some(view) = model.save.view_navi() else {
        return Identity::default();
    };
    let own = game.and_then(|game| game.identity(lang));
    let mut out = own.unwrap_or_else(|| Identity {
        name: assets.navi(view.navi()).and_then(|n| n.name()).unwrap_or_default(),
        emblem: rows::emblem(model, view.navi()).unwrap_or_default(),
        stats: vec![],
    });
    let hp = view.max_hp(assets);
    if hp > 0 {
        out.stats.push((t!(lang, "navi-base-hp"), hp.to_string()));
    }
    if let Some(buster) = view.buster_stats(assets) {
        out.stats.extend([
            (t!(lang, "navi-buster-attack"), buster.attack.to_string()),
            (t!(lang, "navi-buster-rapid"), buster.speed.to_string()),
            (t!(lang, "navi-buster-charge"), buster.charge.to_string()),
        ]);
    }
    out
}
