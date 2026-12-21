//! The auto battle data: how often each chip was used, which deals the
//! deck. The left list is the deck those counts make; the right, the chips
//! that can be counted, each with its uses, which ← and → step and which
//! can be typed in the middle pane.

use super::*;
use tango_gamesupport_common_dataview::model::AutoBattleDataEdit;

/// A count's most: what the save holds one in.
const MOST: usize = u16::MAX as usize;

pub(super) fn clear() -> Edit {
    Edit::AutoBattleData(AutoBattleDataEdit::ClearAll)
}

pub(super) fn set_used(id: usize, count: usize) -> Edit {
    Edit::AutoBattleData(AutoBattleDataEdit::SetUseCount { id, count })
}

pub(super) fn set_second(id: usize, count: usize) -> Edit {
    Edit::AutoBattleData(AutoBattleDataEdit::SetSecondaryUseCount { id, count })
}

/// `count` stepped `by`, kept to what the save holds.
pub(super) fn stepped(count: usize, by: i64) -> usize {
    (count as i64 + by).clamp(0, MOST as i64) as usize
}

/// A count as typed: its digits, kept to what the save holds.
pub(super) fn parse_count(text: &str) -> usize {
    let digits: String = text.chars().filter(char::is_ascii_digit).take(6).collect();
    digits.parse::<usize>().unwrap_or(0).min(MOST)
}

/// A chip's uses, and its second uses if it is a standard chip.
pub(super) fn counts(model: &SaveModel, id: usize) -> (usize, Option<usize>) {
    let Some(view) = model.save.view_auto_battle_data() else {
        return (0, None);
    };
    let used = view.chip_use_count(id).unwrap_or(0);
    let standard = model.assets.chip(id).is_some_and(|i| i.class() == ChipClass::Standard);
    (used, standard.then(|| view.secondary_chip_use_count(id).unwrap_or(0)))
}

/// Whether the chips counted take in one of `class`: those the game allows
/// in a pack, and every program advance, whose uses the games count too.
fn offered(class: ChipClass, legal: bool) -> bool {
    match class {
        ChipClass::ProgramAdvance => true,
        ChipClass::Standard | ChipClass::Mega | ChipClass::Giga => legal,
        _ => false,
    }
}

pub(super) fn show(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, editing: &mut Editing) {
    // The deck the counts deal.
    let mut rows = vec![];
    let mut lefts = vec![];
    let mut distinct = std::collections::HashSet::new();
    for section in build_view::auto_battle_data(lang, model) {
        rows.push(EditRow {
            title: true,
            name: section.title.into(),
            ..Default::default()
        });
        lefts.push(Left::Nothing);
        for (chip, count) in section.runs {
            let line = build_view::chip_line(lang, model, chip);
            rows.push(EditRow {
                place: format!("{count}×").into(),
                icon: line.icon,
                name: line.name,
                kind: line.kind,
                off: chip.is_none(),
                ..Default::default()
            });
            lefts.push(chip.map_or(Left::Nothing, Left::Chip));
            distinct.extend(chip);
        }
    }
    editing.lefts = lefts;
    view.set_left(list(rows));
    view.set_left_title(t!(lang, "save-tab-auto-battle-data").into());
    view.set_left_count(t!(lang, "auto-battle-data-edit-count", count = distinct.len() as i64).into());
    view.set_left_short(false);
    view.set_counts(list(vec![]));

    // The chips, and their uses.
    let assets = model.assets.as_ref();
    let search = editing.search.to_lowercase();
    let mut chips: Vec<(usize, String, usize)> = vec![];
    for id in 0..assets.num_chips() {
        let Some(info) = assets.chip(id) else { continue };
        if !offered(info.class(), model.chip_is_legal(id)) {
            continue;
        }
        let Some(name) = info.name().filter(|n| !n.trim().is_empty()) else {
            continue;
        };
        if !search.is_empty() && !name.to_lowercase().contains(&search) {
            continue;
        }
        chips.push((id, name, counts(model, id).0));
    }
    match editing.sort() {
        Sort::Name => chips.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0))),
        Sort::Used => chips.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0))),
        _ => {}
    }
    let rows = chips.iter().map(|(id, _, used)| {
        let line = build_view::chip_line(lang, model, Some(*id));
        let side = match counts(model, *id).1 {
            Some(second) => format!("{used} · {second}"),
            None => used.to_string(),
        };
        EditRow {
            icon: line.icon,
            name: line.name,
            kind: line.kind,
            side: side.into(),
            ..Default::default()
        }
    });
    view.set_right(list(rows.collect()));
    view.set_right_title(t!(lang, "edit-chips").into());
    editing.entries = chips.into_iter().map(|(id, _, _)| Entry::Counted(id)).collect();
}

/// The middle pane's counts, for the chip `id`.
pub(super) fn show_counts(view: &EditView, model: &SaveModel, id: Option<usize>) {
    let Some(id) = id else {
        view.set_counting(false);
        return;
    };
    let (used, second) = counts(model, id);
    view.set_counting(true);
    view.set_used(used.to_string().into());
    view.set_has_second(second.is_some());
    view.set_second(second.unwrap_or(0).to_string().into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_stay_in_what_the_save_holds() {
        assert_eq!(stepped(0, -1), 0);
        assert_eq!(stepped(5, 1), 6);
        assert_eq!(stepped(MOST, 1), MOST);
        assert_eq!(parse_count("12a3"), 123);
        assert_eq!(parse_count(""), 0);
        assert_eq!(parse_count("9999999"), MOST);
    }
}
