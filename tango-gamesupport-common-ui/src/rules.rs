//! What in a build breaks its game's rules, said in a line each: for the
//! save view and the editor, and for the card that warns of an opponent's
//! build.

use crate::words::{grouped, named, said};
use crate::{GameUi, Tab};
use tango_gamesupport_common_dataview::build::{
    self, BuildViolation, BuildViolationKind, NavicustViolationKind, PatchCardViolationKind,
};
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

/// Every rule `model` breaks, one line each. (`game` is its game's UI, if
/// the app has it.)
pub fn listed(lang: &LanguageIdentifier, model: &SaveModel, game: Option<&dyn GameUi>) -> Vec<String> {
    found(lang, model, game).into_iter().map(|(_, line)| line).collect()
}

/// The rules `model` breaks on tab `tab`.
pub fn on_tab(lang: &LanguageIdentifier, model: &SaveModel, game: &dyn GameUi, tab: Tab) -> Vec<String> {
    found(lang, model, Some(game))
        .into_iter()
        .filter_map(|(on, line)| (on == tab).then_some(line))
        .collect()
}

/// What breaks the rules games share, if the save keeps to them.
pub(crate) fn violations(model: &SaveModel) -> Vec<BuildViolation> {
    if model.save.uses_common_rules() {
        build::violations(model.save.as_ref(), model.assets.as_ref())
    } else {
        vec![]
    }
}

/// The tab each of [`violations`] is on.
pub(crate) fn tab_of(violation: &BuildViolation) -> Tab {
    match violation {
        BuildViolation::FolderNotFull { .. } | BuildViolation::Chip { .. } => Tab::Folder,
        BuildViolation::PatchCard { .. } => Tab::PatchCards,
        BuildViolation::NavicustPart { .. } | BuildViolation::NavicustMaterializationMismatch => Tab::Navicust,
    }
}

/// Why what is in slot `slot` of tab `tab` breaks the rules, a line each. (A
/// game's own tab says so itself, by its row.)
pub(crate) fn on_slot(lang: &LanguageIdentifier, model: &SaveModel, tab: Tab, slot: usize) -> Vec<String> {
    violations(model)
        .into_iter()
        .filter_map(|v| match (v, tab) {
            (BuildViolation::Chip { slot: at, kind, .. }, Tab::Folder) if at == slot => Some(reason(lang, kind)),
            (BuildViolation::PatchCard { slot: at, kind, .. }, Tab::PatchCards) if at == slot => {
                Some(card_reason(lang, kind))
            }
            _ => None,
        })
        .collect()
}

fn card_reason(lang: &LanguageIdentifier, kind: PatchCardViolationKind) -> String {
    match kind {
        PatchCardViolationKind::TotalMbExceeded { used, limit } => t!(
            lang,
            "build-violation-patch-cards-exceed-memory",
            used = used as i64,
            limit = limit as i64
        ),
    }
}

/// Every rule broken, with the tab it's broken on.
fn found(lang: &LanguageIdentifier, model: &SaveModel, game: Option<&dyn GameUi>) -> Vec<(Tab, String)> {
    let mut out = common(lang, model);
    if let Some(own) = game.and_then(|game| game.own()) {
        out.extend(own.problems(lang).into_iter().map(|line| (Tab::Own, line)));
    }
    out
}

/// Why one chip breaks the rules, with nothing to say which chip.
pub(crate) fn reason(lang: &LanguageIdentifier, kind: BuildViolationKind) -> String {
    match kind {
        BuildViolationKind::ChipIllegalForGame => t!(lang, "build-violation-chip-illegal-for-game"),
        BuildViolationKind::ChipCodeUnavailable => t!(lang, "build-violation-chip-code-unavailable"),
        BuildViolationKind::TooManyCopiesOfChip { used, limit } => t!(
            lang,
            "build-violation-too-many-copies-of-chip",
            used = used as i64,
            limit = limit as i64
        ),
        BuildViolationKind::TooManyNaviChips { used, limit } => t!(
            lang,
            "build-violation-too-many-navi-chips",
            used = used as i64,
            limit = limit as i64
        ),
        BuildViolationKind::TooManyMegaChips { used, limit } => t!(
            lang,
            "build-violation-too-many-mega-chips",
            used = used as i64,
            limit = limit as i64
        ),
        BuildViolationKind::TooManyGigaChips { used, limit } => t!(
            lang,
            "build-violation-too-many-giga-chips",
            used = used as i64,
            limit = limit as i64
        ),
        BuildViolationKind::TooManyDarkChips { used, limit } => t!(
            lang,
            "build-violation-too-many-dark-chips",
            used = used as i64,
            limit = limit as i64
        ),
        BuildViolationKind::RegularChipExceedsMemory { used, limit } => t!(
            lang,
            "build-violation-regular-chip-exceeds-memory",
            used = used as i64,
            limit = limit as i64
        ),
        BuildViolationKind::TagChipsExceedMemory { used, limit } => t!(
            lang,
            "build-violation-tag-chips-exceed-memory",
            used = used as i64,
            limit = limit as i64
        ),
    }
}

/// The rules every game with a folder shares.
fn common(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<(Tab, String)> {
    let found = violations(model);
    let mut out: Vec<(Tab, String)> = found
        .iter()
        .filter_map(|v| match v {
            BuildViolation::FolderNotFull { used, required } => Some((
                Tab::Folder,
                t!(
                    lang,
                    "build-violation-folder-not-full",
                    used = *used as i64,
                    required = *required as i64
                ),
            )),
            _ => None,
        })
        .collect();

    // (Chips, by what's wrong with them.)
    let mut chips: Vec<_> = found
        .iter()
        .filter_map(|v| match v {
            BuildViolation::Chip { slot, id, code, kind } => Some((*id, *slot, *code, *kind)),
            _ => None,
        })
        .collect();
    chips.sort_by_key(|(id, slot, ..)| (*id, *slot));
    for (kind, chips) in grouped(chips.into_iter().map(|(id, _, code, kind)| (kind, (id, code)))) {
        let subject = named(chips.into_iter().map(|(id, code)| {
            let name = model
                .assets
                .chip(id)
                .and_then(|info| info.name())
                .unwrap_or_else(|| t!(lang, "build-chip-unknown", id = id as i64));
            let code = code.to_string();
            if code.is_empty() {
                name
            } else {
                format!("{name} {code}")
            }
        }));
        out.push((Tab::Folder, said(lang, &subject, reason(lang, kind))));
    }

    // (Patch cards.)
    let mut cards: Vec<_> = found
        .iter()
        .filter_map(|v| match v {
            BuildViolation::PatchCard { slot, id, mb, kind } => Some((*id, *slot, *mb, *kind)),
            _ => None,
        })
        .collect();
    cards.sort_by_key(|(id, slot, ..)| (*id, *slot));
    for (kind, cards) in grouped(cards.into_iter().map(|(id, _, mb, kind)| (kind, (id, mb)))) {
        let subject = named(cards.into_iter().map(|(id, mb)| {
            let name = model
                .assets
                .patch_card56(id)
                .and_then(|info| info.name())
                .unwrap_or_else(|| t!(lang, "build-patch-card-unknown", id = id as i64));
            format!("{name} ({mb}MB)")
        }));
        out.push((Tab::PatchCards, said(lang, &subject, card_reason(lang, kind))));
    }

    // (NaviCust parts.)
    let mut parts: Vec<_> = found
        .iter()
        .filter_map(|v| match v {
            BuildViolation::NavicustPart {
                slot,
                id,
                row,
                col,
                kind,
                ..
            } => Some((*id, *row, *col, *slot, *kind)),
            _ => None,
        })
        .collect();
    parts.sort_by_key(|(id, row, col, slot, _)| (*id, *row, *col, *slot));
    for (kind, parts) in grouped(parts.into_iter().map(|(id, .., kind)| (kind, id))) {
        let subject = named(parts.into_iter().map(|id| {
            model
                .assets
                .navicust_part(id)
                .and_then(|info| info.name())
                .unwrap_or_else(|| t!(lang, "build-navicust-part-unknown", id = id as i64))
        }));
        let reason = match kind {
            NavicustViolationKind::MaterializationMismatch => t!(lang, "build-violation-navicust-invalid-shape-reason"),
        };
        out.push((Tab::Navicust, said(lang, &subject, reason)));
    }
    if found
        .iter()
        .any(|v| matches!(v, BuildViolation::NavicustMaterializationMismatch))
    {
        out.push((Tab::Navicust, t!(lang, "build-violation-navicust-materialization")));
    }
    out
}
