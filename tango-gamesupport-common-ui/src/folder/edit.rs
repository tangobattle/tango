//! The folder, edited, on the page Tango shares with Nettai
//! (`@tayne-battlenetwork/folder.slint`): its slots, and the chips the game
//! allows, a row for each code. A slot is marked, the one the cursor was
//! last on: the next chip chosen goes in it, in place of the one there, and
//! the mark goes on to the next.

use super::limits;
use crate::edit::{acts_of, matches, refresh, Do, EditKey, Editor, Hints, Keys, Landing, Page};
use crate::rows::{chip_name, crop_icon, list, one_line, picture};
use crate::{rules, Detail, EditPage, EditView, RowActs, Tab};
use crate::{ChipCell, ChipDetail, ChipKind, ChipMark, FolderCount, FolderCountKind, LibraryRow};
use slint::Image;
use std::collections::HashMap;
use tango_gamesupport_common_dataview::build::{BuildViolationKind, FolderSelections, FolderUsage};
use tango_gamesupport_common_dataview::model::{ChipEdit, Edit, SaveModel};
use tango_gamesupport_common_dataview::rom::{self, ChipClass};
use tango_gamesupport_common_dataview::save::{Chip, ChipCode, FolderLimits};
use tango_i18n::t;
use tango_ui::{Control, Direction, Key, Part};
use unic_langid::LanguageIdentifier;

/// What the library sorts by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Id,
    Name,
    Code,
    Attack,
    Mb,
    Element,
}

/// (By their places in the page's own: `Words.folder-sorts`.)
const SORTS: [Sort; 6] = [Sort::Id, Sort::Name, Sort::Code, Sort::Attack, Sort::Mb, Sort::Element];

/// How many slots a column of the page has.
const COLUMN: usize = 15;

pub struct FolderPage {
    /// The slot marked: the library's next chip goes in it.
    filling: usize,
    /// The row being moved.
    moving: Option<usize>,
    /// The Tag chips picked: a pair is set once there are two.
    tags: Vec<usize>,
    /// What each row of the library is.
    entries: Vec<(usize, ChipCode)>,
    /// The library's row the focus was last on.
    row: usize,
    /// Why the last thing asked for wasn't done.
    notice: String,
    /// What the page moves by: chips refused, and put in or moved, counted.
    refused: i32,
    landed: i32,
}

impl FolderPage {
    pub fn new(model: &SaveModel) -> FolderPage {
        FolderPage {
            filling: 0,
            moving: None,
            tags: tags(model).map(Vec::from).unwrap_or_default(),
            entries: vec![],
            row: 0,
            notice: String::new(),
            refused: 0,
            landed: 0,
        }
    }

    /// The Tag chips picked, as the save now has them: one picked alone
    /// stays picked.
    fn follow_tags(&mut self, model: &SaveModel) {
        if let Some(pair) = tags(model) {
            self.tags = pair.to_vec();
        } else if self.tags.len() > 1 {
            self.tags.clear();
        }
    }

    /// Why something wasn't done, said with the chip.
    fn say(&mut self, why_not: String) -> Vec<Do> {
        self.notice = why_not;
        vec![]
    }

    /// A chip came to a slot, which flashes.
    fn land(&mut self, ed: &Editor, slot: usize) {
        self.landed += 1;
        ed.folder.set_landed(slot as i32);
        ed.folder.set_landed_seq(self.landed);
    }

    /// The focus, on slot `to` (the library's sheet shut).
    fn back_to(to: usize) -> [Do; 2] {
        [Do::Library(None), Do::Focus(Key::new(Control::Slot, to as i32))]
    }

    /// The library's row `row` put in the marked slot, in place of the chip
    /// there; or, if it can't be, its row shaken and why said.
    fn put(&mut self, ed: &Editor, row: usize) -> Option<Do> {
        let &(id, code) = self.entries.get(row)?;
        if let Some(why_not) = Adding::to(ed.model, self.filling)?.breaks(ed.lang, ed.model, id) {
            self.refused += 1;
            ed.folder.set_refused(row as i32);
            ed.folder.set_refused_seq(self.refused);
            self.notice = why_not;
            return None;
        }
        let slot = self.filling;
        self.notice.clear();
        self.tags.retain(|&t| t != slot);
        self.land(ed, slot);
        let chip = Some(Chip { id, code });
        Some(Do::Edit(Edit::Chips(ChipEdit::PutChip { slot, chip })))
    }

    /// And the mark on to the next slot.
    fn put_next(&mut self, ed: &Editor, row: usize) -> Vec<Do> {
        let Some(put) = self.put(ed, row) else { return vec![] };
        self.filling = (self.filling + 1).min(size(ed.model).saturating_sub(1));
        [put].into_iter().chain(FolderPage::back_to(self.filling)).collect()
    }

    /// Or in slot `to`, the slot then marked.
    fn put_at(&mut self, ed: &Editor, row: usize, to: usize) -> Vec<Do> {
        let was = std::mem::replace(&mut self.filling, to);
        let Some(put) = self.put(ed, row) else {
            self.filling = was;
            return vec![];
        };
        [put].into_iter().chain(FolderPage::back_to(to)).collect()
    }

    /// The chip in a slot moved to another, and the focus with it.
    fn move_row(&mut self, ed: &Editor, from: usize, to: usize) -> Vec<Do> {
        if !holds(ed.model, from) || to >= size(ed.model) {
            return vec![];
        }
        self.moving = None;
        self.filling = to;
        self.notice.clear();
        let edit = (from != to).then_some(Do::Edit(Edit::Chips(ChipEdit::MoveChip { from, to })));
        if edit.is_some() {
            self.land(ed, to);
        }
        edit.into_iter()
            .chain([Do::Focus(Key::new(Control::Slot, to as i32))])
            .collect()
    }

    /// The chip in a slot taken out. (Its slot stays where it is, empty, to
    /// be filled.)
    fn take_out(&mut self, ed: &Editor, slot: usize) -> Vec<Do> {
        if !holds(ed.model, slot) {
            return vec![];
        }
        self.moving = None;
        self.tags.retain(|&t| t != slot);
        self.filling = slot;
        vec![Do::Edit(Edit::Chips(ChipEdit::PutChip { slot, chip: None }))]
    }

    fn toggle_regular(&mut self, ed: &Editor, slot: usize) -> Vec<Do> {
        self.notice.clear();
        let (lang, model) = (ed.lang, ed.model);
        let Some(view) = model.save.view_chips() else {
            return vec![];
        };
        let folder = view.equipped_folder_index();
        let Some(regular) = view.regular_chip_index(folder) else {
            return self.say(t!(lang, "edit-no-regular"));
        };
        let Some(chip) = view.chip(folder, slot) else {
            return vec![];
        };
        if regular != Some(slot) {
            if self.tags.contains(&slot) {
                return self.say(t!(lang, "edit-tag-not-regular"));
            }
            let mb = model.assets.chip(chip.id).map(|c| c.mb()).unwrap_or(0);
            if let Some(cap) = limits(model).reg_memory.filter(|&cap| mb > cap) {
                let kind = BuildViolationKind::RegularChipExceedsMemory {
                    used: mb as u32,
                    limit: cap as u32,
                };
                return self.say(rules::reason(lang, kind));
            }
        }
        vec![Do::Edit(Edit::Chips(ChipEdit::ToggleRegular { slot }))]
    }

    fn toggle_tag(&mut self, ed: &Editor, slot: usize) -> Vec<Do> {
        self.notice.clear();
        let (lang, model) = (ed.lang, ed.model);
        let Some(view) = model.save.view_chips() else {
            return vec![];
        };
        let folder = view.equipped_folder_index();
        if view.tag_chip_indexes(folder).is_none() {
            return self.say(t!(lang, "edit-no-tag"));
        }
        let regular = view.regular_chip_index(folder).flatten();
        let Some(chip) = view.chip(folder, slot) else {
            return vec![];
        };
        if let Some(at) = self.tags.iter().position(|&t| t == slot) {
            self.tags.remove(at);
            return vec![Do::Edit(Edit::Chips(ChipEdit::SetTags(None)))];
        }
        if regular == Some(slot) {
            return self.say(t!(lang, "edit-regular-not-tag"));
        }
        if self.tags.len() >= 2 {
            return self.say(t!(lang, "edit-two-tags"));
        }
        let mb = |slot: usize| {
            let chip = view.chip(folder, slot)?;
            model.assets.chip(chip.id).map(|c| c.mb() as u32)
        };
        let used = self.tags.iter().map(|&s| mb(s).unwrap_or(0)).sum::<u32>()
            + model.assets.chip(chip.id).map(|c| c.mb() as u32).unwrap_or(0);
        if let Some(limit) = limits(model).tag_memory.filter(|&budget| used > budget) {
            let kind = BuildViolationKind::TagChipsExceedMemory { used, limit };
            return self.say(rules::reason(lang, kind));
        }
        self.tags.push(slot);
        match self.tags[..] {
            [a, b] => vec![Do::Edit(Edit::Chips(ChipEdit::SetTags(Some([a, b]))))],
            _ => vec![],
        }
    }

    /// The folder's slots, and what they hold of its limits.
    fn show_folder(&self, ed: &Editor) {
        let (lang, model, view) = (ed.lang, ed.model, &ed.folder);
        let Some(chips) = model.save.view_chips() else { return };
        let folder = chips.equipped_folder_index();
        let size = chips.folder_size();
        let regular = chips.regular_chip_index(folder);
        let limits = limits(model);
        let usage = FolderUsage::scan(model.save.as_ref(), model.assets.as_ref(), folder);
        let selections = FolderSelections {
            regular: regular.flatten(),
            tags: match self.tags[..] {
                [a, b] => Some([a, b]),
                _ => None,
            },
        };
        let slots = (0..size).map(|slot| {
            let chip = chips.chip(folder, slot);
            let issues = usage.issues_for_slot(
                model.save.as_ref(),
                model.assets.as_ref(),
                folder,
                slot,
                &limits,
                selections,
            );
            ChipCell {
                mark: match self.tags.iter().position(|&t| t == slot) {
                    Some(0) => ChipMark::Tag1,
                    Some(_) => ChipMark::Tag2,
                    None if regular.flatten() == Some(slot) => ChipMark::Regular,
                    None => ChipMark::None,
                },
                flagged: !issues.is_empty(),
                ..chip.map(|chip| cell(lang, model, &chip)).unwrap_or_default()
            }
        });
        if let Some(slots) = refresh(view.get_slots(), slots.collect()) {
            view.set_slots(slots);
        }
        view.set_slot(self.moving.unwrap_or(self.filling) as i32);
        view.set_has_regular(regular.is_some());
        view.set_has_tags(chips.tag_chip_indexes(folder).is_some());

        let filled = (0..size).filter(|&s| chips.chip(folder, s).is_some()).count();
        view.set_holds(filled > 0);
        let count = |kind, value: usize, limit: Option<usize>| {
            limit.map(|limit| FolderCount {
                kind,
                value: value as i32,
                limit: limit as i32,
                over: value > limit,
            })
        };
        let full = FolderCount {
            kind: FolderCountKind::Chips,
            value: filled as i32,
            limit: size as i32,
            over: filled != size,
        };
        let counts = [
            Some(full),
            count(FolderCountKind::Navi, usage.navi, limits.navi_limit),
            count(FolderCountKind::Mega, usage.mega, limits.mega_limit),
            count(FolderCountKind::Giga, usage.giga, limits.giga_limit),
            count(FolderCountKind::Dark, usage.dark, limits.dark_limit),
        ];
        view.set_counts(list(counts.into_iter().flatten().collect()));
        let mb = |slot: usize| {
            let chip = chips.chip(folder, slot)?;
            Some(usize::from(model.assets.chip(chip.id)?.mb()))
        };
        let regular = regular.flatten().and_then(mb).unwrap_or(0);
        let tags = self.tags.iter().copied().filter_map(mb).sum();
        let memories = [
            count(FolderCountKind::Regular, regular, limits.reg_memory.map(usize::from)),
            count(FolderCountKind::Tag, tags, limits.tag_memory.map(|mb| mb as usize)),
        ];
        view.set_memories(list(memories.into_iter().flatten().collect()));
    }

    /// The library: one row for each code of each chip the game allows.
    fn show_library(&mut self, ed: &Editor) {
        let (lang, model, view) = (ed.lang, ed.model, &ed.folder);
        let found = matches(ed.search);
        let mut entries = chip_entries(model, self.sort(ed), ed.descending);
        entries.retain(|(_, name, _)| found(name));
        let adding = Adding::to(model, self.filling);
        let have_mb = model.assets.chips_have_mb();
        let held = copies(model);
        let rows = entries.iter().map(|(id, _, code)| {
            let chip = cell(lang, model, &Chip { id: *id, code: *code });
            let info = model.assets.chip(*id);
            let why_not = adding.as_ref().and_then(|adding| adding.breaks(lang, model, *id));
            let refused = why_not.is_some();
            let held = held.get(id).map(|n| format!("×{n}"));
            let mb = info.as_ref().filter(|_| have_mb).map(|i| format!("{} MB", i.mb()));
            let attack = info.as_ref().map(|i| i.attack_power()).filter(|&attack| attack > 0);
            LibraryRow {
                icon: chip.icon,
                name: chip.name,
                kind: chip.kind,
                note: why_not.or(held).unwrap_or_default().into(),
                refused,
                megabytes: mb.unwrap_or_default().into(),
                attack: attack.map(|a| a.to_string()).unwrap_or_default().into(),
                element: chip.element,
                code: chip.code,
                version: Default::default(),
            }
        });
        if let Some(rows) = refresh(view.get_rows(), rows.collect()) {
            view.set_rows(rows);
        }
        self.entries = entries.into_iter().map(|(id, _, code)| (id, code)).collect();
        view.set_search(ed.search.into());
        view.set_sort(ed.sort as i32);
        view.set_descending(ed.descending);
    }

    fn sort(&self, ed: &Editor) -> Sort {
        SORTS.get(ed.sort).copied().unwrap_or(Sort::Id)
    }
}

/// The Tag chips the save has, if it has a pair.
fn tags(model: &SaveModel) -> Option<[usize; 2]> {
    let view = model.save.view_chips()?;
    view.tag_chip_indexes(view.equipped_folder_index()).flatten()
}

/// How many slots the folder has.
fn size(model: &SaveModel) -> usize {
    model.save.view_chips().map(|v| v.folder_size()).unwrap_or(0)
}

/// Whether a slot has a chip in it.
fn holds(model: &SaveModel, slot: usize) -> bool {
    let view = model.save.view_chips();
    view.is_some_and(|v| v.chip(v.equipped_folder_index(), slot).is_some())
}

/// What a chip's name is colored by.
fn kind(info: &dyn rom::Chip) -> ChipKind {
    match info.class() {
        _ if info.dark() => ChipKind::Dark,
        ChipClass::Mega => ChipKind::Mega,
        ChipClass::Giga => ChipKind::Giga,
        _ => ChipKind::Standard,
    }
}

fn element(model: &SaveModel, info: &dyn rom::Chip) -> Image {
    let icon = model.assets.element_icon(info.element());
    icon.map(|icon| picture(&icon)).unwrap_or_default()
}

/// A chip as a slot shows it.
fn cell(lang: &LanguageIdentifier, model: &SaveModel, chip: &Chip) -> ChipCell {
    let info = model.assets.chip(chip.id);
    let info = info.as_deref();
    ChipCell {
        there: true,
        icon: info.map(|i| picture(&crop_icon(i.icon()))).unwrap_or_default(),
        name: chip_name(lang, model, chip.id).into(),
        kind: info.map(kind).unwrap_or(ChipKind::Standard),
        element: info.map(|i| element(model, i)).unwrap_or_default(),
        code: chip.code.to_string().into(),
        ..Default::default()
    }
}

/// How many of each chip the folder has.
fn copies(model: &SaveModel) -> HashMap<usize, usize> {
    let mut copies = HashMap::new();
    if let Some(view) = model.save.view_chips() {
        let folder = view.equipped_folder_index();
        for chip in (0..view.folder_size()).filter_map(|slot| view.chip(folder, slot)) {
            *copies.entry(chip.id).or_default() += 1;
        }
    }
    copies
}

impl Page for FolderPage {
    fn tab(&self) -> Tab {
        Tab::Folder
    }

    fn sorts(&self, ed: &Editor) -> Vec<String> {
        let lang = ed.lang;
        let name = |sort| match sort {
            Sort::Id => t!(lang, "folder-sort-id"),
            Sort::Name => t!(lang, "folder-sort-name"),
            Sort::Code => t!(lang, "folder-sort-code"),
            Sort::Attack => t!(lang, "folder-sort-attack"),
            Sort::Mb => t!(lang, "folder-sort-mb"),
            Sort::Element => t!(lang, "folder-sort-element"),
        };
        SORTS.into_iter().map(name).collect()
    }

    /// (The strongest first.)
    fn descends(&self, sort: usize) -> bool {
        SORTS.get(sort) == Some(&Sort::Attack)
    }

    fn main(&self, _upright: bool) -> Control {
        Control::Slot
    }

    fn show(&mut self, ed: &Editor, view: &EditView) {
        self.follow_tags(ed.model);
        view.set_page(EditPage::Folder);
        self.show_folder(ed);
        self.show_library(ed);
    }

    /// (The mark follows the cursor; why something wasn't done is said until
    /// the focus moves.)
    fn focused(&mut self, ed: &Editor, at: Key) -> bool {
        ed.folder.set_in_library(at.id.part() == Some(Part::Library));
        if at.id == Control::LibRows {
            self.row = at.row();
        }
        let moved = at.id == Control::Slot && self.filling != at.row();
        if moved {
            self.filling = at.row();
        }
        let said = !std::mem::take(&mut self.notice).is_empty();
        moved || said
    }

    fn detail(&self, _ed: &Editor, _at: Key) -> Option<Detail> {
        None
    }

    fn aside(&self, ed: &Editor, shown: Option<Key>, _view: &EditView) {
        let (lang, model) = (ed.lang, ed.model);
        let row = shown.filter(|at| at.id == Control::LibRows).map(Key::row);
        let (chip, fault) = match row.and_then(|row| self.entries.get(row)) {
            Some(&(id, code)) => {
                let adding = Adding::to(model, self.filling);
                let fault = adding.and_then(|adding| adding.breaks(lang, model, id));
                (Some(Chip { id, code }), fault.unwrap_or_default())
            }
            None => {
                let slot = shown.filter(|at| at.id == Control::Slot).map_or(self.filling, Key::row);
                let view = model.save.view_chips();
                let chip = view.and_then(|v| v.chip(v.equipped_folder_index(), slot));
                (chip, rules::on_slot(lang, model, Tab::Folder, slot).join(" · "))
            }
        };
        let mut detail = ChipDetail {
            problem: self.notice.as_str().into(),
            fault: fault.into(),
            ..Default::default()
        };
        if let Some(chip) = chip {
            let info = model.assets.chip(chip.id);
            let info = info.as_deref();
            let mut facts = vec![];
            if let Some(info) = info {
                if model.assets.chips_have_mb() {
                    facts.push(format!("{} MB", info.mb()));
                }
                if info.attack_power() > 0 {
                    facts.push(format!("{} {}", t!(lang, "folder-sort-attack"), info.attack_power()));
                }
            }
            let held = copies(model).get(&chip.id).copied().unwrap_or(0);
            facts.push(format!("{} {held}", t!(lang, "edit-copies")));
            let cell = cell(lang, model, &chip);
            detail.there = true;
            detail.art = info.map(|i| picture(&i.image())).unwrap_or_default();
            detail.name = cell.name;
            detail.kind = cell.kind;
            detail.code = cell.code;
            detail.element = cell.element;
            let description = info.and_then(|i| i.description()).map(|d| one_line(&d));
            detail.description = description.unwrap_or_default().into();
            detail.facts = list(facts.into_iter().map(Into::into).collect());
        }
        ed.folder.set_detail(detail);
    }

    fn acts(&self, ed: &Editor, at: Key) -> RowActs {
        if at.id != Control::Slot || !holds(ed.model, at.row()) {
            return crate::edit::no_acts();
        }
        let Some(chips) = ed.model.save.view_chips() else {
            return crate::edit::no_acts();
        };
        let folder = chips.equipped_folder_index();
        RowActs {
            regular: chips.regular_chip_index(folder).is_some(),
            tag: chips.tag_chip_indexes(folder).is_some(),
            remove: true,
            ..acts_of(at)
        }
    }

    fn does(&self, ed: &Editor, at: Key) -> Option<String> {
        let lang = ed.lang;
        Some(match at.id {
            Control::Slot if holds(ed.model, at.row()) => t!(lang, "hint-replace"),
            Control::Slot => t!(lang, "hint-add"),
            Control::LibRows => t!(lang, "hint-put-in"),
            _ => return None,
        })
    }

    fn hints(&self, ed: &Editor) -> Hints {
        match self.moving {
            Some(_) => moving_hints(ed.lang),
            None => Hints::Row(crate::edit::row_hints(self, ed)),
        }
    }

    fn reorders(&self) -> bool {
        true
    }

    fn activate(&mut self, ed: &Editor, at: Key) -> Vec<Do> {
        let library = match self.entries.len() {
            0 => Key::new(Control::LibSearch, 0),
            rows => Key::new(Control::LibRows, self.row.min(rows - 1) as i32),
        };
        match at.id {
            Control::Slot if self.moving.is_some() => {
                self.moving = None;
                vec![]
            }
            // The keys go on to the library, for what to put there, and a
            // phone's library opens. The pointer goes there by itself: the
            // slot clicked is marked.
            Control::Slot => {
                self.filling = at.row();
                match (ed.upright, ed.keys) {
                    (true, _) => vec![Do::Library(Some(library))],
                    (false, true) => vec![Do::Focus(library)],
                    (false, false) => vec![],
                }
            }
            Control::LibRows => self.put_next(ed, at.row()),
            // (What a slot's keys do, for one with no keys.)
            Control::LibRegular => self.toggle_regular(ed, self.filling),
            Control::LibTag => self.toggle_tag(ed, self.filling),
            Control::LibRemove => {
                let out = self.take_out(ed, self.filling);
                out.into_iter().chain(FolderPage::back_to(self.filling)).collect()
            }
            Control::Clear => {
                let clear = self.clear(ed).map(Do::Edit);
                clear.into_iter().chain(FolderPage::back_to(0)).collect()
            }
            _ => vec![],
        }
    }

    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        let at = ed.focus.filter(|at| at.id == Control::Slot)?.row();
        Some(match key {
            EditKey::Regular => self.toggle_regular(ed, at),
            EditKey::Tag => self.toggle_tag(ed, at),
            EditKey::Move => {
                self.moving = match self.moving {
                    None if holds(ed.model, at) => Some(at),
                    _ => None,
                };
                vec![]
            }
            EditKey::Remove => self.take_out(ed, at),
            EditKey::Compress | EditKey::Sort => return None,
        })
    }

    /// (A row being moved goes with the focus.)
    fn go(&mut self, ed: &Editor, dir: Direction) -> Option<Vec<Do>> {
        let from = self.moving?;
        let to = match dir {
            Direction::Up => from.checked_sub(1),
            Direction::Down => Some(from + 1).filter(|&to| to < size(ed.model)),
            // (The other column.)
            Direction::Left => from.checked_sub(COLUMN).filter(|_| !ed.phone),
            Direction::Right => Some(from + COLUMN).filter(|&to| !ed.phone && to < size(ed.model)),
        };
        let Some(to) = to else { return Some(vec![]) };
        let done = self.move_row(ed, from, to);
        self.moving = Some(to);
        Some(done)
    }

    fn escape(&mut self, _ed: &Editor) -> Option<Vec<Do>> {
        self.moving.take().map(|_| vec![])
    }

    fn home(&mut self, ed: &Editor) -> Option<Key> {
        (!ed.on(Control::Slot)).then(|| Key::new(Control::Slot, self.filling as i32))
    }

    /// (A chip in place of the slot's.)
    fn lands(&self, ed: &Editor, from: Key, onto: usize) -> Option<Landing> {
        let to = onto.min(size(ed.model).checked_sub(1)?);
        Some(match from.id {
            Control::LibRows => {
                let &(id, code) = self.entries.get(from.row())?;
                ed.folder.set_ghost(cell(ed.lang, ed.model, &Chip { id, code }));
                Landing::On(to)
            }
            _ => Landing::Between(to),
        })
    }

    fn dropped(&mut self, ed: &Editor, from: Key, to: Landing) -> Vec<Do> {
        let (Landing::On(to) | Landing::Between(to)) = to;
        match from.id {
            Control::LibRows => self.put_at(ed, from.row(), to),
            _ => self.move_row(ed, from.row(), to),
        }
    }

    fn clear(&mut self, _ed: &Editor) -> Option<Edit> {
        self.tags.clear();
        self.filling = 0;
        self.moving = None;
        self.notice.clear();
        Some(Edit::Chips(ChipEdit::ClearFolder))
    }

    fn leave(&mut self) -> Vec<Edit> {
        self.filling = 0;
        self.row = 0;
        self.moving = None;
        self.notice.clear();
        vec![]
    }
}

/// The hints while a row is being moved.
pub(crate) fn moving_hints(lang: &LanguageIdentifier) -> Hints {
    Hints::Only(vec![
        (Keys::UpDown, t!(lang, "hint-move")),
        (Keys::Back, t!(lang, "hint-drop")),
    ])
}

/// The folder, as a chip put in its marked slot from the library finds it.
struct Adding {
    /// What there is of each kind besides the chip in the slot, which
    /// doesn't count against the one put in.
    usage: FolderUsage,
    limits: FolderLimits,
}

impl Adding {
    fn to(model: &SaveModel, slot: usize) -> Option<Adding> {
        let view = model.save.view_chips()?;
        let folder = view.equipped_folder_index();
        let gone = view.chip(folder, slot);
        let mut usage = FolderUsage::scan(model.save.as_ref(), model.assets.as_ref(), folder);
        if let Some(gone) = &gone {
            if let Some(n) = usage.copies.get_mut(&gone.id) {
                *n = n.saturating_sub(1);
            }
            if let Some(info) = model.assets.chip(gone.id) {
                match (info.dark(), info.class()) {
                    (true, _) => usage.dark = usage.dark.saturating_sub(1),
                    (false, ChipClass::Navi) => usage.navi = usage.navi.saturating_sub(1),
                    (false, ChipClass::Mega) => usage.mega = usage.mega.saturating_sub(1),
                    (false, ChipClass::Giga) => usage.giga = usage.giga.saturating_sub(1),
                    _ => {}
                }
            }
        }
        Some(Adding {
            usage,
            limits: limits(model),
        })
    }

    /// The rule that chip `id` put in would break, if one.
    fn breaks(&self, lang: &LanguageIdentifier, model: &SaveModel, id: usize) -> Option<String> {
        let issues = self.usage.chip_issues(model.assets.as_ref(), id, &self.limits, 1);
        issues.first().map(|issue| rules::reason(lang, *issue))
    }
}

/// Every chip the game allows, once for each of its codes, sorted.
fn chip_entries(model: &SaveModel, sort: Sort, descending: bool) -> Vec<(usize, String, ChipCode)> {
    let assets = model.assets.as_ref();
    let mut rows = vec![];
    for id in 0..assets.num_chips() {
        if !model.chip_is_legal(id) {
            continue;
        }
        let Some(info) = assets.chip(id) else { continue };
        let Some(name) = info.name() else { continue };
        let key = (info.attack_power(), info.element(), info.mb());
        for code in info.codes().into_iter().filter_map(ChipCode::from_char) {
            rows.push((id, name.clone(), code, key));
        }
    }
    rows.sort_by(|a, b| {
        let by = match sort {
            Sort::Id => a.0.cmp(&b.0),
            Sort::Name => a.1.cmp(&b.1),
            Sort::Code => a.2.cmp(&b.2),
            Sort::Attack => a.3 .0.cmp(&b.3 .0),
            Sort::Element => a.3 .1.cmp(&b.3 .1),
            Sort::Mb => a.3 .2.cmp(&b.3 .2),
        };
        let by = if descending { by.reverse() } else { by };
        by.then(a.0.cmp(&b.0)).then(a.2.cmp(&b.2))
    });
    rows.into_iter().map(|(id, name, code, _)| (id, name, code)).collect()
}
