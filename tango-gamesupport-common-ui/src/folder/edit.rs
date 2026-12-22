//! The folder, edited: its slots on the left, the chips the game allows on
//! the right, a row for each code. A slot is marked, the one the cursor was
//! last on: the next chip chosen goes in it, in place of the one there, and
//! the mark goes on to the next.

use super::limits;
use crate::edit::{acts_of, matches, set_left, Do, EditKey, Editor, Hints, Keys, Landing, Page};
use crate::rows::{chip_detail, chip_line, list};
use crate::{rules, BuildCount, Detail, EditPage, EditRow, EditView, RowActs, Tab};
use tango_gamesupport_common_dataview::build::{BuildViolationKind, FolderSelections, FolderUsage};
use tango_gamesupport_common_dataview::model::{ChipEdit, Edit, SaveModel};
use tango_gamesupport_common_dataview::rom::ChipClass;
use tango_gamesupport_common_dataview::save::{Chip, ChipCode, FolderLimits};
use tango_i18n::t;
use tango_ui::{Control, Direction, Key};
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

const SORTS: [Sort; 6] = [Sort::Id, Sort::Name, Sort::Code, Sort::Attack, Sort::Mb, Sort::Element];

pub struct FolderPage {
    /// The slot marked: the library's next chip goes in it.
    filling: usize,
    /// The row being moved.
    moving: Option<usize>,
    /// The Tag chips picked: a pair is set once there are two.
    tags: Vec<usize>,
    /// What each row of the library is.
    entries: Vec<(usize, ChipCode)>,
}

impl FolderPage {
    pub fn new(model: &SaveModel) -> FolderPage {
        FolderPage {
            filling: 0,
            moving: None,
            tags: tags(model).map(Vec::from).unwrap_or_default(),
            entries: vec![],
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

    /// A chip of the library put in the marked slot, in place of the one
    /// there, and the mark on to the next; or why it can't be.
    fn put(&mut self, ed: &Editor, id: usize, code: ChipCode) -> Result<Vec<Do>, Option<String>> {
        let Some(adding) = Adding::to(ed.model, self.filling) else {
            return Err(None);
        };
        if let Some(why_not) = adding.breaks(ed.lang, ed.model, id) {
            return Err(Some(why_not));
        }
        let slot = self.filling;
        self.tags.retain(|&t| t != slot);
        self.filling = (slot + 1).min(size(ed.model).saturating_sub(1));
        let chip = Some(Chip { id, code });
        Ok(vec![
            Do::Edit(Edit::Chips(ChipEdit::PutChip { slot, chip })),
            Do::Focus(Key::new(Control::EditLeft, self.filling as i32)),
        ])
    }

    /// A chip of the library put at a slot, in place of the one there, the
    /// slot then marked.
    fn put_at(&mut self, ed: &Editor, row: usize, to: usize) -> Vec<Do> {
        let Some(&(id, code)) = self.entries.get(row) else {
            return vec![];
        };
        let was = std::mem::replace(&mut self.filling, to);
        match self.put(ed, id, code) {
            Ok(mut done) => {
                self.filling = to;
                done.push(Do::Focus(Key::new(Control::EditLeft, to as i32)));
                done
            }
            Err(why_not) => {
                self.filling = was;
                why_not.map(Do::Say).into_iter().collect()
            }
        }
    }

    /// The chip in a slot moved to another, and the focus with it.
    fn move_row(&mut self, model: &SaveModel, from: usize, to: usize) -> Vec<Do> {
        if !holds(model, from) || to >= size(model) {
            return vec![];
        }
        self.moving = None;
        self.filling = to;
        let edit = (from != to).then_some(Do::Edit(Edit::Chips(ChipEdit::MoveChip { from, to })));
        edit.into_iter()
            .chain([Do::Focus(Key::new(Control::EditLeft, to as i32))])
            .collect()
    }

    fn toggle_regular(&self, ed: &Editor, slot: usize) -> Vec<Do> {
        let (lang, model) = (ed.lang, ed.model);
        let Some(view) = model.save.view_chips() else {
            return vec![];
        };
        let folder = view.equipped_folder_index();
        let Some(regular) = view.regular_chip_index(folder) else {
            return vec![Do::Say(t!(lang, "edit-no-regular"))];
        };
        let Some(chip) = view.chip(folder, slot) else {
            return vec![];
        };
        if regular != Some(slot) {
            if self.tags.contains(&slot) {
                return vec![Do::Say(t!(lang, "edit-tag-not-regular"))];
            }
            let mb = model.assets.chip(chip.id).map(|c| c.mb()).unwrap_or(0);
            if let Some(cap) = limits(model).reg_memory.filter(|&cap| mb > cap) {
                let kind = BuildViolationKind::RegularChipExceedsMemory {
                    used: mb as u32,
                    limit: cap as u32,
                };
                return vec![Do::Say(rules::reason(lang, kind))];
            }
        }
        vec![Do::Edit(Edit::Chips(ChipEdit::ToggleRegular { slot }))]
    }

    fn toggle_tag(&mut self, ed: &Editor, slot: usize) -> Vec<Do> {
        let (lang, model) = (ed.lang, ed.model);
        let Some(view) = model.save.view_chips() else {
            return vec![];
        };
        let folder = view.equipped_folder_index();
        if view.tag_chip_indexes(folder).is_none() {
            return vec![Do::Say(t!(lang, "edit-no-tag"))];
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
            return vec![Do::Say(t!(lang, "edit-regular-not-tag"))];
        }
        if self.tags.len() >= 2 {
            return vec![Do::Say(t!(lang, "edit-two-tags"))];
        }
        let mb = |slot: usize| {
            let chip = view.chip(folder, slot)?;
            model.assets.chip(chip.id).map(|c| c.mb() as u32)
        };
        let used = self.tags.iter().map(|&s| mb(s).unwrap_or(0)).sum::<u32>()
            + model.assets.chip(chip.id).map(|c| c.mb() as u32).unwrap_or(0);
        if let Some(limit) = limits(model).tag_memory.filter(|&budget| used > budget) {
            let kind = BuildViolationKind::TagChipsExceedMemory { used, limit };
            return vec![Do::Say(rules::reason(lang, kind))];
        }
        self.tags.push(slot);
        match self.tags[..] {
            [a, b] => vec![Do::Edit(Edit::Chips(ChipEdit::SetTags(Some([a, b]))))],
            _ => vec![],
        }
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

/// The folder's first empty slot, if it has one.
fn first_gap(model: &SaveModel) -> Option<usize> {
    let view = model.save.view_chips()?;
    let folder = view.equipped_folder_index();
    (0..view.folder_size()).find(|&slot| view.chip(folder, slot).is_none())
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

    fn show(&mut self, ed: &Editor, view: &EditView) {
        let (lang, model) = (ed.lang, ed.model);
        self.follow_tags(model);
        view.set_page(EditPage::Lists);
        view.set_drags(true);
        let Some(chips) = model.save.view_chips() else { return };
        let folder = chips.equipped_folder_index();
        let size = chips.folder_size();
        let regular = chips.regular_chip_index(folder).flatten();
        let limits = limits(model);
        let usage = FolderUsage::scan(model.save.as_ref(), model.assets.as_ref(), folder);
        let selections = FolderSelections {
            regular,
            tags: match self.tags[..] {
                [a, b] => Some([a, b]),
                _ => None,
            },
        };
        let filled = (0..size).filter(|&s| chips.chip(folder, s).is_some()).count();
        let rows = (0..size).map(|slot| {
            let chip = chips.chip(folder, slot);
            let line = chip_line(lang, model, chip.as_ref().map(|c| c.id));
            let issues = usage.issues_for_slot(
                model.save.as_ref(),
                model.assets.as_ref(),
                folder,
                slot,
                &limits,
                selections,
            );
            EditRow {
                place: (slot + 1).to_string().into(),
                icon: line.icon,
                name: line.name,
                kind: line.kind,
                regular: regular == Some(slot),
                tag: self.tags.contains(&slot),
                code: chip.map(|c| c.code.to_string()).unwrap_or_default().into(),
                off: line.off,
                bad: !issues.is_empty(),
                picked: self.moving.map_or(self.filling == slot, |moving| moving == slot),
                ..Default::default()
            }
        });
        set_left(view, rows.collect());
        view.set_left_title(t!(lang, "folder-edit-folder").into());
        view.set_left_count(t!(lang, "folder-edit-count", count = filled as i64, limit = size as i64).into());
        view.set_left_short(filled < size);
        let mut counts = vec![];
        let mut count = |text: String, over: bool| {
            counts.push(BuildCount {
                text: text.into(),
                over,
            })
        };
        if let Some(l) = limits.navi_limit {
            count(
                t!(lang, "folder-edit-navi", used = usage.navi as i64, limit = l as i64),
                usage.navi > l,
            );
        }
        if let Some(l) = limits.mega_limit {
            count(
                t!(lang, "folder-edit-mega", used = usage.mega as i64, limit = l as i64),
                usage.mega > l,
            );
        }
        if let Some(l) = limits.giga_limit {
            count(
                t!(lang, "folder-edit-giga", used = usage.giga as i64, limit = l as i64),
                usage.giga > l,
            );
        }
        if let Some(l) = limits.dark_limit {
            count(
                t!(lang, "folder-edit-dark", used = usage.dark as i64, limit = l as i64),
                usage.dark > l,
            );
        }
        if let Some(mb) = limits.reg_memory {
            count(t!(lang, "folder-edit-reg-memory", mb = mb as i64), false);
        }
        if let Some(mb) = limits.tag_memory {
            count(t!(lang, "folder-edit-tag-memory", mb = mb as i64), false);
        }
        view.set_counts(list(counts));

        // The library: one row for each code of each chip the game allows.
        let found = matches(ed.search);
        let mut entries = chip_entries(model, self.sort(ed));
        entries.retain(|(_, name, _)| found(name));
        let adding = Adding::to(model, self.filling);
        let have_mb = model.assets.chips_have_mb();
        let rows: Vec<EditRow> = entries
            .iter()
            .map(|(id, _, code)| {
                let line = chip_line(lang, model, Some(*id));
                let info = model.assets.chip(*id);
                let mut side = vec![];
                if let Some(info) = &info {
                    if info.attack_power() > 0 {
                        side.push(info.attack_power().to_string());
                    }
                    if have_mb {
                        side.push(format!("{}MB", info.mb()));
                    }
                }
                EditRow {
                    icon: line.icon,
                    name: line.name,
                    kind: line.kind,
                    code: code.to_string().into(),
                    side: side.join("  ").into(),
                    off: !adding.as_ref().is_some_and(|adding| adding.takes(model, *id)),
                    ..Default::default()
                }
            })
            .collect();
        self.entries = entries.into_iter().map(|(id, _, code)| (id, code)).collect();
        view.set_right(list(rows));
        view.set_right_title(t!(lang, "edit-library").into());
    }

    /// (The mark follows the cursor.)
    fn focused(&mut self, _ed: &Editor, at: Key) -> bool {
        let moved = at.id == Control::EditLeft && self.filling != at.row();
        if moved {
            self.filling = at.row();
        }
        moved
    }

    fn detail(&self, ed: &Editor, at: Key) -> Option<Detail> {
        let (lang, model) = (ed.lang, ed.model);
        match at.id {
            Control::EditLeft => {
                let view = model.save.view_chips()?;
                let chip = view.chip(view.equipped_folder_index(), at.row())?;
                Some(Detail {
                    wrong: rules::on_slot(lang, model, Tab::Folder, at.row()),
                    ..chip_in_folder(lang, model, chip.id, chip.code)
                })
            }
            Control::EditRight => {
                let &(id, code) = self.entries.get(at.row())?;
                let adding = Adding::to(model, self.filling);
                Some(Detail {
                    wrong: adding
                        .and_then(|adding| adding.breaks(lang, model, id))
                        .into_iter()
                        .collect(),
                    ..chip_in_folder(lang, model, id, code)
                })
            }
            _ => None,
        }
    }

    fn acts(&self, ed: &Editor, at: Key) -> RowActs {
        let none = acts_of(at);
        if at.id != Control::EditLeft || !holds(ed.model, at.row()) {
            return crate::edit::no_acts();
        }
        let Some(chips) = ed.model.save.view_chips() else {
            return crate::edit::no_acts();
        };
        let folder = chips.equipped_folder_index();
        let regular = chips.regular_chip_index(folder);
        RowActs {
            regular: regular.is_some(),
            is_regular: regular.flatten() == Some(at.row()),
            tag: chips.tag_chip_indexes(folder).is_some(),
            is_tag: self.tags.contains(&at.row()),
            remove: true,
            ..none
        }
    }

    fn does(&self, ed: &Editor, at: Key) -> Option<String> {
        let lang = ed.lang;
        Some(match at.id {
            Control::EditLeft if holds(ed.model, at.row()) => t!(lang, "hint-replace"),
            Control::EditLeft => t!(lang, "hint-add"),
            Control::EditRight => t!(lang, "hint-put-in"),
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
        match at.id {
            Control::EditLeft if self.moving.is_some() => {
                self.moving = None;
                vec![]
            }
            // The keys go on to the library, for what to put there. The
            // pointer goes there by itself: the slot clicked is marked.
            Control::EditLeft => {
                self.filling = at.row();
                match ed.keys || ed.phone {
                    true => vec![Do::Focus(Key::new(Control::EditRight, 0))],
                    false => vec![],
                }
            }
            Control::EditRight => {
                let Some(&(id, code)) = self.entries.get(at.row()) else {
                    return vec![];
                };
                self.put(ed, id, code)
                    .unwrap_or_else(|why_not| why_not.map(Do::Say).into_iter().collect())
            }
            // (A phone's, which shows the library: what is chosen there goes
            // in the first empty slot.)
            Control::EditAdd => {
                if let Some(gap) = first_gap(ed.model) {
                    self.filling = gap;
                }
                vec![]
            }
            _ => vec![],
        }
    }

    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        let at = ed.focus.filter(|at| at.id == Control::EditLeft)?.row();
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
            // (Its slot stays where it is, empty, to be filled.)
            EditKey::Remove if holds(ed.model, at) => {
                self.moving = None;
                self.tags.retain(|&t| t != at);
                self.filling = at;
                vec![Do::Edit(Edit::Chips(ChipEdit::PutChip { slot: at, chip: None }))]
            }
            EditKey::Remove => vec![],
            EditKey::Compress | EditKey::Sort => return None,
        })
    }

    /// (A row being moved goes with the focus.)
    fn go(&mut self, ed: &Editor, dir: Direction) -> Option<Vec<Do>> {
        let from = self.moving?;
        let to = match dir {
            Direction::Up => from.checked_sub(1),
            Direction::Down => Some(from + 1).filter(|&to| to < size(ed.model)),
            Direction::Left | Direction::Right => None,
        };
        let Some(to) = to else { return Some(vec![]) };
        let done = self.move_row(ed.model, from, to);
        self.moving = Some(to);
        Some(done)
    }

    fn escape(&mut self, _ed: &Editor) -> Option<Vec<Do>> {
        self.moving.take().map(|_| vec![])
    }

    fn home(&mut self, ed: &Editor) -> Option<Key> {
        let on_left = ed.on(Control::EditLeft);
        (!on_left).then(|| Key::new(Control::EditLeft, self.filling as i32))
    }

    fn drags(&self) -> bool {
        true
    }

    /// (A chip in place of the slot's.)
    fn lands(&self, ed: &Editor, from: Key, onto: usize) -> Option<Landing> {
        let to = onto.min(size(ed.model).checked_sub(1)?);
        Some(match from.id {
            Control::EditRight => Landing::On(to),
            _ => Landing::Between(to),
        })
    }

    fn dropped(&mut self, ed: &Editor, from: Key, to: Landing) -> Vec<Do> {
        let (Landing::On(to) | Landing::Between(to)) = to;
        match from.id {
            Control::EditRight => self.put_at(ed, from.row(), to),
            _ => self.move_row(ed.model, from.row(), to),
        }
    }

    fn clear(&mut self, _ed: &Editor) -> Option<Edit> {
        self.tags.clear();
        self.filling = 0;
        self.moving = None;
        Some(Edit::Chips(ChipEdit::ClearFolder))
    }

    fn leave(&mut self) -> Vec<Edit> {
        self.filling = 0;
        self.moving = None;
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

    fn takes(&self, model: &SaveModel, id: usize) -> bool {
        self.usage
            .chip_issues(model.assets.as_ref(), id, &self.limits, 1)
            .is_empty()
    }

    /// The rule that chip `id` put in would break, if one.
    fn breaks(&self, lang: &LanguageIdentifier, model: &SaveModel, id: usize) -> Option<String> {
        let issues = self.usage.chip_issues(model.assets.as_ref(), id, &self.limits, 1);
        issues.first().map(|issue| rules::reason(lang, *issue))
    }
}

/// Every chip the game allows, once for each of its codes, sorted.
fn chip_entries(model: &SaveModel, sort: Sort) -> Vec<(usize, String, ChipCode)> {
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
            Sort::Id => std::cmp::Ordering::Equal,
            Sort::Name => a.1.cmp(&b.1),
            Sort::Code => a.2.cmp(&b.2),
            Sort::Attack => b.3 .0.cmp(&a.3 .0),
            Sort::Element => a.3 .1.cmp(&b.3 .1),
            Sort::Mb => a.3 .2.cmp(&b.3 .2),
        };
        by.then(a.0.cmp(&b.0)).then(a.2.cmp(&b.2))
    });
    rows.into_iter().map(|(id, name, code, _)| (id, name, code)).collect()
}

/// A chip, with the code it has or would have in the folder, and how many
/// of it the folder has.
fn chip_in_folder(lang: &LanguageIdentifier, model: &SaveModel, id: usize, code: ChipCode) -> Detail {
    let mut detail = chip_detail(lang, model, id);
    detail.code = code.to_string();
    if let Some(chips) = model.save.view_chips() {
        let folder = chips.equipped_folder_index();
        let copies = (0..chips.folder_size()).filter(|&s| chips.chip(folder, s).is_some_and(|c| c.id == id));
        detail.facts.push((t!(lang, "edit-copies"), copies.count().to_string()));
    }
    detail
}
