//! The folder, edited, on the page Tango shares with Nettai
//! (`@tayne-battlenetwork/folder.slint`): a line for each slot with a chip
//! in it, or, grouped, for each chip in each code, however many slots hold
//! it; and a card for each chip the game allows in each of its codes. A
//! card chosen goes in the next slot with nothing in it. A slot stays where
//! it is in the save until the folder is sorted, or a line is moved: a
//! battle's shuffle starts from the slots' order.

use super::cards::ChipCards;
use super::{counts, limits, memories};
use crate::edit::{matches, refresh, Do, EditKey, Editor, Hints, Keys, Landing, Page, RowActs};
use crate::rows::{list, one_line, picture};
use crate::{rules, Choices, EditView, EditorTab, Tab};
use crate::{ChipCell, ChipDetail, FolderCard, FolderCode, FolderDetail, FolderGroup};
use std::cmp::Ordering;
use std::collections::HashMap;
use tango_gamesupport_common_dataview::build::{BuildViolationKind, FolderSelections, FolderUsage};
use tango_gamesupport_common_dataview::model::{ChipEdit, Edit, SaveModel};
use tango_gamesupport_common_dataview::rom::{self, ChipClass};
use tango_gamesupport_common_dataview::save::{Chip, ChipCode, FolderLimits};
use tango_i18n::t;
use tango_ui::{Control, Direction, Key, Part};
use tayne_battlenetwork::folder::{gathered, order, Group, Line, MOST_GROUPS};
use unic_langid::LanguageIdentifier;

/// What the library sorts by, and the folder.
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

impl Sort {
    fn name(self, lang: &LanguageIdentifier) -> String {
        match self {
            Sort::Id => t!(lang, "folder-sort-id"),
            Sort::Name => t!(lang, "folder-sort-name"),
            Sort::Code => t!(lang, "folder-sort-code"),
            Sort::Attack => t!(lang, "folder-sort-attack"),
            Sort::Mb => t!(lang, "folder-sort-mb"),
            Sort::Element => t!(lang, "folder-sort-element"),
        }
    }

    /// Whether it begins sorted down. (The strongest first.)
    fn descends(self) -> bool {
        self == Sort::Attack
    }
}

/// The room over a card gone to for its group's heading; and under that for
/// what is over the card.
const HEADING: f32 = 30.0;

/// The classes there are, in the library's order, and what each is called.
const CLASSES: usize = 5;

fn class(info: &dyn rom::Chip) -> usize {
    match info.class() {
        _ if info.dark() => 4,
        ChipClass::Giga => 3,
        ChipClass::Mega => 2,
        ChipClass::Navi => 1,
        _ => 0,
    }
}

fn class_name(lang: &LanguageIdentifier, class: usize) -> String {
    match class {
        0 => t!(lang, "folder-class-standard"),
        1 => t!(lang, "folder-count-navi"),
        2 => t!(lang, "folder-count-mega"),
        3 => t!(lang, "folder-count-giga"),
        _ => t!(lang, "folder-count-dark"),
    }
}

/// What the strip is about: a line of the folder's, or a card.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Described {
    Line(usize),
    Card(usize),
}

pub struct FolderPage {
    lines: Vec<Line<Chip>>,
    /// The lines are each chip's in each code. Else a slot's.
    grouped: bool,
    /// The line the focus was last on.
    line: usize,
    /// The line is being moved.
    moving: bool,
    /// The slot picked for a Tag chip, waiting for the other.
    tagging: Option<usize>,
    /// Every chip the game allows, once for each of its codes.
    chips: Vec<Sorted>,
    /// The library's cards, as sorted and searched; each group's first; and
    /// the card the focus was last on.
    cards: Vec<Chip>,
    starts: Vec<i32>,
    row: usize,
    /// The classes there are, and the one shown alone, from 1 (0: all).
    classes: Vec<usize>,
    class: usize,
    described: Described,
    /// Why the last thing asked for wasn't done.
    notice: String,
    /// What the page moves by: chips refused, and put in or moved, counted.
    refused: i32,
    landed: i32,
    made: ChipCards,
}

impl FolderPage {
    pub fn new(model: &SaveModel) -> FolderPage {
        let chips = library(model);
        let classes = (0..CLASSES).filter(|class| chips.iter().any(|chip| chip.class == *class));
        FolderPage {
            lines: lines(model, false),
            grouped: false,
            line: 0,
            moving: false,
            tagging: None,
            classes: classes.collect(),
            chips,
            cards: vec![],
            starts: vec![],
            row: 0,
            class: 0,
            described: Described::Line(0),
            notice: String::new(),
            refused: 0,
            landed: 0,
            made: ChipCards::default(),
        }
    }

    /// Why something wasn't done, said with the chip.
    fn say(&mut self, why_not: String) -> Vec<Do> {
        self.notice = why_not;
        vec![]
    }

    /// A chip came to a line, which flashes.
    fn land(&mut self, ed: &Editor, line: usize) {
        self.landed += 1;
        ed.folder.set_landed(line as i32);
        ed.folder.set_landed_seq(self.landed);
    }

    /// How many of a chip in a code the folder holds.
    fn held(&self, chip: &Chip) -> i32 {
        let lines = self.lines.iter().filter(|line| line.chip == *chip);
        lines.map(|line| line.slots.len() as i32).sum()
    }

    /// The library, or where its rows would be.
    fn library(&self) -> Key {
        match self.cards.len() {
            0 => Key::new(Control::LibSearch, 0),
            cards => Key::new(Control::LibRows, self.row.min(cards - 1) as i32),
        }
    }

    /// The line the keys act on: the one the focus is on, or the last that
    /// has the card it is on.
    fn acted_on(&self, at: Key) -> Option<usize> {
        match at.id {
            Control::Slot => Some(at.row()).filter(|&line| line < self.lines.len()),
            Control::LibRows => {
                let card = self.cards.get(at.row())?;
                self.lines.iter().rposition(|line| line.chip == *card)
            }
            _ => None,
        }
    }

    /// Card `row`'s chip put in the folder; or, if it can't be, the card
    /// shaken and why said.
    fn put(&mut self, ed: &Editor, row: usize) -> Vec<Do> {
        let (lang, model) = (ed.lang, ed.model);
        let Some(chip) = self.cards.get(row).cloned() else {
            return vec![];
        };
        self.described = Described::Card(row);
        let empty = next_empty(&slots(model));
        let why_not = match empty {
            _ if adding(model, chip.id).is_some() => adding(model, chip.id).map(|why| rules::reason(lang, why)),
            None => Some(t!(lang, "edit-folder-full")),
            Some(_) => None,
        };
        let (Some(slot), None) = (empty, &why_not) else {
            self.refused += 1;
            ed.folder.set_refused(row as i32);
            ed.folder.set_refused_seq(self.refused);
            return self.say(why_not.unwrap_or_default());
        };
        self.notice.clear();
        // (The line it is on, or will be: they are in the order of their
        // first slots.)
        let line = self.lines.iter().position(|line| self.grouped && line.chip == chip);
        let line = line.unwrap_or_else(|| self.lines.iter().filter(|line| line.slots[0] < slot).count());
        self.land(ed, line);
        let chip = Some(chip);
        vec![Do::Edit(Edit::Chips(ChipEdit::PutChip { slot, chip }))]
    }

    /// The focus kept in the folder where `gone` lines went from: on the line
    /// there now, or, with none left, on what fills the folder.
    fn stay(&mut self, ed: &Editor, gone: usize) -> Option<Do> {
        let left = self.lines.len() - gone;
        self.line = self.line.min(left.saturating_sub(1));
        self.described = Described::Line(self.line);
        ed.on(Control::Slot).then(|| {
            Do::Focus(match left {
                0 if ed.upright => Key::new(Control::FolderAdd, 0),
                0 => self.library(),
                _ => Key::new(Control::Slot, self.line as i32),
            })
        })
    }

    /// One of a line's chips taken out: one with no mark, if it has one.
    fn take_out(&mut self, ed: &Editor, line: usize) -> Vec<Do> {
        let Some(held) = self.lines.get(line) else {
            return vec![];
        };
        let gone = (held.slots.len() == 1) as usize;
        self.moving = false;
        self.notice.clear();
        let marks = Marks::of(ed.model);
        let marked = |slot: usize| marks.on(slot) || self.tagging == Some(slot);
        let unmarked = held.slots.iter().rev().find(|&&slot| !marked(slot));
        let slot = *unmarked.unwrap_or(&held.slots[0]);
        self.tagging = self.tagging.filter(|&first| first != slot);
        let out = Do::Edit(Edit::Chips(ChipEdit::PutChip { slot, chip: None }));
        [out].into_iter().chain(self.stay(ed, gone)).collect()
    }

    /// Line `from` moved to where `to` is, and the focus with it: the
    /// folder's slots are then in the lines' order.
    fn move_line(&mut self, ed: &Editor, from: usize, to: usize) -> Vec<Do> {
        if from.max(to) >= self.lines.len() {
            return vec![];
        }
        self.notice.clear();
        self.line = to;
        self.described = Described::Line(to);
        let mut done = vec![];
        if from != to {
            let mut lines = self.lines.clone();
            let line = lines.remove(from);
            lines.insert(to, line);
            let order = order(&lines, slots(ed.model).len());
            self.tagging = self
                .tagging
                .and_then(|first| order.iter().position(|&slot| slot == first));
            self.land(ed, to);
            done.push(Do::Edit(Edit::Chips(ChipEdit::ReorderFolder { order })));
        }
        done.push(Do::Focus(Key::new(Control::Slot, to as i32)));
        done
    }

    /// One of a line's chips made the Regular chip, or none.
    fn toggle_regular(&mut self, ed: &Editor, line: usize) -> Vec<Do> {
        self.notice.clear();
        let (lang, model) = (ed.lang, ed.model);
        let marks = Marks::of(model);
        if !marks.has_regular {
            return self.say(t!(lang, "edit-no-regular"));
        }
        let Some(line) = self.lines.get(line) else {
            return vec![];
        };
        let now = marks.regular.filter(|slot| line.slots.contains(slot));
        if now.is_none() {
            if self.is_tagged(&marks, line) {
                return self.say(t!(lang, "edit-tag-not-regular"));
            }
            let mb = megabytes(model, &line.chip);
            if let Some(cap) = limits(model).reg_memory.filter(|&cap| mb > cap as u32) {
                let kind = BuildViolationKind::RegularChipExceedsMemory {
                    used: mb,
                    limit: cap as u32,
                };
                return self.say(rules::reason(lang, kind));
            }
        }
        let slot = now.or(line.slots.first().copied());
        slot.map(|slot| Do::Edit(Edit::Chips(ChipEdit::ToggleRegular { slot })))
            .into_iter()
            .collect()
    }

    /// One of a line's chips picked to be a Tag chip: the first of the two,
    /// or, with one picked, the second (of the same line's too, where it has
    /// another). A line that has one is untagged.
    fn toggle_tag(&mut self, ed: &Editor, line: usize) -> Vec<Do> {
        self.notice.clear();
        let (lang, model) = (ed.lang, ed.model);
        let marks = Marks::of(model);
        if !marks.has_tags {
            return self.say(t!(lang, "edit-no-tag"));
        }
        let Some(line) = self.lines.get(line).cloned() else {
            return vec![];
        };
        let limit = limits(model).tag_memory;
        let over = |used: u32| {
            let limit = limit.filter(|&limit| used > limit)?;
            let kind = BuildViolationKind::TagChipsExceedMemory { used, limit };
            Some(rules::reason(lang, kind))
        };
        if !self.is_tagged(&marks, &line) && marks.regular.is_some_and(|slot| line.slots.contains(&slot)) {
            return self.say(t!(lang, "edit-regular-not-tag"));
        }
        let mb = megabytes(model, &line.chip);
        let first = self
            .tagging
            .and_then(|slot| self.lines.iter().find(|line| line.slots.contains(&slot)));
        if let Some((slot, first)) = self.tagging.zip(first) {
            // (The same line again, with no other: it is let go.)
            let Some(second) = line.slots.iter().copied().find(|&second| second != slot) else {
                self.tagging = None;
                return vec![];
            };
            if let Some(why_not) = over(megabytes(model, &first.chip) + mb) {
                return self.say(why_not);
            }
            self.tagging = None;
            return vec![Do::Edit(Edit::Chips(ChipEdit::SetTags(Some([slot, second]))))];
        }
        if self.is_tagged(&marks, &line) {
            return vec![Do::Edit(Edit::Chips(ChipEdit::SetTags(None)))];
        }
        if let Some(why_not) = over(mb) {
            return self.say(why_not);
        }
        self.tagging = line.slots.first().copied();
        vec![]
    }

    /// Whether one of a line's is a Tag chip, or picked to be.
    fn is_tagged(&self, marks: &Marks, line: &Line<Chip>) -> bool {
        let tags = self.tags(marks);
        line.slots.iter().any(|slot| tags.contains(slot))
    }

    /// The slots of the Tag chips picked: the save's, or while another pair
    /// is being picked, its first.
    fn tags(&self, marks: &Marks) -> Vec<usize> {
        match self.tagging {
            Some(first) => vec![first],
            None => marks.tags.into_iter().flatten().collect(),
        }
    }

    /// The folder's lines, and what they hold of its limits.
    fn show_folder(&mut self, ed: &Editor) {
        let (lang, model, view) = (ed.lang, ed.model, &ed.folder);
        // (Grouped, or not, the line is still the same chip's.)
        let slot = self.lines.get(self.line).map(|line| line.slots[0]);
        self.lines = lines(model, ed.grouped);
        if self.grouped != ed.grouped {
            self.grouped = ed.grouped;
            self.moving = false;
            let line = self
                .lines
                .iter()
                .position(|line| slot.is_some_and(|slot| line.slots.contains(&slot)));
            self.line = line.unwrap_or(0);
            self.described = Described::Line(self.line);
        }
        self.line = self.line.min(self.lines.len().saturating_sub(1));
        let slots = slots(model);
        self.tagging = self
            .tagging
            .filter(|&first| slots.get(first).is_some_and(Option::is_some));
        let Some(chips) = model.save.view_chips() else { return };
        let folder = chips.equipped_folder_index();
        let marks = Marks::of(model);
        let tags = self.tags(&marks);
        let limits = limits(model);
        let usage = FolderUsage::scan(model.save.as_ref(), model.assets.as_ref(), folder);
        let selections = FolderSelections {
            regular: marks.regular,
            tags: marks.tags,
        };
        let broken = |&slot: &usize| {
            let (save, assets) = (model.save.as_ref(), model.assets.as_ref());
            !usage
                .issues_for_slot(save, assets, folder, slot, &limits, selections)
                .is_empty()
        };
        let mut entries = vec![];
        for line in &self.lines {
            let tagged = [0, 1].map(|at| tags.get(at).is_some_and(|slot| line.slots.contains(slot)));
            entries.push(FolderCard {
                code: line.chip.code.to_string().into(),
                held: if self.grouped { line.slots.len() as i32 } else { 0 },
                place: if self.grouped {
                    String::new()
                } else {
                    format!("{:02}", line.slots[0] + 1)
                }
                .into(),
                regular: marks.regular.is_some_and(|slot| line.slots.contains(&slot)),
                tag: match tagged {
                    [true, true] => "TAG1+2",
                    [true, false] => "TAG1",
                    [false, true] => "TAG2",
                    [false, false] => "",
                }
                .into(),
                flagged: line.slots.iter().any(broken),
                ..self.made.card(lang, model, line.chip.id)
            });
        }
        if let Some(entries) = refresh(view.get_entries(), entries) {
            view.set_entries(entries);
        }
        view.set_entry(self.line as i32);
        view.set_has_regular(marks.has_regular);
        view.set_has_tags(marks.has_tags);
        view.set_group_nav(Control::FolderGroup);
        view.set_grouping(t!(lang, "folder-group-short").into());
        view.set_grouped(self.grouped);
        view.set_chips(slots.iter().flatten().count() as i32);
        view.set_size(slots.len() as i32);
        let memories = memories(model, marks.regular, &tags);
        view.set_counts(list([counts(model), memories].concat()));
    }

    /// The library: a card for each code of each chip the game allows, in
    /// groups by what it is sorted by.
    fn show_library(&mut self, ed: &Editor) {
        let (lang, model, view) = (ed.lang, ed.model, &ed.folder);
        let sort = SORTS.get(ed.sort).copied().unwrap_or(Sort::Id);
        let found = matches(ed.search);
        let class = self.class.checked_sub(1).and_then(|at| self.classes.get(at)).copied();
        let shown = |chip: &&Sorted| class.is_none_or(|class| chip.class == class) && found(&chip.name);
        let mut chips: Vec<&Sorted> = self.chips.iter().filter(shown).collect();
        chips.sort_by(|a, b| a.cmp(b, sort, ed.descending));

        let adding = Adding::to(model);
        let mut refused = HashMap::new();
        let mut groups: Vec<(i32, FolderGroup)> = vec![];
        let (mut starts, mut cards) = (vec![], vec![]);
        for (at, chip) in chips.iter().enumerate() {
            let (key, group) = chip.group(lang, model, sort);
            if groups.last().is_none_or(|(last, _)| *last != key) {
                groups.push((key, group));
                starts.push(at as i32);
            }
            if let Some((_, group)) = groups.last_mut() {
                group.count += 1;
            }
            let of = chip.chip();
            let breaks = || {
                adding
                    .as_ref()
                    .is_some_and(|adding| adding.breaks(model, chip.id).is_some())
            };
            let mut card = self.made.card(lang, model, chip.id);
            if sort == Sort::Mb && model.assets.chips_have_mb() {
                card.fact = format!("{} MB", chip.mb).into();
            }
            cards.push(FolderCard {
                code: of.code.to_string().into(),
                held: self.held(&of),
                refused: *refused.entry(chip.id).or_insert_with(breaks),
                ..card
            });
        }
        self.cards = chips.iter().map(|chip| chip.chip()).collect();
        self.row = self.row.min(self.cards.len().saturating_sub(1));
        let headed = groups.len() <= MOST_GROUPS && !cards.is_empty();
        if !headed {
            (groups, starts) = (vec![(0, FolderGroup::default())], vec![0]);
        }
        if starts != self.starts {
            view.set_starts(list(starts.clone()));
            self.starts = starts;
        }
        view.set_headed(headed);
        view.set_jumps(headed && groups.len() > 2 && sort != Sort::Id);
        view.set_groups(list(groups.into_iter().map(|(_, group)| group).collect()));
        if let Some(cards) = refresh(view.get_cards(), cards) {
            view.set_cards(cards);
        }
        // (With one class there is nothing to choose among.)
        let classes = match self.classes.len() {
            0 | 1 => vec![],
            _ => {
                let names = self.classes.iter().map(|class| class_name(lang, *class).into());
                std::iter::once(Default::default()).chain(names).collect()
            }
        };
        view.set_classes(list(classes));
        view.set_class(self.class as i32);
        view.set_search(ed.search.into());
        view.set_sort(ed.sort as i32);
        view.set_descending(ed.descending);
    }
}

/// What the save marks in its folder.
struct Marks {
    has_regular: bool,
    has_tags: bool,
    regular: Option<usize>,
    tags: Option<[usize; 2]>,
}

impl Marks {
    fn of(model: &SaveModel) -> Marks {
        let view = model.save.view_chips();
        let folder = view.as_ref().map_or(0, |view| view.equipped_folder_index());
        let regular = view.as_ref().and_then(|view| view.regular_chip_index(folder));
        let tags = view.as_ref().and_then(|view| view.tag_chip_indexes(folder));
        Marks {
            has_regular: regular.is_some(),
            has_tags: tags.is_some(),
            regular: regular.flatten(),
            tags: tags.flatten(),
        }
    }

    fn tagged(&self, slot: usize) -> bool {
        self.tags.is_some_and(|tags| tags.contains(&slot))
    }

    fn on(&self, slot: usize) -> bool {
        self.regular == Some(slot) || self.tagged(slot)
    }
}

/// What each slot of the folder holds.
fn slots(model: &SaveModel) -> Vec<Option<Chip>> {
    let Some(view) = model.save.view_chips() else {
        return vec![];
    };
    let folder = view.equipped_folder_index();
    (0..view.folder_size()).map(|slot| view.chip(folder, slot)).collect()
}

/// The folder's lines: a chip's in a code, or each slot's that has one.
fn lines(model: &SaveModel, grouped: bool) -> Vec<Line<Chip>> {
    let slots = slots(model);
    if grouped {
        return gathered(slots);
    }
    let lines = slots.into_iter().enumerate();
    lines
        .filter_map(|(slot, chip)| {
            Some(Line {
                chip: chip?,
                slots: vec![slot],
            })
        })
        .collect()
}

/// The slot the next chip goes in: after the others, or, with a chip in the
/// last, the first with nothing in it.
fn next_empty<T>(slots: &[Option<T>]) -> Option<usize> {
    let after = slots.iter().rposition(Option::is_some).map_or(0, |last| last + 1);
    let last = Some(after).filter(|&slot| slot < slots.len());
    last.or_else(|| slots.iter().position(Option::is_none))
}

fn megabytes(model: &SaveModel, chip: &Chip) -> u32 {
    model.assets.chip(chip.id).map_or(0, |info| info.mb() as u32)
}

/// The rule that chip `id` put in the folder would break, if one.
fn adding(model: &SaveModel, id: usize) -> Option<BuildViolationKind> {
    Adding::to(model)?.breaks(model, id)
}

/// Chip `id` as the strip over a page says it, `cell` being how it is shown.
pub fn describe(lang: &LanguageIdentifier, model: &SaveModel, id: usize, cell: ChipCell) -> ChipDetail {
    let info = model.assets.chip(id);
    let description = info.as_ref().and_then(|i| i.description()).map(|d| one_line(&d));
    ChipDetail {
        there: true,
        art: info.map(|i| picture(&i.image())).unwrap_or_default(),
        name: cell.name,
        kind: cell.kind,
        code: cell.code,
        element: cell.element,
        description: description.unwrap_or_default().into(),
        facts: list(facts(lang, model, id).into_iter().map(Into::into).collect()),
        ..Default::default()
    }
}

/// Chip `id`'s MB and attack, said.
pub fn facts(lang: &LanguageIdentifier, model: &SaveModel, id: usize) -> Vec<String> {
    let mut facts = vec![];
    if let Some(info) = model.assets.chip(id) {
        if model.assets.chips_have_mb() {
            facts.push(format!("{} MB", info.mb()));
        }
        if info.attack_power() > 0 {
            facts.push(format!("{} {}", t!(lang, "folder-sort-attack"), info.attack_power()));
        }
    }
    facts
}

/// How many of each chip the folder has.
pub fn copies(model: &SaveModel) -> HashMap<usize, usize> {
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
        SORTS.into_iter().map(|sort| sort.name(lang)).collect()
    }

    fn descends(&self, sort: usize) -> bool {
        SORTS.get(sort).is_some_and(|sort| sort.descends())
    }

    fn main(&self, _upright: bool) -> Control {
        Control::Slot
    }

    fn show(&mut self, ed: &Editor, view: &EditView) {
        view.set_page(EditorTab::Folder);
        ed.folder.set_names(Default::default());
        self.show_folder(ed);
        self.show_library(ed);
        self.made.connect(&ed.folder);
    }

    /// (Why something wasn't done is said until the focus moves.)
    fn focused(&mut self, ed: &Editor, at: Key) -> bool {
        ed.folder.set_in_library(at.id.part() == Some(Part::Library));
        match at.id {
            Control::Slot => {
                self.line = at.row();
                self.described = Described::Line(self.line);
            }
            Control::LibRows => {
                self.row = at.row();
                self.described = Described::Card(self.row);
            }
            _ => {}
        }
        ed.folder.set_entry(self.line as i32);
        !std::mem::take(&mut self.notice).is_empty()
    }

    fn aside(&self, ed: &Editor, shown: Option<Key>) {
        let (lang, model) = (ed.lang, ed.model);
        let on = match shown {
            Some(at) if at.id == Control::Slot => Described::Line(at.row()),
            Some(at) if at.id == Control::LibRows => Described::Card(at.row()),
            _ => self.described,
        };
        let (chip, fault) = match on {
            Described::Card(row) => {
                let chip = self.cards.get(row);
                let why = chip.and_then(|chip| adding(model, chip.id));
                (chip, why.map(|why| rules::reason(lang, why)).unwrap_or_default())
            }
            Described::Line(line) => {
                let line = self.lines.get(line);
                let slots = line.map_or(&[][..], |line| &line.slots);
                let mut faults: Vec<String> = vec![];
                for fault in slots
                    .iter()
                    .flat_map(|&slot| rules::on_slot(lang, model, Tab::Folder, slot))
                {
                    if !faults.contains(&fault) {
                        faults.push(fault);
                    }
                }
                (line.map(|line| &line.chip), faults.join(" · "))
            }
        };
        let problem = match self.notice.is_empty() || on != self.described {
            true => fault,
            false => self.notice.clone(),
        };
        let mut detail = FolderDetail {
            problem: problem.into(),
            ..Default::default()
        };
        if let Some((chip, info)) = chip.and_then(|chip| Some((chip, model.assets.chip(chip.id)?))) {
            let codes = info.codes().into_iter().filter_map(ChipCode::from_char).map(|code| {
                let of = Chip { id: chip.id, code };
                FolderCode {
                    held: self.held(&of),
                    card: self
                        .cards
                        .iter()
                        .position(|card| *card == of)
                        .map_or(-1, |at| at as i32),
                    code: of.code.to_string().into(),
                }
            });
            detail = FolderDetail {
                there: true,
                card: FolderCard {
                    code: chip.code.to_string().into(),
                    ..self.made.made(chip.id)
                },
                description: info.description().map(|d| one_line(&d)).unwrap_or_default().into(),
                megabytes: match model.assets.chips_have_mb() {
                    true => info.mb().to_string().into(),
                    false => Default::default(),
                },
                class: class_name(lang, class(info.as_ref())).into(),
                codes: list(codes.collect()),
                ..detail
            };
        }
        ed.folder.set_detail(detail);
    }

    fn acts(&self, ed: &Editor, at: Key) -> RowActs {
        let Some(line) = self.acted_on(at).and_then(|line| self.lines.get(line)) else {
            return RowActs::default();
        };
        // (One a line has keeps it from the other.)
        let marks = Marks::of(ed.model);
        let tagged = self.is_tagged(&marks, line);
        let regular = marks.regular.is_some_and(|slot| line.slots.contains(&slot));
        RowActs {
            regular: marks.has_regular && (regular || !tagged),
            tag: marks.has_tags && (tagged || !regular),
            remove: true,
            ..Default::default()
        }
    }

    fn does(&self, ed: &Editor, at: Key) -> Option<String> {
        let lang = ed.lang;
        Some(match at.id {
            Control::Slot => t!(lang, "hint-choose"),
            Control::LibRows => t!(lang, "hint-put-in"),
            _ => return None,
        })
    }

    fn hints(&self, ed: &Editor) -> Hints {
        match self.moving {
            true => moving_hints(ed.lang),
            false => Hints::Row(crate::edit::row_hints(self, ed)),
        }
    }

    fn reorders(&self) -> bool {
        true
    }

    fn activate(&mut self, ed: &Editor, at: Key) -> Vec<Do> {
        match at.id {
            Control::Slot if self.moving => {
                self.moving = false;
                vec![]
            }
            // The keys go on to its card. A click marks it, by itself.
            Control::Slot => {
                self.line = at.row();
                self.described = Described::Line(self.line);
                if !ed.keys || ed.upright {
                    return vec![];
                }
                let chip = self.lines.get(self.line).map(|line| &line.chip);
                if let Some(row) = self.cards.iter().position(|card| Some(card) == chip) {
                    self.row = row;
                }
                vec![Do::Focus(self.library())]
            }
            Control::FolderAdd => vec![Do::Library(Some(self.library()))],
            Control::LibRows => self.put(ed, at.row()),
            Control::LibClass => {
                self.class = at.row();
                self.row = 0;
                vec![Do::LibraryTop]
            }
            // (What the keys do on a line, for one with no keys.)
            Control::LibRegular => self.toggle_regular(ed, self.line),
            Control::LibTag => self.toggle_tag(ed, self.line),
            Control::LibRemove => self.take_out(ed, self.line),
            Control::FolderGroup => vec![Do::Group],
            // (Put in order once, not kept so.)
            Control::FolderSort => {
                self.moving = false;
                self.tagging = None;
                self.notice.clear();
                vec![Do::Pick(sorted_folders(ed.model, ed.lang))]
            }
            Control::Clear => {
                let clear = self.clear(ed).map(Do::Edit);
                let to = match ed.upright {
                    true => Key::new(Control::FolderAdd, 0),
                    false => self.library(),
                };
                clear.into_iter().chain([Do::Focus(to)]).collect()
            }
            _ => vec![],
        }
    }

    /// The rail's group gone to, its heading at the top; or one of the codes
    /// the strip has, to its card.
    fn chose(&mut self, _ed: &Editor, id: Control, row: usize, what: i32) -> Vec<Do> {
        if id != Control::LibJump {
            return vec![];
        }
        let (card, room) = match what {
            0 => (self.starts.get(row).map_or(0, |&card| card as usize), HEADING),
            _ => (row, 2.0 * HEADING),
        };
        self.row = card;
        vec![Do::FocusAtTop(Key::new(Control::LibRows, card as i32), room)]
    }

    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        let at = ed.focus?;
        let line = self.acted_on(at)?;
        Some(match key {
            EditKey::Regular => self.toggle_regular(ed, line),
            EditKey::Tag => self.toggle_tag(ed, line),
            EditKey::Move if at.id == Control::Slot => {
                self.moving = !self.moving;
                vec![]
            }
            EditKey::Remove => self.take_out(ed, line),
            EditKey::Move | EditKey::Compress | EditKey::Sort => return None,
        })
    }

    /// (A line being moved goes with the focus.)
    fn go(&mut self, ed: &Editor, dir: Direction) -> Option<Vec<Do>> {
        if !self.moving {
            return None;
        }
        let to = match dir {
            Direction::Up => self.line.checked_sub(1),
            Direction::Down => Some(self.line + 1),
            Direction::Left | Direction::Right => None,
        };
        Some(to.map(|to| self.move_line(ed, self.line, to)).unwrap_or_default())
    }

    fn escape(&mut self, _ed: &Editor) -> Option<Vec<Do>> {
        std::mem::take(&mut self.moving).then(Vec::new)
    }

    fn home(&mut self, ed: &Editor) -> Option<Key> {
        let there = !self.lines.is_empty() && !ed.on(Control::Slot);
        there.then(|| Key::new(Control::Slot, self.line as i32))
    }

    /// (A card goes in wherever on the folder it is let go.)
    fn takes(&self, ed: &Editor, from: Key) -> Option<Landing> {
        let chip = self.cards.get(from.row()).filter(|_| from.id == Control::LibRows)?;
        ed.folder.set_ghost(FolderCard {
            code: chip.code.to_string().into(),
            ..self.made.made(chip.id)
        });
        Some(Landing::On(0))
    }

    fn lands(&self, _ed: &Editor, from: Key, onto: usize) -> Option<Landing> {
        let last = self.lines.len().checked_sub(1)?;
        (from.id == Control::Slot).then(|| Landing::Between(onto.min(last)))
    }

    fn dropped(&mut self, ed: &Editor, from: Key, to: Landing) -> Vec<Do> {
        match to {
            Landing::Between(to) => self.move_line(ed, from.row(), to),
            Landing::On(_) => self.put(ed, from.row()),
        }
    }

    /// (All of the line's chips.)
    fn dragged_out(&mut self, ed: &Editor, from: Key) -> Option<Vec<Do>> {
        let line = self.lines.get(from.row()).filter(|_| from.id == Control::Slot)?;
        let empty = |&slot: &usize| Do::Edit(Edit::Chips(ChipEdit::PutChip { slot, chip: None }));
        let out: Vec<Do> = line.slots.iter().map(empty).collect();
        self.tagging = self.tagging.filter(|first| !line.slots.contains(first));
        self.moving = false;
        self.notice.clear();
        Some(out.into_iter().chain(self.stay(ed, 1)).collect())
    }

    fn clear(&mut self, _ed: &Editor) -> Option<Edit> {
        self.tagging = None;
        self.line = 0;
        self.moving = false;
        self.notice.clear();
        Some(Edit::Chips(ChipEdit::ClearFolder))
    }

    fn leave(&mut self) -> Vec<Edit> {
        self.line = 0;
        self.row = 0;
        self.class = 0;
        self.tagging = None;
        self.moving = false;
        self.described = Described::Line(0);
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

/// The folder, as a chip put in it from the library finds it.
struct Adding {
    usage: FolderUsage,
    limits: FolderLimits,
}

impl Adding {
    fn to(model: &SaveModel) -> Option<Adding> {
        let folder = model.save.view_chips()?.equipped_folder_index();
        Some(Adding {
            usage: FolderUsage::scan(model.save.as_ref(), model.assets.as_ref(), folder),
            limits: limits(model),
        })
    }

    /// The rule that chip `id` put in would break, if one.
    fn breaks(&self, model: &SaveModel, id: usize) -> Option<BuildViolationKind> {
        let issues = self.usage.chip_issues(model.assets.as_ref(), id, &self.limits, 1);
        issues.first().copied()
    }
}

/// A chip in one of its codes, by what it is sorted by.
struct Sorted {
    id: usize,
    name: String,
    code: ChipCode,
    attack: u32,
    element: usize,
    mb: u8,
    class: usize,
}

impl Sorted {
    fn of(id: usize, code: ChipCode, info: &dyn rom::Chip) -> Sorted {
        Sorted {
            id,
            name: info.name().unwrap_or_default(),
            code,
            attack: info.attack_power(),
            element: info.element(),
            mb: info.mb(),
            class: class(info),
        }
    }

    fn chip(&self) -> Chip {
        Chip {
            id: self.id,
            code: self.code.clone(),
        }
    }

    /// (By its class and its number, and then its code, where `sort` has two
    /// the same.)
    fn cmp(&self, other: &Sorted, sort: Sort, descending: bool) -> Ordering {
        let number = |chip: &Sorted| (chip.class, chip.id);
        let by = match sort {
            Sort::Id => number(self).cmp(&number(other)),
            Sort::Name => self.name.cmp(&other.name),
            Sort::Code => self.code.cmp(&other.code),
            Sort::Attack => self.attack.cmp(&other.attack),
            Sort::Element => self.element.cmp(&other.element),
            Sort::Mb => self.mb.cmp(&other.mb),
        };
        let by = if descending { by.reverse() } else { by };
        by.then(number(self).cmp(&number(other)))
            .then(self.code.cmp(&other.code))
    }

    /// The library's group it is in, sorted by `sort`: what tells it from
    /// the next, and its heading.
    fn group(&self, lang: &LanguageIdentifier, model: &SaveModel, sort: Sort) -> (i32, FolderGroup) {
        let titled = |title: String| FolderGroup {
            title: title.into(),
            ..Default::default()
        };
        let group = match sort {
            Sort::Id => return (self.class as i32, titled(class_name(lang, self.class))),
            Sort::Element => {
                let icon = model.assets.element_icon(self.element).map(|icon| picture(&icon));
                let group = match icon {
                    Some(icon) => FolderGroup {
                        icon,
                        ..Default::default()
                    },
                    None => titled("–".to_string()),
                };
                return (self.element as i32, group);
            }
            Sort::Name => Group::of_name(&self.name),
            Sort::Code => Group::of_letter(self.code.to_string().chars().next().unwrap_or('*')),
            Sort::Attack => Group::of_damage(self.attack as i32),
            Sort::Mb => Group::of_megabytes(self.mb as i32),
        };
        let shown = FolderGroup {
            title: group.title.into(),
            short: group.short.into(),
            ..Default::default()
        };
        (group.key, shown)
    }
}

/// Every chip the game allows, once for each of its codes.
fn library(model: &SaveModel) -> Vec<Sorted> {
    let assets = model.assets.as_ref();
    let mut chips = vec![];
    for id in (0..assets.num_chips()).filter(|&id| model.chip_is_legal(id)) {
        let Some(info) = assets.chip(id).filter(|info| info.name().is_some()) else {
            continue;
        };
        let codes = info.codes().into_iter().filter_map(ChipCode::from_char);
        chips.extend(codes.map(|code| Sorted::of(id, code, info.as_ref())));
    }
    chips
}

/// The folder put in order by each of the sorts, to pick one.
fn sorted_folders(model: &SaveModel, lang: &LanguageIdentifier) -> Choices {
    let sorted = |chip: Chip| Some(Sorted::of(chip.id, chip.code, model.assets.chip(chip.id)?.as_ref()));
    let slots: Vec<Option<Sorted>> = slots(model).into_iter().map(|chip| chip.and_then(sorted)).collect();
    Choices::new(SORTS.into_iter().map(|sort| {
        let order = folder_order(&slots, sort);
        (sort.name(lang), false, Edit::Chips(ChipEdit::ReorderFolder { order }))
    }))
}

/// The slots in order by `sort`, the empty ones last. (The same chip twice
/// stays in the order it was in.)
fn folder_order(slots: &[Option<Sorted>], sort: Sort) -> Vec<usize> {
    let mut order: Vec<usize> = (0..slots.len()).collect();
    order.sort_by(|&a, &b| match (&slots[a], &slots[b]) {
        (Some(a), Some(b)) => a.cmp(b, sort, sort.descends()),
        (a, b) => a.is_none().cmp(&b.is_none()),
    });
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chip(id: usize, name: &str, code: char, attack: u32) -> Option<Sorted> {
        Some(Sorted {
            id,
            name: name.to_string(),
            code: ChipCode::from_char(code).unwrap(),
            attack,
            element: 0,
            mb: 0,
            class: 0,
        })
    }

    #[test]
    fn a_folder_is_sorted_with_its_empty_slots_last() {
        let slots = [
            chip(3, "Sword", 'L', 80),
            None,
            chip(1, "Cannon", 'B', 40),
            chip(1, "Cannon", 'A', 40),
            chip(2, "AirShot", 'A', 20),
        ];
        assert_eq!(folder_order(&slots, Sort::Id), [3, 2, 4, 0, 1]);
        assert_eq!(folder_order(&slots, Sort::Name), [4, 3, 2, 0, 1]);
        assert_eq!(folder_order(&slots, Sort::Attack), [0, 3, 2, 4, 1]);
    }

    #[test]
    fn the_same_chips_stay_in_their_order() {
        let slots = [
            chip(2, "AirShot", 'A', 20),
            chip(1, "Cannon", 'A', 40),
            chip(1, "Cannon", 'A', 40),
        ];
        assert_eq!(folder_order(&slots, Sort::Id), [1, 2, 0]);
    }

    #[test]
    fn a_chip_goes_in_after_the_others_and_then_where_there_is_room() {
        assert_eq!(next_empty::<u8>(&[None, None]), Some(0));
        assert_eq!(next_empty(&[Some(1), None, Some(1), None]), Some(3));
        assert_eq!(next_empty(&[Some(1), None, Some(1)]), Some(1));
        assert_eq!(next_empty(&[Some(1)]), None);
    }
}
