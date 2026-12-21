//! What in a build breaks its game's rules, said in a line each: for the
//! save view, and for the card that warns of an opponent's build.

use crate::build_view::{self, bcc_of, bn4_of, bn5ds_of, Tab};
use crate::t;
use tango_gamesupport_bcc_dataview::build::{DeckViolation, DeckViolationKind};
use tango_gamesupport_bn4_dataview::build::PatchCard4ViolationKind;
use tango_gamesupport_bn5ds_dataview::build::PartycustViolationKind;
use tango_gamesupport_common_dataview::build::{
    self, BuildViolation, BuildViolationKind, NavicustViolationKind, PatchCardViolationKind,
};
use tango_gamesupport_common_dataview::model::SaveModel;
use unic_langid::LanguageIdentifier;

/// Every rule `model` breaks, one line each.
pub fn listed(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<String> {
    found(lang, model).into_iter().map(|(_, line)| line).collect()
}

/// The rules `model` breaks on tab `tab`.
pub fn on_tab(lang: &LanguageIdentifier, model: &SaveModel, tab: Tab) -> Vec<String> {
    found(lang, model)
        .into_iter()
        .filter_map(|(on, line)| (on == tab).then_some(line))
        .collect()
}

/// Every rule broken, with the tab it's broken on.
fn found(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<(Tab, String)> {
    let mut out = common(lang, model);
    out.extend(
        patch_cards4(lang, model)
            .into_iter()
            .map(|line| (Tab::PatchCards, line)),
    );
    out.extend(deck(lang, model).into_iter().map(|line| (Tab::ProgramDeck, line)));
    out.extend(party(lang, model).into_iter().map(|line| (Tab::Party, line)));
    out
}

/// Why one chip breaks the rules, with nothing to say which chip.
pub fn reason(lang: &LanguageIdentifier, kind: BuildViolationKind) -> String {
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

/// "What: why", or only why when there's no what.
fn said(lang: &LanguageIdentifier, subject: &str, reason: String) -> String {
    if subject.is_empty() {
        reason
    } else {
        t!(lang, "build-violation", subject = subject.to_string(), reason = reason)
    }
}

/// Findings, grouped by what's wrong with them, in the order first met.
fn grouped<K: PartialEq, T>(findings: impl IntoIterator<Item = (K, T)>) -> Vec<(K, Vec<T>)> {
    let mut groups: Vec<(K, Vec<T>)> = vec![];
    for (kind, finding) in findings {
        match groups.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, group)) => group.push(finding),
            None => groups.push((kind, vec![finding])),
        }
    }
    groups
}

/// Names, each once, joined.
fn named(names: impl IntoIterator<Item = String>) -> String {
    let mut seen = vec![];
    for name in names {
        if !seen.contains(&name) {
            seen.push(name);
        }
    }
    seen.join(", ")
}

/// The rules every game with a folder shares.
fn common(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<(Tab, String)> {
    if !model.save.uses_common_rules() {
        return vec![];
    }
    let found = build::violations(model.save.as_ref(), model.assets.as_ref());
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
        let reason = match kind {
            PatchCardViolationKind::TotalMbExceeded { used, limit } => t!(
                lang,
                "build-violation-patch-cards-exceed-memory",
                used = used as i64,
                limit = limit as i64
            ),
        };
        out.push((Tab::PatchCards, said(lang, &subject, reason)));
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

/// BN4's Mod Cards.
fn patch_cards4(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<String> {
    let Some((save, assets)) = bn4_of(model) else {
        return vec![];
    };
    tango_gamesupport_bn4_dataview::build::patch_card4_violations(save, assets)
        .into_iter()
        .map(|v| {
            let card = assets
                .patch_card4(v.id)
                .map(|info| info.name)
                .filter(|name| !name.is_empty())
                .map_or_else(|| format!("#{}", v.id), str::to_string);
            let slot = |slot: usize| {
                build_view::CARD4_SLOTS
                    .get(slot)
                    .map_or_else(|| format!("#{}", slot + 1), |label| label.to_string())
            };
            let actual_slot = slot(v.slot);
            let reason = match v.kind {
                PatchCard4ViolationKind::WrongSlot { expected_slot } => t!(
                    lang,
                    "build-violation-patch-card4-wrong-slot-reason",
                    actual_slot = actual_slot,
                    expected_slot = slot(expected_slot)
                ),
                PatchCard4ViolationKind::NotInCatalog => t!(
                    lang,
                    "build-violation-patch-card4-not-in-catalog-reason",
                    actual_slot = actual_slot
                ),
            };
            said(lang, &card, reason)
        })
        .collect()
}

/// Why program `kind` can't sit in a Battle Chip Challenge deck.
pub fn deck_reason(lang: &LanguageIdentifier, kind: DeckViolationKind) -> String {
    match kind {
        DeckViolationKind::ChipIllegalForProgramDeck => t!(lang, "build-violation-chip-illegal-for-program-deck"),
        DeckViolationKind::ProgramDeckExceedsMemory { used, limit } => t!(
            lang,
            "build-violation-program-deck-exceeds-memory",
            used = used as i64,
            limit = limit as i64
        ),
        DeckViolationKind::SlotInChipExceedsMemory { used, limit } => t!(
            lang,
            "build-violation-slot-in-chip-exceeds-memory",
            used = used as i64,
            limit = limit as i64
        ),
    }
}

/// Battle Chip Challenge's program deck.
fn deck(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<String> {
    let Some((save, assets)) = bcc_of(model) else {
        return vec![];
    };
    let found = tango_gamesupport_bcc_dataview::build::violations(save, assets);
    let mut out = vec![];
    if found.iter().any(|v| matches!(v, DeckViolation::MissingNavi)) {
        out.push(t!(lang, "build-violation-program-deck-missing-navi"));
    }
    let mut chips: Vec<_> = found
        .iter()
        .filter_map(|v| match v {
            DeckViolation::Chip { slot, id, kind } => Some((*id, *slot, *kind)),
            DeckViolation::MissingNavi => None,
        })
        .collect();
    chips.sort_by_key(|(id, slot, _)| (*id, *slot));
    for (kind, ids) in grouped(chips.into_iter().map(|(id, _, kind)| (kind, id))) {
        let subject = named(ids.into_iter().map(|id| {
            assets
                .chip_info(id)
                .and_then(|info| info.name())
                .unwrap_or_else(|| t!(lang, "build-chip-unknown", id = id as i64))
        }));
        out.push(said(lang, &subject, deck_reason(lang, kind)));
    }
    out
}

/// Why a party program breaks the rules; `cost` is what it takes, when
/// the cart says.
pub fn party_reason(lang: &LanguageIdentifier, cost: Option<u8>, kind: PartycustViolationKind) -> String {
    match (cost, kind) {
        (Some(cost), PartycustViolationKind::GaugeExceeded { used, limit }) => t!(
            lang,
            "build-violation-partycust-gauge-with-program",
            cost = cost as i64,
            used = used as i64,
            limit = limit as i64
        ),
        (None, PartycustViolationKind::GaugeExceeded { used, limit }) => t!(
            lang,
            "build-violation-partycust-gauge",
            used = used as i64,
            limit = limit as i64
        ),
        (_, PartycustViolationKind::TooManyCopies { used, limit }) => t!(
            lang,
            "build-violation-partycust-copies",
            used = used as i64,
            limit = limit as i64
        ),
    }
}

/// BN5 DS's party programs.
fn party(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<String> {
    let Some((save, cart)) = bn5ds_of(model) else {
        return vec![];
    };
    tango_gamesupport_bn5ds_dataview::build::partycust_violations(save, cart)
        .into_iter()
        .map(|v| {
            let navi = save
                .view_party()
                .navi(v.slot)
                .map_or_else(|| format!("#{}", v.slot + 1), |navi| build_view::navi_name(model, navi));
            let program = cart.party_program(v.program);
            let name = program
                .as_ref()
                .and_then(|p| p.name())
                .unwrap_or_else(|| format!("#{}", v.program));
            let cost = program.as_ref().map(|p| p.cost());
            said(lang, &format!("{navi}, {name}"), party_reason(lang, cost, v.kind))
        })
        .collect()
}
