//! The auto battle data, edited, on the page Tango shares with Nettai
//! (`@tayne-battlenetwork/auto-battle.slint`): the places the game deals by
//! how often each chip was used, and the chips that can be counted beside
//! them, with their uses. The uses of the chip the focus is on are stepped
//! with ← and →, and typed over the chips.

use super::sections;
use crate::edit::{matches, no_acts, refresh, Do, EditKey, Editor, Hints, Keys, Page};
use crate::folder::edit::{describe, library_row};
use crate::rows::{chip_cell, chip_name};
use crate::{Detail, EditView, EditorTab, LibraryRow, PlaceLine, RowActs, Tab};
use tango_gamesupport_common_dataview::model::{AutoBattleDataEdit, Edit, SaveModel};
use tango_gamesupport_common_dataview::rom::ChipClass;
use tango_i18n::t;
use tango_ui::{Control, Direction, Key, Part};

/// A count's most: what the save holds one in.
const MOST: usize = u16::MAX as usize;

/// What the chips are sorted by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Id,
    Name,
    Used,
}

/// (By their places in the page's own: `Words.auto-battle-sorts`.)
const SORTS: [Sort; 3] = [Sort::Id, Sort::Name, Sort::Used];

#[derive(Default)]
pub struct CountsPage {
    /// What each place was dealt.
    dealt: Vec<Option<usize>>,
    /// The place the cursor was last on.
    place: usize,
    /// The chip whose uses are being counted.
    counting: Option<usize>,
    /// What each row of the library is.
    entries: Vec<usize>,
    /// The library's row the focus was last on.
    row: usize,
}

impl CountsPage {
    /// The library's row that counts chip `id`'s uses.
    fn row_counting(&self, id: usize) -> Option<usize> {
        self.entries.iter().position(|&counted| counted == id)
    }

    /// The chip the focus is on, or whose counts it is on.
    fn chip_at(&self, at: Key) -> Option<usize> {
        match at.id {
            Control::LibRows => self.entries.get(at.row()).copied(),
            Control::PlacesPlace => self.dealt.get(at.row()).copied().flatten(),
            id if id.part() == Some(Part::Library) => self.counting,
            _ => None,
        }
    }

    /// Chip `id`'s uses, or its second ones, stepped `by`.
    fn stepped(ed: &Editor, id: usize, second: bool, by: i64) -> Vec<Do> {
        let (used, secondary) = counts(ed.model, id);
        let edit = match (second, secondary) {
            (false, _) => set_used(id, stepped(used, by)),
            (true, Some(n)) => set_second(id, stepped(n, by)),
            (true, None) => return vec![],
        };
        vec![Do::Edit(edit)]
    }

    /// The places, under their sections' titles.
    fn show_places(&mut self, ed: &Editor) {
        let (lang, model, view) = (ed.lang, ed.model, &ed.auto_battle);
        let columns = if ed.phone { 1 } else { 2 };
        let mut lines = vec![];
        let mut row = 0;
        self.dealt.clear();
        for (nth, section) in sections(lang, model).into_iter().enumerate() {
            lines.push(PlaceLine {
                title: true,
                text: section.title.into(),
                row: row as i32,
                section: nth as i32,
                ..Default::default()
            });
            row += 1;
            let runs = section.runs.into_iter();
            let places: Vec<Option<usize>> = runs
                .flat_map(|(chip, count)| std::iter::repeat_n(chip, count))
                .collect();
            for (at, chip) in places.iter().enumerate() {
                lines.push(PlaceLine {
                    number: at as i32 + 1,
                    chip: chip.map(|id| chip_cell(ed.lang, ed.model, id)).unwrap_or_default(),
                    place: self.dealt.len() as i32,
                    column: (at % columns) as i32,
                    row: (row + at / columns) as i32,
                    section: nth as i32,
                    ..Default::default()
                });
                self.dealt.push(*chip);
            }
            row += places.len().div_ceil(columns);
        }
        if let Some(lines) = refresh(view.get_lines(), lines) {
            view.set_lines(lines);
        }
        view.set_rows(row as i32);
        view.set_place(self.place as i32);
        view.set_filled(self.dealt.iter().flatten().count() as i32);
        view.set_places(self.dealt.len() as i32);
    }

    /// The chips that can be counted, and their uses.
    fn show_library(&mut self, ed: &Editor) {
        let (model, view) = (ed.model, &ed.auto_battle);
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
        chips.sort_by(|a, b| {
            let by = match SORTS.get(ed.sort).copied().unwrap_or(Sort::Id) {
                Sort::Id => a.0.cmp(&b.0),
                Sort::Name => a.1.cmp(&b.1),
                Sort::Used => a.2.cmp(&b.2),
            };
            let by = if ed.descending { by.reverse() } else { by };
            by.then(a.0.cmp(&b.0))
        });
        let rows = chips.iter().map(|(id, _, used)| LibraryRow {
            note: match counts(model, *id).1 {
                Some(second) => format!("{used} · {second}"),
                None => used.to_string(),
            }
            .into(),
            ..library_row(model, *id, chip_cell(ed.lang, ed.model, *id))
        });
        if let Some(rows) = refresh(view.get_chips(), rows.collect()) {
            view.set_chips(rows);
        }
        self.entries = chips.into_iter().map(|(id, _, _)| id).collect();
        view.set_search(ed.search.into());
        view.set_sort(ed.sort as i32);
        view.set_descending(ed.descending);
    }

    /// The chip whose uses are counted, and those.
    fn show_uses(&self, ed: &Editor) {
        let view = &ed.auto_battle;
        let name = self.counting.map(|id| chip_name(ed.lang, ed.model, id));
        let (used, second) = self.counting.map(|id| counts(ed.model, id)).unwrap_or_default();
        view.set_counting(name.unwrap_or_default().into());
        view.set_used(used.to_string().into());
        view.set_has_second(second.is_some());
        view.set_second(second.unwrap_or(0).to_string().into());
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

    fn main(&self, _upright: bool) -> Control {
        Control::PlacesPlace
    }

    fn sorts(&self, ed: &Editor) -> Vec<String> {
        let name = |sort| match sort {
            Sort::Id => t!(ed.lang, "folder-sort-id"),
            Sort::Name => t!(ed.lang, "folder-sort-name"),
            Sort::Used => t!(ed.lang, "auto-battle-data-edit-used"),
        };
        SORTS.into_iter().map(name).collect()
    }

    /// (The most used first.)
    fn descends(&self, sort: usize) -> bool {
        SORTS.get(sort) == Some(&Sort::Used)
    }

    fn show(&mut self, ed: &Editor, view: &EditView) {
        view.set_page(EditorTab::AutoBattle);
        let page = &ed.auto_battle;
        page.set_counted(true);
        page.set_used_nav(Control::LibUsed);
        page.set_second_nav(Control::LibSecond);
        page.set_step_nav(Control::LibStep);
        self.show_places(ed);
        self.show_library(ed);
        self.show_uses(ed);
    }

    /// (The chip whose uses are counted follows the focus.)
    fn focused(&mut self, ed: &Editor, at: Key) -> bool {
        let view = &ed.auto_battle;
        view.set_in_library(at.id.part() == Some(Part::Library));
        match at.id {
            Control::LibRows => self.row = at.row(),
            Control::PlacesPlace => {
                self.place = at.row();
                view.set_place(at.index);
            }
            _ => return false,
        }
        if let Some(id) = self.chip_at(at) {
            self.counting = Some(id);
            self.show_uses(ed);
        }
        false
    }

    /// (Not the pointer's, while a count is being typed.)
    fn shown(&self, focus: Option<Key>, pointed: Option<Key>) -> Option<Key> {
        match focus.map(|k| k.id) {
            Some(Control::LibUsed | Control::LibSecond) => focus,
            _ => pointed.or(focus),
        }
    }

    fn detail(&self, _ed: &Editor, _at: Key) -> Option<Detail> {
        None
    }

    fn aside(&self, ed: &Editor, shown: Option<Key>, _view: &EditView) {
        let id = shown.and_then(|at| self.chip_at(at));
        let detail = id.map(|id| describe(ed.lang, ed.model, id, chip_cell(ed.lang, ed.model, id)));
        ed.auto_battle.set_detail(detail.unwrap_or_default());
    }

    fn acts(&self, _ed: &Editor, _at: Key) -> RowActs {
        no_acts()
    }

    fn hints(&self, ed: &Editor) -> Hints {
        let lang = ed.lang;
        let counted = [Control::LibRows, Control::LibUsed, Control::LibSecond];
        if !counted.into_iter().any(|id| ed.on(id)) {
            return Hints::Row(crate::edit::row_hints(self, ed));
        }
        let mut out = vec![(Keys::LeftRight, t!(lang, "hint-count"))];
        if ed.on(Control::LibRows) {
            out.push((Keys::Enter, t!(lang, "hint-type-count")));
        }
        out.push((Keys::Edit(EditKey::Remove), t!(lang, "hint-zero")));
        Hints::Row(out)
    }

    fn does(&self, ed: &Editor, at: Key) -> Option<String> {
        (at.id == Control::PlacesPlace).then(|| t!(ed.lang, "edit-library"))
    }

    fn activate(&mut self, ed: &Editor, at: Key) -> Vec<Do> {
        match at.id {
            // The keys go on to the chip in the library, and a phone's
            // opens. The pointer goes there by itself.
            Control::PlacesPlace => {
                let counted = self.chip_at(at).and_then(|id| self.row_counting(id));
                let row = counted.unwrap_or(self.row).min(self.entries.len().saturating_sub(1));
                let library = match self.entries.is_empty() {
                    true => Key::new(Control::LibSearch, 0),
                    false => Key::new(Control::LibRows, row as i32),
                };
                match (ed.upright, ed.keys) {
                    (true, _) => vec![Do::Library(Some(library))],
                    (false, true) => vec![Do::Focus(library)],
                    (false, false) => vec![],
                }
            }
            Control::LibRows if ed.keys => vec![Do::Focus(Key::new(Control::LibUsed, 0))],
            // (The buttons, in a row: one fewer and one more of each count.)
            Control::LibStep => {
                let by = if at.index % 2 == 0 { -1 } else { 1 };
                let id = self.counting;
                id.map_or(vec![], |id| CountsPage::stepped(ed, id, at.index >= 2, by))
            }
            Control::Clear => {
                self.place = 0;
                let clear = Edit::AutoBattleData(AutoBattleDataEdit::ClearAll);
                vec![
                    Do::Edit(clear),
                    Do::Library(None),
                    Do::Focus(Key::new(Control::PlacesPlace, 0)),
                ]
            }
            _ => vec![],
        }
    }

    /// (Delete: the chip's uses are none.)
    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        let at = ed.focus.filter(|_| key == EditKey::Remove)?;
        let id = self.chip_at(at)?;
        let mut done = vec![Do::Edit(set_used(id, 0))];
        if counts(ed.model, id).1.is_some() {
            done.push(Do::Edit(set_second(id, 0)));
        }
        Some(done)
    }

    /// Left and right on a chip's uses: one fewer, or one more.
    fn go(&mut self, ed: &Editor, dir: Direction) -> Option<Vec<Do>> {
        let by = match dir {
            Direction::Left => -1,
            Direction::Right => 1,
            Direction::Up | Direction::Down => return None,
        };
        let at = ed.focus?;
        let second = match at.id {
            Control::LibRows | Control::LibUsed => false,
            Control::LibSecond => true,
            _ => return None,
        };
        Some(CountsPage::stepped(ed, self.chip_at(at)?, second, by))
    }

    /// (From a chip's counts, back to the chip.)
    fn escape(&mut self, ed: &Editor) -> Option<Vec<Do>> {
        if !ed.on(Control::LibUsed) && !ed.on(Control::LibSecond) {
            return None;
        }
        let row = self.counting.and_then(|id| self.row_counting(id));
        let row = row.unwrap_or(0) as i32;
        Some(vec![Do::Focus(Key::new(Control::LibRows, row))])
    }

    fn home(&mut self, ed: &Editor) -> Option<Key> {
        (!ed.on(Control::PlacesPlace)).then(|| Key::new(Control::PlacesPlace, self.place as i32))
    }

    fn clear(&mut self, _ed: &Editor) -> Option<Edit> {
        Some(Edit::AutoBattleData(AutoBattleDataEdit::ClearAll))
    }

    fn leave(&mut self) -> Vec<Edit> {
        self.place = 0;
        self.row = 0;
        vec![]
    }

    fn typed(&mut self, _ed: &Editor, field: Control, text: &str) -> Vec<Do> {
        let Some(id) = self.counting else {
            return vec![];
        };
        let count = parse_count(text);
        vec![Do::Edit(match field {
            Control::LibUsed => set_used(id, count),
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
