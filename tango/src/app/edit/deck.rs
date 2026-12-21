//! Battle Chip Challenge's program deck: its navi, nine programs wired in
//! a run, and the R and L programs that slot in. Enter on a slot, then a
//! program (or, for the navi's slot, a navi) from the list puts it there;
//! what would break the deck's rules can't be chosen.

use super::*;
use tango_gamesupport_bcc_dataview::build::candidate_violations;
use tango_gamesupport_bcc_dataview::save::{DECK_SLOTS, NAVI_CHIP_IDS, NAVI_SLOT, PROGRAM_CHIP_IDS};
use tango_gamesupport_common_dataview::save::Chip;

/// The deck's slot on row `row` of the list: the navi's first.
pub(super) fn slot_at(row: usize) -> Option<usize> {
    match row {
        0 => Some(NAVI_SLOT),
        row if row <= DECK_SLOTS => Some(row - 1),
        _ => None,
    }
}

/// The row slot `slot` is on.
pub(super) fn row_of(slot: usize) -> usize {
    if slot == NAVI_SLOT {
        0
    } else {
        slot + 1
    }
}

pub(super) fn put(slot: usize, id: usize) -> Edit {
    Edit::Chips(ChipEdit::SetChip {
        slot,
        chip: Some(Chip {
            id,
            code: ChipCode::Star,
        }),
    })
}

/// The first program slot with nothing in it.
pub(super) fn first_empty(model: &SaveModel) -> Option<usize> {
    build_view::Deck::of(model)?.chips.iter().position(Option::is_none)
}

/// Why program `id` can't go in `slot`, if it can't.
pub(super) fn why_not(lang: &LanguageIdentifier, model: &SaveModel, slot: usize, id: usize) -> Option<String> {
    let (save, assets) = build_view::bcc_of(model)?;
    let said: Vec<String> = candidate_violations(save, assets, slot, id)
        .into_iter()
        .map(|kind| crate::violations::deck_reason(lang, kind))
        .collect();
    (!said.is_empty()).then(|| said.join(" "))
}

pub(super) fn show(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, editing: &mut Editing) {
    let Some((save, assets)) = build_view::bcc_of(model) else {
        return;
    };
    let Some(deck) = build_view::Deck::of(model) else {
        return;
    };
    let slots = std::iter::once(deck.navi).chain(deck.chips.iter().copied());
    editing.lefts = slots
        .map(|chip| chip.map_or(Left::Nothing, |(id, _)| Left::Chip(id)))
        .collect();
    view.set_deck(list(build_view::deck_cards(lang, model, editing.replacing)));
    view.set_left(list(vec![]));
    view.set_left_title(t!(lang, "save-tab-program-deck").into());
    view.set_left_count("".into());
    view.set_left_short(deck.navi.is_none());
    view.set_counts(list(build_view::program_deck(lang, model)));

    // The programs (or the navis) for the slot chosen.
    let target = editing.replacing.or_else(|| first_empty(model));
    let ids = if target == Some(NAVI_SLOT) {
        NAVI_CHIP_IDS
    } else {
        PROGRAM_CHIP_IDS
    };
    let search = editing.search.to_lowercase();
    struct Row {
        id: usize,
        name: String,
        mb: u16,
        attack: u16,
        hp: u16,
        speed: u16,
    }
    let mut chips: Vec<Row> = ids
        .filter_map(|id| {
            let info = assets.chip_info(id)?;
            let name = info.name()?;
            Some(Row {
                id,
                name,
                mb: info.mb(),
                attack: info.attack_power(),
                hp: info.hp(),
                speed: info.speed(),
            })
        })
        .filter(|r| search.is_empty() || r.name.to_lowercase().contains(&search))
        .collect();
    match editing.sort() {
        Sort::Name => chips.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id))),
        Sort::Mb => chips.sort_by(|a, b| a.mb.cmp(&b.mb).then(a.id.cmp(&b.id))),
        Sort::Attack => chips.sort_by(|a, b| b.attack.cmp(&a.attack).then(a.id.cmp(&b.id))),
        Sort::Hp => chips.sort_by(|a, b| b.hp.cmp(&a.hp).then(a.id.cmp(&b.id))),
        Sort::Speed => chips.sort_by(|a, b| b.speed.cmp(&a.speed).then(a.id.cmp(&b.id))),
        _ => {}
    }
    let rows = chips.iter().map(|r| {
        let line = build_view::chip_line(lang, model, Some(r.id));
        let blocked = target.is_none_or(|slot| !candidate_violations(save, assets, slot, r.id).is_empty());
        EditRow {
            icon: line.icon,
            name: line.name,
            kind: line.kind,
            side: format!("{}  {}MB", r.attack, r.mb).into(),
            off: blocked,
            ..Default::default()
        }
    });
    view.set_right(list(rows.collect()));
    view.set_right_title(
        if target == Some(NAVI_SLOT) {
            t!(lang, "edit-navis")
        } else {
            t!(lang, "edit-programs")
        }
        .into(),
    );
    editing.entries = chips.into_iter().map(|r| Entry::Program(r.id)).collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_and_slots_go_both_ways() {
        for row in 0..=DECK_SLOTS {
            assert_eq!(row_of(slot_at(row).unwrap()), row);
        }
        assert_eq!(slot_at(DECK_SLOTS + 1), None);
    }
}
