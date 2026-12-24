//! The auto battle data, edited: how often each chip was used, which deals
//! the deck. The left list is the deck those counts make; the right, the
//! chips that can be counted, each with its uses, which ← and → step and
//! which can be typed beside the lists.

use super::sections;
use crate::edit::{matches, set_left, Do, EditKey, Editor, Hints, Keys, Page};
use crate::rows::{chip_detail, chip_line, list};
use crate::{Detail, EditPage, EditRow, EditView, Tab};
use tango_gamesupport_common_dataview::model::{AutoBattleDataEdit, Edit, SaveModel};
use tango_gamesupport_common_dataview::rom::ChipClass;
use tango_i18n::t;
use tango_ui::{Control, Direction, Key};

/// A count's most: what the save holds one in.
const MOST: usize = u16::MAX as usize;

/// What the chips are sorted by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Id,
    Name,
    Used,
}

const SORTS: [Sort; 3] = [Sort::Id, Sort::Name, Sort::Used];

#[derive(Default)]
pub struct CountsPage {
    /// The chips on the left list, which has headings and empty places
    /// among them.
    dealt: Vec<Option<usize>>,
    /// The chip whose uses are being counted, and its row in the list.
    counting: Option<(usize, usize)>,
    /// What each row of the right list is.
    entries: Vec<usize>,
}

impl CountsPage {
    /// The right list's row that counts chip `id`'s uses.
    fn row_counting(&self, id: usize) -> Option<usize> {
        self.entries.iter().position(|&counted| counted == id)
    }

    /// The chip the focus is on, or whose counts it is on.
    fn chip_at(&self, at: Key) -> Option<usize> {
        match at.id {
            Control::EditRight => self.entries.get(at.row()).copied(),
            Control::EditUsed | Control::EditSecond => self.counting.map(|(id, _)| id),
            Control::EditLeft => self.dealt.get(at.row()).copied().flatten(),
            _ => None,
        }
    }

    /// Left or right on a chip's uses: one fewer or one more. Nothing, if
    /// the focus isn't on any.
    fn step(&self, ed: &Editor, by: i64) -> Option<Vec<Do>> {
        let at = ed.focus?;
        let (id, second) = match at.id {
            Control::EditRight => (*self.entries.get(at.row())?, false),
            Control::EditUsed => (self.counting?.0, false),
            Control::EditSecond => (self.counting?.0, true),
            _ => return None,
        };
        let (used, secondary) = counts(ed.model, id);
        let edit = match (second, secondary) {
            (false, _) => set_used(id, stepped(used, by)),
            (true, Some(n)) => set_second(id, stepped(n, by)),
            (true, None) => return Some(vec![]),
        };
        Some(vec![Do::Edit(edit)])
    }
}

fn set_used(id: usize, count: usize) -> Edit {
    Edit::AutoBattleData(AutoBattleDataEdit::SetUseCount { id, count })
}

fn set_second(id: usize, count: usize) -> Edit {
    Edit::AutoBattleData(AutoBattleDataEdit::SetSecondaryUseCount { id, count })
}

/// `count` stepped `by`, kept to what the save holds.
fn stepped(count: usize, by: i64) -> usize {
    (count as i64 + by).clamp(0, MOST as i64) as usize
}

/// A count as typed: its digits, kept to what the save holds.
fn parse_count(text: &str) -> usize {
    let digits: String = text.chars().filter(char::is_ascii_digit).take(6).collect();
    digits.parse::<usize>().unwrap_or(0).min(MOST)
}

/// A chip's uses, and its second uses if it is a standard chip.
fn counts(model: &SaveModel, id: usize) -> (usize, Option<usize>) {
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

impl Page for CountsPage {
    fn tab(&self) -> Tab {
        Tab::AutoBattleData
    }

    fn sorts(&self, ed: &Editor) -> Vec<String> {
        let name = |sort| match sort {
            Sort::Id => t!(ed.lang, "folder-sort-id"),
            Sort::Name => t!(ed.lang, "folder-sort-name"),
            Sort::Used => t!(ed.lang, "auto-battle-data-edit-used"),
        };
        SORTS.into_iter().map(name).collect()
    }

    fn show(&mut self, ed: &Editor, view: &EditView) {
        let (lang, model) = (ed.lang, ed.model);
        view.set_page(EditPage::Counts);
        // The deck the counts deal.
        let mut rows = vec![];
        let mut dealt = vec![];
        let mut distinct = std::collections::HashSet::new();
        for section in sections(lang, model) {
            rows.push(EditRow {
                title: true,
                name: section.title.into(),
                ..Default::default()
            });
            dealt.push(None);
            for (chip, count) in section.runs {
                let line = chip_line(lang, model, chip);
                rows.push(EditRow {
                    place: format!("{count}×").into(),
                    icon: line.chip.icon,
                    name: line.chip.name,
                    kind: line.chip.kind,
                    off: chip.is_none(),
                    ..Default::default()
                });
                dealt.push(chip);
                distinct.extend(chip);
            }
        }
        self.dealt = dealt;
        set_left(view, rows);
        view.set_left_title(t!(lang, "save-tab-auto-battle-data").into());
        view.set_left_count(t!(lang, "auto-battle-data-edit-count", count = distinct.len() as i64).into());
        view.set_left_short(false);
        view.set_counts(list(vec![]));

        // The chips, and their uses.
        let assets = model.assets.as_ref();
        let found = matches(ed.search);
        let mut chips: Vec<(usize, String, usize)> = vec![];
        for id in 0..assets.num_chips() {
            let Some(info) = assets.chip(id) else { continue };
            if !offered(info.class(), model.chip_is_legal(id)) {
                continue;
            }
            let Some(name) = info.name().filter(|n| !n.trim().is_empty()) else {
                continue;
            };
            if found(&name) {
                chips.push((id, name, counts(model, id).0));
            }
        }
        match SORTS.get(ed.sort).copied().unwrap_or(Sort::Id) {
            Sort::Name => chips.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0))),
            Sort::Used => chips.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0))),
            Sort::Id => {}
        }
        let rows = chips.iter().map(|(id, _, used)| {
            let line = chip_line(lang, model, Some(*id));
            let side = match counts(model, *id).1 {
                Some(second) => format!("{used} · {second}"),
                None => used.to_string(),
            };
            EditRow {
                icon: line.chip.icon,
                name: line.chip.name,
                kind: line.chip.kind,
                side: side.into(),
                ..Default::default()
            }
        });
        view.set_right(list(rows.collect()));
        view.set_right_title(t!(lang, "edit-chips").into());
        self.entries = chips.into_iter().map(|(id, _, _)| id).collect();
    }

    /// (The chip whose uses are counted follows the focus: its counts show
    /// for a chip of the deck too, and can be typed.)
    fn focused(&mut self, _ed: &Editor, at: Key) -> bool {
        match at.id {
            Control::EditRight => {
                if let Some(&id) = self.entries.get(at.row()) {
                    self.counting = Some((id, at.row()));
                }
            }
            Control::EditLeft => {
                if let Some(id) = self.dealt.get(at.row()).copied().flatten() {
                    self.counting = Some((id, self.row_counting(id).unwrap_or(0)));
                }
            }
            _ => {}
        }
        false
    }

    /// (Not the pointer's, while a count is being typed.)
    fn shown(&self, focus: Option<Key>, pointed: Option<Key>) -> Option<Key> {
        match focus.map(|k| k.id) {
            Some(Control::EditUsed | Control::EditSecond) => focus,
            _ => pointed.or(focus),
        }
    }

    fn detail(&self, ed: &Editor, at: Key) -> Option<Detail> {
        Some(chip_detail(ed.lang, ed.model, self.chip_at(at)?))
    }

    /// (The counts of the chip the focus is on, to type.)
    fn aside(&self, ed: &Editor, _shown: Option<Key>, view: &EditView) {
        let Some(id) = ed.focus.and_then(|at| self.chip_at(at)) else {
            view.set_counting(false);
            return;
        };
        let (used, second) = counts(ed.model, id);
        view.set_counting(true);
        view.set_used(used.to_string().into());
        view.set_has_second(second.is_some());
        view.set_second(second.unwrap_or(0).to_string().into());
    }

    fn hints(&self, ed: &Editor) -> Hints {
        let lang = ed.lang;
        let counted = [Control::EditRight, Control::EditUsed, Control::EditSecond];
        if !counted.into_iter().any(|id| ed.on(id)) {
            return Hints::Row(crate::edit::row_hints(self, ed));
        }
        let mut out = vec![(Keys::LeftRight, t!(lang, "hint-count"))];
        if ed.on(Control::EditRight) {
            out.push((Keys::Enter, t!(lang, "hint-type-count")));
        }
        out.push((Keys::Edit(EditKey::Remove), t!(lang, "hint-zero")));
        Hints::Row(out)
    }

    fn activate(&mut self, _ed: &Editor, at: Key) -> Vec<Do> {
        match at.id {
            Control::EditLeft => {
                let row = self.dealt.get(at.row()).copied().flatten();
                let row = row.and_then(|id| self.row_counting(id));
                row.map(|row| Do::Focus(Key::new(Control::EditRight, row as i32)))
                    .into_iter()
                    .collect()
            }
            Control::EditRight => {
                let Some(&id) = self.entries.get(at.row()) else {
                    return vec![];
                };
                self.counting = Some((id, at.row()));
                vec![Do::Focus(Key::new(Control::EditUsed, 0))]
            }
            _ => vec![],
        }
    }

    /// (Delete: the chip's uses are none.)
    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        let at = ed.focus?;
        if key != EditKey::Remove || ![Control::EditRight, Control::EditUsed, Control::EditSecond].contains(&at.id) {
            return None;
        }
        let id = self.chip_at(at);
        Some(id.map_or(vec![], |id| {
            vec![Do::Edit(set_used(id, 0)), Do::Edit(set_second(id, 0))]
        }))
    }

    fn go(&mut self, ed: &Editor, dir: Direction) -> Option<Vec<Do>> {
        match dir {
            Direction::Left => self.step(ed, -1),
            Direction::Right => self.step(ed, 1),
            Direction::Up | Direction::Down => None,
        }
    }

    /// (From a chip's counts, back to the chip: on a phone, the deck's, if
    /// the deck shows.)
    fn escape(&mut self, ed: &Editor) -> Option<Vec<Do>> {
        if !ed.on(Control::EditUsed) && !ed.on(Control::EditSecond) {
            return None;
        }
        let (id, row) = self.counting.unzip();
        let to = match ed.phone && !ed.adding {
            true => {
                let row = self.dealt.iter().position(|dealt| *dealt == id);
                Key::new(Control::EditLeft, row.unwrap_or(0) as i32)
            }
            false => Key::new(Control::EditRight, row.unwrap_or(0) as i32),
        };
        Some(vec![Do::Focus(to)])
    }

    fn clear(&mut self, _ed: &Editor) -> Option<Edit> {
        Some(Edit::AutoBattleData(AutoBattleDataEdit::ClearAll))
    }

    fn typed(&mut self, _ed: &Editor, field: Control, text: &str) -> Vec<Do> {
        let Some((id, _)) = self.counting else {
            return vec![];
        };
        let count = parse_count(text);
        vec![Do::Edit(match field {
            Control::EditUsed => set_used(id, count),
            _ => set_second(id, count),
        })]
    }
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
