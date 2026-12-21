//! Editing a save: its folder, its NaviCust, its patch cards, its navi; and
//! what a game has of its own (auto battle data, BN4's mod cards, Battle
//! Chip Challenge's program deck, BN5 DS's party).
//!
//! The edits are the shared model's (`model::apply_edit`), made to the save
//! chosen as it is held in memory; Save writes it, Cancel reads it again.

use super::{App, Ask, Over, Pick};
use crate::build_view::{self, list};
use crate::library::STORAGE;
use crate::nav::{Direction, Key};
use crate::{navicust, t};
use slint::{ComponentHandle, Image};
use tango_gamesupport_common_dataview::build::{self, BuildViolationKind, FolderSelections, FolderUsage};
use tango_gamesupport_common_dataview::model::{
    self, ChipEdit, Edit, NaviEdit, NavicustEdit, PatchCard56Edit, SaveModel,
};
use tango_gamesupport_common_dataview::rom::ChipClass;
use tango_gamesupport_common_dataview::save::{ChipCode, NavicustPart};
use tango_library::storage::Storage as _;
use tango_ui::{BuildCount, EditPage, EditRow, EditView, Fact, GhostCell, PickRow, Screen, Shell};
use unic_langid::LanguageIdentifier;

pub use crate::input::EditKey;

mod abd;
mod cards4;
mod deck;
mod party;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Folder,
    Navicust,
    Cards,
    /// BN4's mod cards: one in each of six slots.
    Cards4,
    AutoBattleData,
    /// Battle Chip Challenge's program deck, in the folder's place.
    Deck,
    /// BN5 DS's party: the navis brought along, and their programs.
    Party,
}

/// A row of the right-hand list.
#[derive(Clone)]
enum Entry {
    Chip(usize, ChipCode),
    Part(usize),
    Card(usize),
    Card4(usize),
    /// A chip whose uses the auto battle data counts.
    Counted(usize),
    /// A program for the deck, or a navi for its navi slot.
    Program(usize),
    /// A party program.
    PartyProgram(usize),
}

/// A row of the left-hand list, where its rows aren't simply slots.
#[derive(Clone)]
enum Left {
    /// A heading, or an empty place.
    Nothing,
    Chip(usize),
    /// A party slot's navi.
    Member(usize),
    /// A party slot's program, by where it is in the slot's list.
    PartyProgram {
        slot: usize,
        at: usize,
        program: usize,
    },
    /// Under a party slot's programs: where another goes.
    PartyEnd(usize),
}

/// A choice from one of the editor's own lists.
#[derive(Clone)]
pub(super) enum EditPick {
    /// BN5 DS: the cross the file brings.
    Cross(Vec<tango_gamesupport_bn5ds_dataview::save::Cross>),
    /// BN5 DS: the cartridge's file played.
    File(Vec<u8>),
    /// BN5 DS: who a party slot fields.
    Member(usize, Vec<Option<usize>>),
}

/// A part held over the NaviCust, by the square its middle is over; and,
/// if it was taken from the NaviCust, where it was. The mouse holds it
/// `grab` from its middle, by the square it was picked up at.
#[derive(Clone)]
struct Held {
    id: usize,
    rot: u8,
    compressed: bool,
    column: isize,
    row: isize,
    from: Option<NavicustPart>,
    grab: (isize, isize),
}

/// How far the wheel goes for a quarter turn of the part held.
const NOTCH: i32 = 40;

pub(super) struct Editing {
    pages: Vec<Page>,
    page: usize,
    sort: usize,
    search: String,
    entries: Vec<Entry>,
    /// The folder slot the library's next chip replaces.
    replacing: Option<usize>,
    /// The row being moved.
    moving: Option<usize>,
    /// The Tag chips picked: a pair is set once there are two.
    tags: Vec<usize>,
    held: Option<Held>,
    /// The wheel's way since its last quarter turn of the part held.
    wheel: i32,
    /// The left list's rows, where they aren't slots.
    lefts: Vec<Left>,
    /// The row the pointer is on: it shows beside the lists in place of
    /// the one the focus is on.
    hovered: Option<Key>,
    /// The party slot the list of programs adds to.
    party_slot: usize,
    /// The chip whose uses are being counted, and its row in the list.
    counting: Option<(usize, usize)>,
    message: String,
    changed: bool,
}

/// What the library sorts by, per page.
const CHIP_SORTS: [Sort; 6] = [Sort::Id, Sort::Name, Sort::Code, Sort::Attack, Sort::Mb, Sort::Element];
const PART_SORTS: [Sort; 3] = [Sort::Id, Sort::Name, Sort::Color];
const CARD_SORTS: [Sort; 3] = [Sort::Id, Sort::Name, Sort::Mb];
const CARD4_SORTS: [Sort; 2] = [Sort::Id, Sort::Name];
const COUNTED_SORTS: [Sort; 3] = [Sort::Id, Sort::Name, Sort::Used];
const DECK_SORTS: [Sort; 6] = [Sort::Id, Sort::Name, Sort::Attack, Sort::Hp, Sort::Speed, Sort::Mb];
const PARTY_SORTS: [Sort; 2] = [Sort::Id, Sort::Name];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Id,
    Name,
    Code,
    Attack,
    Mb,
    Element,
    /// How often it was used.
    Used,
    /// A navicust part's color.
    Color,
    /// BCC's chips: their HP, and their speed.
    Hp,
    Speed,
}

impl Editing {
    fn page(&self) -> Page {
        self.pages.get(self.page).copied().unwrap_or(Page::Folder)
    }

    fn sorts(&self) -> &'static [Sort] {
        match self.page() {
            Page::Folder => &CHIP_SORTS,
            Page::Navicust => &PART_SORTS,
            Page::Cards => &CARD_SORTS,
            Page::Cards4 => &CARD4_SORTS,
            Page::AutoBattleData => &COUNTED_SORTS,
            Page::Deck => &DECK_SORTS,
            Page::Party => &PARTY_SORTS,
        }
    }

    fn sort(&self) -> Sort {
        self.sorts().get(self.sort).copied().unwrap_or(Sort::Id)
    }
}

/// The pages a save can be edited on.
fn pages(model: &mut SaveModel) -> Vec<Page> {
    if build_view::bcc_of(model).is_some() {
        return vec![Page::Deck];
    }
    let can = model::probe_editability(model.save.as_mut());
    let mut pages = vec![];
    if can.navicust {
        pages.push(Page::Navicust);
    }
    if can.folder {
        pages.push(Page::Folder);
    }
    if build_view::bn4_of(model).is_some() {
        // (BN4's are its own: every save has the six slots.)
        pages.push(Page::Cards4);
    } else if can.patch_cards {
        pages.push(Page::Cards);
    }
    if party::file(model).is_some() {
        pages.push(Page::Party);
    }
    if can.auto_battle_data {
        pages.push(Page::AutoBattleData);
    }
    pages
}

impl App {
    /// Whether the save chosen can be edited at all.
    pub(super) fn can_edit(&self) -> bool {
        let Some(model) = &self.library.model else { return false };
        let game_own =
            build_view::bn4_of(model).is_some() || build_view::bcc_of(model).is_some() || party::file(model).is_some();
        (model.editability.any() || game_own) && self.playing.is_none()
    }

    /// Edit the save chosen: on its folder, if it has one.
    pub(super) fn edit_save(&mut self) {
        if !self.can_edit() || self.fight.state.handoff_pending() {
            return;
        }
        let Some(model) = &mut self.library.model else { return };
        let pages = pages(model);
        let page = pages.iter().position(|p| *p == Page::Folder).unwrap_or(0);
        let tags = model
            .save
            .view_chips()
            .and_then(|v| v.tag_chip_indexes(v.equipped_folder_index()).flatten())
            .map(Vec::from)
            .unwrap_or_default();
        self.editing = Some(Editing {
            pages,
            page,
            sort: 0,
            search: String::new(),
            entries: vec![],
            replacing: None,
            moving: None,
            tags,
            held: None,
            wheel: 0,
            lefts: vec![],
            hovered: None,
            party_slot: 0,
            counting: None,
            message: String::new(),
            changed: false,
        });
        self.close();
        self.screen = Screen::Edit;
        self.ui.global::<Shell>().set_screen(Screen::Edit);
        self.nav.enter("edit", "edit.left");
        self.show_edit();
        self.show_hints();
    }

    /// The editor, shown as the save now is.
    pub(super) fn show_edit(&mut self) {
        let lang = self.config.language.clone();
        let Some(editing) = &mut self.editing else { return };
        let Some(model) = &mut self.library.model else { return };
        // (A navi changed may have taken a page away, or brought one.)
        let now = pages(model);
        if now != editing.pages {
            let page = editing.page();
            editing.page = now.iter().position(|p| *p == page).unwrap_or(0);
            editing.pages = now;
        }
        let model = &*model;
        let view = self.ui.global::<EditView>();
        view.set_title(crate::library::save_name(&self.config, &model.save_path).into());
        view.set_face(fonts_of(model).into());
        let titles = editing.pages.iter().map(|p| page_name(&lang, *p).into()).collect();
        view.set_tabs(list(titles));
        view.set_tab(editing.page as i32);
        if let Some(file) = party::file(model) {
            // (BN5 DS: what the save brings is its cross, and which of the
            // cartridge's files is played can change.)
            view.set_can_navi(true);
            view.set_navi(party::cross_name(model, file).into());
            view.set_can_file(file.slots().len() > 1);
            view.set_file(t!(&lang, "save-file", num = file.slot() as usize + 1).into());
        } else {
            let navi = model.save.view_navi().map(|n| n.navi());
            view.set_can_navi(model.editability.navi && !model.assets.navi_order().is_empty());
            view.set_navi(navi.map(|id| navi_name(model, id)).unwrap_or_default().into());
            view.set_can_file(false);
        }
        view.set_changed(editing.changed);
        view.set_message(editing.message.as_str().into());
        let broken = !build_view::broken(model).is_empty();
        view.set_state(
            if broken {
                t!(&lang, "edit-not-legal")
            } else {
                String::new()
            }
            .into(),
        );
        view.set_state_bad(broken);
        let sort = editing.sort();
        view.set_sort(sort_name(&lang, editing.page(), sort).into());
        view.set_search(editing.search.as_str().into());
        view.set_holding(editing.held.is_some());
        match editing.page() {
            Page::Folder => {
                view.set_page(EditPage::Folder);
                show_folder(&lang, &view, model, editing);
            }
            Page::Navicust => {
                view.set_page(EditPage::Navicust);
                show_navicust(&lang, &view, model, editing);
            }
            Page::Cards => {
                view.set_page(EditPage::Cards);
                show_cards(&lang, &view, model, editing);
            }
            Page::Cards4 => {
                view.set_page(EditPage::Cards);
                cards4::show(&lang, &view, model, editing);
            }
            Page::AutoBattleData => {
                view.set_page(EditPage::Counts);
                abd::show(&lang, &view, model, editing);
            }
            Page::Deck => {
                view.set_page(EditPage::Deck);
                deck::show(&lang, &view, model, editing);
            }
            Page::Party => {
                view.set_page(EditPage::Folder);
                party::show(&lang, &view, model, editing);
            }
        }
        self.show_detail();
    }

    /// The focus moved: the chip whose uses are counted, and the party
    /// slot programs go to, follow it.
    pub(super) fn edit_focus_moved(&mut self) {
        let Some(key) = self.nav.focused().cloned() else { return };
        let Some(editing) = &mut self.editing else { return };
        let at = key.index.max(0) as usize;
        match (editing.page(), key.id.as_str()) {
            (Page::AutoBattleData, "edit.right") => {
                if let Some(Entry::Counted(id)) = editing.entries.get(at) {
                    editing.counting = Some((*id, at));
                }
            }
            (Page::Party, "edit.left") => {
                let slot = match editing.lefts.get(at) {
                    Some(Left::Member(s) | Left::PartyEnd(s) | Left::PartyProgram { slot: s, .. }) => *s,
                    _ => return,
                };
                if slot != editing.party_slot {
                    editing.party_slot = slot;
                    self.show_edit();
                }
            }
            _ => {}
        }
    }

    /// The keys move the focus, and what is shown beside the lists follows
    /// it again.
    pub(super) fn edit_keys_used(&mut self) {
        if let Some(editing) = &mut self.editing {
            editing.hovered = None;
        }
    }

    /// The pointer came onto row `index` of list `id` (`on`), or left it.
    pub(super) fn edit_hovered(&mut self, id: &str, index: i32, on: bool) {
        let Some(editing) = &mut self.editing else { return };
        let key = Key::new(id, index);
        if on {
            editing.hovered = Some(key);
        } else if editing.hovered.as_ref() == Some(&key) {
            editing.hovered = None;
        } else {
            return;
        }
        self.show_detail();
    }

    /// What the row the focus is on (or the pointer) is, beside the lists.
    pub(super) fn show_detail(&self) {
        let (Some(editing), Some(model)) = (&self.editing, &self.library.model) else {
            return;
        };
        let lang = &self.config.language;
        let view = self.ui.global::<EditView>();
        // (Only a party member has a gauge.)
        view.set_detail_gauge(list(vec![]));
        let focus = self.nav.focused();
        let at = focus.map(|k| k.index.max(0) as usize).unwrap_or(0);
        let page = editing.page();
        if page == Page::AutoBattleData {
            let id = match focus.map(|k| k.id.as_str()) {
                Some("edit.right") => match editing.entries.get(at) {
                    Some(Entry::Counted(id)) => Some(*id),
                    _ => None,
                },
                Some("edit.used" | "edit.second") => editing.counting.map(|(id, _)| id),
                Some("edit.left") => match editing.lefts.get(at) {
                    Some(Left::Chip(id)) => Some(*id),
                    _ => None,
                },
                _ => None,
            };
            abd::show_counts(&view, model, id);
        }
        // (The row the pointer is on, unless a count is being typed.)
        let focus = match (&editing.hovered, focus.map(|k| k.id.as_str())) {
            (_, Some("edit.used" | "edit.second")) => focus,
            (Some(hovered), _) => Some(hovered),
            _ => focus,
        };
        let at = focus.map(|k| k.index.max(0) as usize).unwrap_or(at);
        let chip = match (page, focus.map(|k| k.id.as_str())) {
            (Page::AutoBattleData, Some("edit.used" | "edit.second")) => editing.counting.map(|(id, _)| (id, None)),
            (Page::Cards4, Some("edit.left")) => {
                cards4::slot_detail(lang, &view, model, at);
                return;
            }
            (Page::Party, Some("edit.left")) => {
                party::left_detail(lang, &view, model, editing.lefts.get(at));
                return;
            }
            (Page::AutoBattleData | Page::Deck, Some("edit.left")) => match editing.lefts.get(at) {
                Some(Left::Chip(id)) => Some((*id, None)),
                _ => None,
            },
            (Page::Folder, Some("edit.left")) => model.save.view_chips().and_then(|v| {
                let chip = v.chip(v.equipped_folder_index(), at)?;
                Some((chip.id, Some(chip.code)))
            }),
            (_, Some("edit.right")) => match editing.entries.get(at) {
                Some(Entry::Chip(id, code)) => Some((*id, Some(*code))),
                Some(Entry::Card(id)) => {
                    show_card_detail(lang, &view, model, *id);
                    return;
                }
                Some(Entry::Part(id)) => {
                    show_part_detail(&view, model, *id);
                    return;
                }
                Some(Entry::Card4(id)) => {
                    cards4::detail(lang, &view, model, *id);
                    return;
                }
                Some(Entry::PartyProgram(id)) => {
                    party::program_detail(lang, &view, model, *id);
                    return;
                }
                Some(Entry::Counted(id) | Entry::Program(id)) => Some((*id, None)),
                None => None,
            },
            (Page::Cards, Some("edit.left")) => {
                let card = model.save.view_patch_card56s().and_then(|v| v.patch_card(at));
                if let Some(card) = card {
                    show_card_detail(lang, &view, model, card.id);
                    return;
                }
                None
            }
            _ => None,
        };
        let Some((id, code)) = chip else {
            view.set_detail_name("".into());
            view.set_detail_code("".into());
            view.set_detail_text("".into());
            view.set_detail_image(Image::default());
            view.set_detail_facts(list(vec![]));
            return;
        };
        let info = model.assets.chip(id);
        view.set_detail_name(build_view::chip_name(lang, model, id).into());
        view.set_detail_code(code.map(|c| c.to_string()).unwrap_or_default().into());
        view.set_detail_text(
            info.as_ref()
                .and_then(|i| i.description())
                .map(|d| build_view::one_line(&d))
                .unwrap_or_default()
                .into(),
        );
        view.set_detail_image(
            info.as_ref()
                .map(|i| build_view::picture(&i.image()))
                .unwrap_or_default(),
        );
        let mut facts = vec![];
        if let Some(info) = &info {
            if info.attack_power() > 0 {
                facts.push(fact(t!(lang, "folder-sort-attack"), info.attack_power().to_string()));
            }
            if model.assets.chips_have_mb() {
                facts.push(fact(t!(lang, "folder-sort-mb"), format!("{} MB", info.mb())));
            }
        }
        let copies = (page == Page::Folder)
            .then(|| model.save.view_chips())
            .flatten()
            .map(|v| {
                let folder = v.equipped_folder_index();
                (0..v.folder_size())
                    .filter(|&s| v.chip(folder, s).is_some_and(|c| c.id == id))
                    .count()
            });
        if let Some(copies) = copies {
            facts.push(fact(t!(lang, "edit-copies"), copies.to_string()));
        }
        view.set_detail_facts(list(facts));
    }

    /// A control of the editor's.
    pub(super) fn activate_edit(&mut self, id: &str, at: usize) {
        match id {
            "edit.save" => self.save_edit(),
            "edit.cancel" => self.cancel_edit(),
            "edit.tab" => self.edit_page(at),
            "edit.navi" => self.pick_navi(),
            "edit.file" => self.pick_file(),
            "edit.sort" => self.edit_key(EditKey::Sort),
            "edit.clear" => {
                let edit = match self.editing.as_ref().map(|e| (e.page(), e.party_slot)) {
                    Some((Page::Folder | Page::Deck, _)) => Edit::Chips(ChipEdit::ClearFolder),
                    Some((Page::Navicust, _)) => Edit::Navicust(NavicustEdit::ClearAll),
                    Some((Page::Cards, _)) => Edit::PatchCard56s(PatchCard56Edit::ClearAll),
                    Some((Page::Cards4, _)) => cards4::clear(),
                    Some((Page::AutoBattleData, _)) => abd::clear(),
                    Some((Page::Party, slot)) => party::clear(slot),
                    None => return,
                };
                if let Some(editing) = &mut self.editing {
                    editing.tags.clear();
                    editing.replacing = None;
                    editing.moving = None;
                }
                self.apply(edit);
            }
            "edit.left" => self.left_chosen(at),
            "edit.installed" => self.pick_up(at),
            "edit.right" => self.right_chosen(at),
            "edit.grid" => self.place_held(),
            _ => {}
        }
        self.show_edit();
    }

    fn edit_page(&mut self, at: usize) {
        let Some(editing) = &mut self.editing else { return };
        if at >= editing.pages.len() || at == editing.page {
            return;
        }
        self.drop_held();
        let Some(editing) = &mut self.editing else { return };
        editing.page = at;
        editing.sort = 0;
        editing.search.clear();
        editing.replacing = None;
        editing.moving = None;
        editing.message.clear();
        let main = match editing.page() {
            Page::Navicust => "edit.right",
            _ => "edit.left",
        };
        self.nav.focus(main, 0);
    }

    /// Q or W: the editor's page before or after.
    pub(super) fn step_edit_page(&mut self, by: i32) {
        let Some(editing) = &self.editing else { return };
        let count = editing.pages.len() as i32;
        if count > 1 {
            let at = (editing.page as i32 + by).rem_euclid(count) as usize;
            if let Some(editing) = &mut self.editing {
                editing.hovered = None;
            }
            self.edit_page(at);
            self.show_edit();
        }
    }

    fn apply(&mut self, edit: Edit) {
        let Some(model) = &mut self.library.model else { return };
        // (The NaviCust is drawn from the save each time it is shown.)
        let _ = model::apply_edit(model, edit);
        if let Some(editing) = &mut self.editing {
            editing.changed = true;
        }
    }

    fn say(&mut self, message: String) {
        if let Some(editing) = &mut self.editing {
            editing.message = message;
        }
    }

    // ---- The folder ----

    /// Enter on a row of the left list: a folder slot to replace, a card
    /// to move.
    fn left_chosen(&mut self, slot: usize) {
        let Some(editing) = &mut self.editing else { return };
        editing.message.clear();
        if editing.moving.is_some() {
            editing.moving = None;
            return;
        }
        match editing.page() {
            Page::Folder => {
                editing.replacing = Some(slot);
                self.nav.focus("edit.right", 0);
            }
            Page::Deck => {
                // (The navi's card comes before the slots'.)
                editing.replacing = deck::slot_at(slot);
                self.nav.focus("edit.right", 0);
            }
            Page::Cards4 => {
                // (To the cards that go in this slot.)
                let first = editing
                    .entries
                    .iter()
                    .position(|e| matches!(e, Entry::Card4(id) if cards4::slot_of(self.library.model.as_ref(), *id) == Some(slot)));
                self.nav.focus("edit.right", first.unwrap_or(0) as i32);
            }
            Page::AutoBattleData => {
                if let Some(Left::Chip(id)) = editing.lefts.get(slot) {
                    let row = editing
                        .entries
                        .iter()
                        .position(|e| matches!(e, Entry::Counted(c) if c == id));
                    if let Some(row) = row {
                        self.nav.focus("edit.right", row as i32);
                    }
                }
            }
            Page::Party => match editing.lefts.get(slot).cloned() {
                Some(Left::Member(member)) => self.pick_member(member),
                Some(Left::PartyProgram { slot, .. } | Left::PartyEnd(slot)) => {
                    editing.party_slot = slot;
                    self.nav.focus("edit.right", 0);
                }
                _ => {}
            },
            Page::Navicust | Page::Cards => {}
        }
    }

    /// Enter on a row of the library: it goes into the folder (in the slot
    /// being replaced, if one is), the parts' is held, the cards' added.
    fn right_chosen(&mut self, at: usize) {
        let Some(editing) = &self.editing else { return };
        let Some(entry) = editing.entries.get(at).cloned() else {
            return;
        };
        match entry {
            Entry::Chip(id, code) => self.put_chip(id, code),
            Entry::Part(id) => self.hold(id),
            Entry::Card(id) => {
                self.apply(Edit::PatchCard56s(PatchCard56Edit::AddCard { id }));
            }
            Entry::Card4(id) => self.apply(cards4::add(id)),
            Entry::Counted(id) => {
                if let Some(editing) = &mut self.editing {
                    editing.counting = Some((id, at));
                }
                self.nav.focus("edit.used", 0);
            }
            Entry::Program(id) => self.put_program(id),
            Entry::PartyProgram(program) => {
                let slot = self.editing.as_ref().map_or(0, |e| e.party_slot);
                self.apply(party::add(slot, program));
            }
        }
    }

    fn put_chip(&mut self, id: usize, code: ChipCode) {
        let lang = self.config.language.clone();
        let (Some(editing), Some(model)) = (&mut self.editing, &self.library.model) else {
            return;
        };
        let Some(view) = model.save.view_chips() else { return };
        let folder = view.equipped_folder_index();
        let size = view.folder_size();
        let filled = (0..size).filter(|&s| view.chip(folder, s).is_some()).count();
        let replacing = editing.replacing.filter(|&s| view.chip(folder, s).is_some());
        drop(view);
        if replacing.is_none() && filled >= size {
            editing.message = t!(&lang, "edit-folder-full");
            return;
        }
        let limits = model
            .save
            .view_navi()
            .map(|n| n.folder_limits(&*model.assets))
            .unwrap_or_default();
        let mut usage = FolderUsage::scan(model.save.as_ref(), model.assets.as_ref(), folder);
        if let Some(slot) = replacing {
            // (The chip replaced doesn't count against the one put in.)
            let gone = model.save.view_chips().and_then(|v| v.chip(folder, slot));
            if let Some(gone) = gone {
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
        }
        let issues = usage.chip_issues(model.assets.as_ref(), id, &limits, 1);
        if let Some(issue) = issues.first() {
            editing.message = reason(&lang, *issue);
            return;
        }
        editing.message.clear();
        editing.replacing = None;
        let chip = tango_gamesupport_common_dataview::save::Chip { id, code };
        match replacing {
            Some(slot) => {
                // (Out; in, at the top, where a chip added goes; and moved
                // to where the one out was.)
                self.apply(Edit::Chips(ChipEdit::RemoveChip { slot }));
                self.apply(Edit::Chips(ChipEdit::AddChip {
                    chip_id: chip.id,
                    code: chip.code,
                }));
                self.apply(Edit::Chips(ChipEdit::MoveChip { from: 0, to: slot }));
                self.nav.focus("edit.left", slot as i32);
            }
            None => self.apply(Edit::Chips(ChipEdit::AddChip {
                chip_id: chip.id,
                code: chip.code,
            })),
        }
        self.follow_tags();
    }

    /// The Tag chips picked, as the save now has them.
    fn follow_tags(&mut self) {
        let (Some(editing), Some(model)) = (&mut self.editing, &self.library.model) else {
            return;
        };
        if let Some(pair) = model
            .save
            .view_chips()
            .and_then(|v| v.tag_chip_indexes(v.equipped_folder_index()).flatten())
        {
            editing.tags = pair.to_vec();
        } else if editing.tags.len() > 1 {
            editing.tags.clear();
        }
    }

    /// One of the editor's keys.
    pub(super) fn edit_key(&mut self, key: EditKey) {
        let Some(editing) = &self.editing else { return };
        let page = editing.page();
        let focus = self.nav.focused().cloned();
        let on = |id: &str| focus.as_ref().is_some_and(|k| k.id == id);
        let at = focus.as_ref().map(|k| k.index.max(0) as usize).unwrap_or(0);
        match (key, page) {
            (EditKey::Sort, _) => {
                let Some(editing) = &mut self.editing else { return };
                editing.sort = (editing.sort + 1) % editing.sorts().len();
            }
            (EditKey::Regular, Page::Navicust) | (EditKey::Compress, Page::Navicust) => {
                self.turn_held(key == EditKey::Compress);
            }
            (EditKey::Regular, Page::Folder) if on("edit.left") => self.toggle_regular(at),
            (EditKey::Tag, Page::Folder) if on("edit.left") => self.toggle_tag(at),
            (EditKey::Move, Page::Folder | Page::Cards) if on("edit.left") => {
                let filled = self.left_filled();
                let Some(editing) = &mut self.editing else { return };
                editing.moving = match editing.moving {
                    Some(_) => None,
                    None if at < filled => Some(at),
                    None => None,
                };
            }
            (EditKey::Remove, Page::Folder) if on("edit.left") => {
                if self.left_filled() > at {
                    self.apply(Edit::Chips(ChipEdit::RemoveChip { slot: at }));
                    self.follow_tags();
                }
            }
            (EditKey::Remove, Page::Cards) if on("edit.left") => {
                if self.left_filled() > at {
                    self.apply(Edit::PatchCard56s(PatchCard56Edit::RemoveCard { slot: at }));
                }
            }
            (EditKey::Regular, Page::Cards4) if on("edit.left") => self.apply(cards4::toggle(at)),
            (EditKey::Remove, Page::Cards4) if on("edit.left") => self.apply(cards4::remove(at)),
            (EditKey::Remove, Page::Deck) if on("edit.left") => {
                if let Some(slot) = deck::slot_at(at) {
                    self.apply(Edit::Chips(ChipEdit::SetChip { slot, chip: None }));
                }
            }
            (EditKey::Remove, Page::Party) if on("edit.left") => {
                let left = self.editing.as_ref().and_then(|e| e.lefts.get(at).cloned());
                match left {
                    Some(Left::PartyProgram { slot, at, .. }) => self.apply(party::remove(slot, at)),
                    Some(Left::Member(slot)) => self.apply(party::clear(slot)),
                    _ => {}
                }
            }
            (EditKey::Remove, Page::AutoBattleData) if on("edit.right") || on("edit.used") || on("edit.second") => {
                let id = match self.editing.as_ref().and_then(|e| e.entries.get(at)) {
                    Some(Entry::Counted(id)) if on("edit.right") => Some(*id),
                    _ => self.editing.as_ref().and_then(|e| e.counting).map(|(id, _)| id),
                };
                if let Some(id) = id {
                    self.apply(abd::set_used(id, 0));
                    self.apply(abd::set_second(id, 0));
                }
            }
            (EditKey::Remove, Page::Navicust) if on("edit.installed") => {
                let slot = self.installed_slots().get(at).copied();
                if let Some(slot) = slot {
                    self.apply(Edit::Navicust(NavicustEdit::RemovePart { slot }));
                }
            }
            _ => return,
        }
        self.show_edit();
    }

    /// How many rows of the left list hold something.
    fn left_filled(&self) -> usize {
        let (Some(editing), Some(model)) = (&self.editing, &self.library.model) else {
            return 0;
        };
        match editing.page() {
            Page::Folder => model
                .save
                .view_chips()
                .map(|v| {
                    let folder = v.equipped_folder_index();
                    (0..v.folder_size()).filter(|&s| v.chip(folder, s).is_some()).count()
                })
                .unwrap_or(0),
            Page::Cards => model.save.view_patch_card56s().map(|v| v.count()).unwrap_or(0),
            Page::Navicust => self.installed_slots().len(),
            // (Their rows don't move.)
            Page::Cards4 | Page::AutoBattleData | Page::Deck | Page::Party => 0,
        }
    }

    fn toggle_regular(&mut self, slot: usize) {
        let lang = self.config.language.clone();
        let (Some(editing), Some(model)) = (&mut self.editing, &self.library.model) else {
            return;
        };
        let Some(view) = model.save.view_chips() else { return };
        let folder = view.equipped_folder_index();
        let Some(regular) = view.regular_chip_index(folder) else {
            editing.message = t!(&lang, "edit-no-regular");
            return;
        };
        let Some(chip) = view.chip(folder, slot) else { return };
        drop(view);
        if regular != Some(slot) {
            if editing.tags.contains(&slot) {
                editing.message = t!(&lang, "edit-tag-not-regular");
                return;
            }
            let limits = model
                .save
                .view_navi()
                .map(|n| n.folder_limits(&*model.assets))
                .unwrap_or_default();
            let mb = model.assets.chip(chip.id).map(|c| c.mb()).unwrap_or(0);
            if let Some(cap) = limits.reg_memory.filter(|&cap| mb > cap) {
                editing.message = reason(
                    &lang,
                    BuildViolationKind::RegularChipExceedsMemory {
                        used: mb as u32,
                        limit: cap as u32,
                    },
                );
                return;
            }
        }
        editing.message.clear();
        self.apply(Edit::Chips(ChipEdit::ToggleRegular { slot }));
    }

    fn toggle_tag(&mut self, slot: usize) {
        let lang = self.config.language.clone();
        let (Some(editing), Some(model)) = (&mut self.editing, &self.library.model) else {
            return;
        };
        let Some(view) = model.save.view_chips() else { return };
        let folder = view.equipped_folder_index();
        if view.tag_chip_indexes(folder).is_none() {
            editing.message = t!(&lang, "edit-no-tag");
            return;
        }
        let regular = view.regular_chip_index(folder).flatten();
        let Some(chip) = view.chip(folder, slot) else { return };
        drop(view);
        editing.message.clear();
        if let Some(at) = editing.tags.iter().position(|&t| t == slot) {
            editing.tags.remove(at);
            self.apply(Edit::Chips(ChipEdit::SetTags(None)));
            return;
        }
        if regular == Some(slot) {
            editing.message = t!(&lang, "edit-regular-not-tag");
            return;
        }
        if editing.tags.len() >= 2 {
            editing.message = t!(&lang, "edit-two-tags");
            return;
        }
        let limits = model
            .save
            .view_navi()
            .map(|n| n.folder_limits(&*model.assets))
            .unwrap_or_default();
        let mb = |slot: usize| {
            let view = model.save.view_chips()?;
            let chip = view.chip(view.equipped_folder_index(), slot)?;
            model.assets.chip(chip.id).map(|c| c.mb() as u32)
        };
        let used = editing.tags.iter().map(|&s| mb(s).unwrap_or(0)).sum::<u32>()
            + model.assets.chip(chip.id).map(|c| c.mb() as u32).unwrap_or(0);
        if let Some(limit) = limits.tag_memory.filter(|&budget| used > budget) {
            editing.message = reason(&lang, BuildViolationKind::TagChipsExceedMemory { used, limit });
            return;
        }
        editing.tags.push(slot);
        if let [a, b] = editing.tags[..] {
            self.apply(Edit::Chips(ChipEdit::SetTags(Some([a, b]))));
        }
    }

    /// Up or down while a row is being moved: it goes with the focus.
    /// Left or right while a part is held: it goes too. Whether the
    /// direction was the editor's.
    pub(super) fn edit_go(&mut self, dir: Direction) -> bool {
        let Some(editing) = &self.editing else { return false };
        if editing.held.is_some() && self.nav.focused().is_some_and(|k| k.id == "edit.grid") {
            let (dc, dr) = match dir {
                Direction::Up => (0, -1),
                Direction::Down => (0, 1),
                Direction::Left => (-1, 0),
                Direction::Right => (1, 0),
            };
            let (columns, rows) = navicust::Grid::of(self.library.model.as_ref().unwrap())
                .map(|g| (g.columns as isize, g.rows as isize))
                .unwrap_or((7, 7));
            let Some(editing) = &mut self.editing else { return false };
            if let Some(held) = &mut editing.held {
                held.column = (held.column + dc).clamp(0, columns - 1);
                held.row = (held.row + dr).clamp(0, rows - 1);
            }
            self.show_edit();
            return true;
        }
        if editing.page() == Page::AutoBattleData && matches!(dir, Direction::Left | Direction::Right) {
            let by = if dir == Direction::Left { -1 } else { 1 };
            if self.step_count(by) {
                return true;
            }
        }
        let Some(editing) = &self.editing else { return false };
        let Some(from) = editing.moving else { return false };
        let by = match dir {
            Direction::Up => -1,
            Direction::Down => 1,
            _ => return true,
        };
        let to = from as i32 + by;
        if to < 0 || to as usize >= self.left_filled() {
            return true;
        }
        let to = to as usize;
        let edit = match editing.page() {
            Page::Folder => Edit::Chips(ChipEdit::MoveChip { from, to }),
            Page::Cards => Edit::PatchCard56s(PatchCard56Edit::MoveCard { from, to }),
            Page::Navicust | Page::Cards4 | Page::AutoBattleData | Page::Deck | Page::Party => return false,
        };
        self.apply(edit);
        self.follow_tags();
        if let Some(editing) = &mut self.editing {
            editing.moving = Some(to);
        }
        self.nav.focus("edit.left", to as i32);
        self.show_edit();
        true
    }

    /// Esc in the editor: what is held put down, the library left; or, on
    /// the left list, the editing left. Whether it was the editor's.
    pub(super) fn edit_back(&mut self) -> bool {
        let Some(editing) = &mut self.editing else { return false };
        if editing.moving.take().is_some() {
            self.show_edit();
            return true;
        }
        if editing.held.is_some() {
            self.drop_held();
            self.nav.focus("edit.right", 0);
            self.show_edit();
            return true;
        }
        if self
            .nav
            .focused()
            .is_some_and(|k| k.id == "edit.used" || k.id == "edit.second")
        {
            let row = editing.counting.map_or(0, |(_, row)| row);
            self.nav.focus("edit.right", row as i32);
            self.show_edit();
            return true;
        }
        let on_left = self
            .nav
            .focused()
            .is_some_and(|k| k.id == "edit.left" || k.id == "edit.installed");
        if !on_left && editing.page() != Page::Navicust {
            let back = editing.replacing.take();
            let row = match editing.page() {
                Page::Deck => back.map(deck::row_of),
                _ => back,
            };
            self.nav.focus("edit.left", row.unwrap_or(0) as i32);
            self.show_edit();
            return true;
        }
        self.cancel_edit();
        true
    }

    // ---- The program deck ----

    /// A program (or a navi) put in the deck's slot chosen, or its first
    /// empty one.
    fn put_program(&mut self, id: usize) {
        let lang = self.config.language.clone();
        let (Some(editing), Some(model)) = (&mut self.editing, &self.library.model) else {
            return;
        };
        let Some(slot) = editing.replacing.or_else(|| deck::first_empty(model)) else {
            editing.message = t!(&lang, "edit-folder-full");
            return;
        };
        if let Some(why) = deck::why_not(&lang, model, slot, id) {
            editing.message = why;
            return;
        }
        editing.replacing = None;
        self.apply(deck::put(slot, id));
        self.nav.focus("edit.left", deck::row_of(slot) as i32);
    }

    // ---- The auto battle data ----

    /// Left or right on a chip's uses: one fewer or one more. Whether the
    /// focus was on one.
    fn step_count(&mut self, by: i64) -> bool {
        let Some(key) = self.nav.focused().cloned() else {
            return false;
        };
        let (Some(editing), Some(model)) = (&mut self.editing, &self.library.model) else {
            return false;
        };
        let (id, second) = match key.id.as_str() {
            "edit.right" => match editing.entries.get(key.index.max(0) as usize) {
                Some(Entry::Counted(id)) => (*id, false),
                _ => return false,
            },
            "edit.used" => match editing.counting {
                Some((id, _)) => (id, false),
                None => return false,
            },
            "edit.second" => match editing.counting {
                Some((id, _)) => (id, true),
                None => return false,
            },
            _ => return false,
        };
        let (used, secondary) = abd::counts(model, id);
        let edit = match second {
            false => abd::set_used(id, abd::stepped(used, by)),
            true => match secondary {
                Some(n) => abd::set_second(id, abd::stepped(n, by)),
                None => return true,
            },
        };
        self.apply(edit);
        self.show_edit();
        true
    }

    /// A chip's uses, typed.
    pub(super) fn typed_count(&mut self, field: &str, text: &str) {
        let Some((id, _)) = self.editing.as_ref().and_then(|e| e.counting) else {
            return;
        };
        let count = abd::parse_count(text);
        let edit = match field {
            "edit.used" => abd::set_used(id, count),
            _ => abd::set_second(id, count),
        };
        self.apply(edit);
        self.show_edit();
    }

    // ---- The NaviCust ----

    /// The save's slots with a part in them, in order.
    fn installed_slots(&self) -> Vec<usize> {
        let Some(model) = &self.library.model else {
            return vec![];
        };
        let Some(view) = model.save.view_navicust() else {
            return vec![];
        };
        (0..view.count()).filter(|&i| view.navicust_part(i).is_some()).collect()
    }

    /// A part taken from the list, to be put on the NaviCust.
    fn hold(&mut self, id: usize) {
        let Some(model) = &self.library.model else { return };
        let Some(grid) = navicust::Grid::of(model) else { return };
        let Some(editing) = &mut self.editing else { return };
        if model
            .save
            .view_navicust()
            .is_some_and(|v| (0..v.count()).all(|i| v.navicust_part(i).is_some()))
        {
            editing.message = t!(&self.config.language, "edit-navicust-full");
            return;
        }
        editing.message.clear();
        // (One held already is put away for it, or, taken again, just put
        // away.)
        if editing.held.take().is_some_and(|held| held.id == id) {
            self.nav.focus("edit.right", self.nav.focused().map_or(0, |k| k.index));
            return;
        }
        editing.held = Some(Held {
            id,
            rot: 0,
            compressed: false,
            column: grid.columns as isize / 2,
            row: grid.rows as isize / 2,
            from: None,
            grab: (0, 0),
        });
        self.nav.focus("edit.grid", 0);
    }

    /// A part installed, taken off to be put elsewhere.
    fn pick_up(&mut self, at: usize) {
        let Some(slot) = self.installed_slots().get(at).copied() else {
            return;
        };
        self.pick_up_slot(slot, None);
    }

    /// The part in a slot taken off to be put elsewhere: held by its
    /// middle, or by the square the mouse took it at.
    fn pick_up_slot(&mut self, slot: usize, at: Option<(isize, isize)>) {
        let Some(model) = &self.library.model else { return };
        let Some(part) = model.save.view_navicust().and_then(|v| v.navicust_part(slot)) else {
            return;
        };
        self.drop_held();
        self.apply(Edit::Navicust(NavicustEdit::RemovePart { slot }));
        let Some(editing) = &mut self.editing else { return };
        let (column, row) = (part.col as isize, part.row as isize);
        editing.held = Some(Held {
            id: part.id,
            rot: part.rot,
            compressed: part.compressed,
            column,
            row,
            from: Some(part),
            grab: at.map_or((0, 0), |(c, r)| (column - c, row - r)),
        });
        self.nav.focus("edit.grid", 0);
    }

    /// The mouse over the NaviCust (`what`: 0 moved, 1 the left button
    /// down, 2 the right), at a square that may be off the board: the part
    /// held follows it, and a click puts it down; with none held, a click
    /// picks up the part under it; a right click puts the part held away,
    /// or takes off the part under it.
    pub(super) fn grid_pointer(&mut self, what: i32, column: i32, row: i32) {
        let Some(editing) = &self.editing else { return };
        if editing.page() != Page::Navicust {
            return;
        }
        let holding = editing.held.is_some();
        let (column, row) = (column as isize, row as isize);
        let slot = || {
            let model = self.library.model.as_ref()?;
            navicust::Grid::of(model)?.slot(column, row)
        };
        match (what, holding) {
            (0, true) => {
                if !self.carry(column, row) {
                    return;
                }
            }
            (1, true) => {
                self.carry(column, row);
                self.place_held();
            }
            (1, false) => {
                let Some(slot) = slot() else { return };
                self.pick_up_slot(slot, Some((column, row)));
            }
            (2, true) => self.put_away(),
            (2, false) => {
                let Some(slot) = slot() else { return };
                self.apply(Edit::Navicust(NavicustEdit::RemovePart { slot }));
            }
            _ => return,
        }
        self.show_edit();
    }

    /// The part held brought under the mouse, at a square: whether it
    /// moved.
    fn carry(&mut self, column: isize, row: isize) -> bool {
        let Some(model) = &self.library.model else { return false };
        let Some(grid) = navicust::Grid::of(model) else {
            return false;
        };
        let Some(editing) = &mut self.editing else { return false };
        let Some(held) = &mut editing.held else { return false };
        let to = (
            (column + held.grab.0).clamp(0, grid.columns as isize - 1),
            (row + held.grab.1).clamp(0, grid.rows as isize - 1),
        );
        if self.nav.focused().is_none_or(|k| k.id != "edit.grid") {
            self.nav.focus("edit.grid", 0);
        }
        if (held.column, held.row) == to {
            return false;
        }
        (held.column, held.row) = to;
        true
    }

    /// The wheel over the NaviCust: the part held turned a quarter at
    /// each notch.
    pub(super) fn grid_wheel(&mut self, by: i32) {
        let Some(editing) = &mut self.editing else { return };
        let Some(held) = &mut editing.held else { return };
        editing.wheel += by;
        let mut turned = false;
        while editing.wheel.abs() >= NOTCH {
            let back = editing.wheel > 0;
            editing.wheel -= NOTCH * editing.wheel.signum();
            held.rot = (held.rot + if back { 3 } else { 1 }) % 4;
            turned = true;
        }
        if turned {
            self.show_edit();
        }
    }

    /// A click off the NaviCust while a part is held: the left button puts
    /// it back where it was, the right puts it away.
    pub(super) fn off_press(&mut self, button: i32) {
        match button {
            2 => self.put_away(),
            _ => self.drop_held(),
        }
        self.nav.focus("edit.right", 0);
        self.show_edit();
    }

    /// The part held put away: taken from the NaviCust, it stays off it.
    fn put_away(&mut self) {
        if let Some(editing) = &mut self.editing {
            editing.held = None;
        }
    }

    /// The part held let go of: back where it was, if it was installed.
    fn drop_held(&mut self) {
        let Some(editing) = &mut self.editing else { return };
        let Some(held) = editing.held.take() else { return };
        if let Some(part) = held.from {
            self.apply(Edit::Navicust(NavicustEdit::AddPart(part)));
        }
    }

    fn turn_held(&mut self, compress: bool) {
        let Some(model) = &self.library.model else { return };
        let Some(editing) = &mut self.editing else { return };
        let Some(held) = &mut editing.held else { return };
        if compress {
            let can = model
                .assets
                .navicust_part(held.id)
                .and_then(|p| p.compressed_bitmap().map(|c| c != p.uncompressed_bitmap()))
                .unwrap_or(false);
            if can {
                held.compressed = !held.compressed;
            }
        } else {
            held.rot = (held.rot + 1) % 4;
        }
    }

    /// Enter over the NaviCust: the part held put where it is, if it fits.
    fn place_held(&mut self) {
        let Some(model) = &self.library.model else { return };
        let Some(editing) = &self.editing else { return };
        let Some(held) = &editing.held else { return };
        let Some((_, legal)) = ghost(model, held) else { return };
        if !legal {
            self.say(t!(&self.config.language, "edit-part-doesnt-fit"));
            return;
        }
        let part = NavicustPart {
            id: held.id,
            col: held.column as u8,
            row: held.row as u8,
            rot: held.rot,
            compressed: held.compressed,
        };
        if let Some(editing) = &mut self.editing {
            editing.held = None;
            editing.message.clear();
        }
        self.apply(Edit::Navicust(NavicustEdit::AddPart(part)));
        self.nav.focus("edit.right", 0);
    }

    // ---- The navi ----

    fn pick_navi(&mut self) {
        let Some(model) = &self.library.model else { return };
        if let Some(file) = party::file(model) {
            let (crosses, rows, on) = party::cross_choices(model, file);
            self.open_pick(Pick::Edit(EditPick::Cross(crosses)), rows, on);
            return;
        }
        let current = model.save.view_navi().map(|n| n.navi());
        let ids: Vec<usize> = model
            .assets
            .navi_order()
            .iter()
            .flat_map(|row| row.iter().copied())
            .collect();
        let rows = ids
            .iter()
            .map(|&id| PickRow {
                text: navi_name(model, id).into(),
                on: Some(id) == current,
                enabled: true,
                ..Default::default()
            })
            .collect();
        let on = ids.iter().position(|&id| Some(id) == current).unwrap_or(0);
        self.open_pick(Pick::Navi(ids), rows, on);
    }

    /// BN5 DS: which of the cartridge's files is played.
    fn pick_file(&mut self) {
        let lang = self.config.language.clone();
        let Some(model) = &self.library.model else { return };
        let Some(file) = party::file(model) else { return };
        let slots = file.slots().to_vec();
        let rows = slots
            .iter()
            .map(|&slot| PickRow {
                text: t!(&lang, "save-file", num = slot as usize + 1).into(),
                on: slot == file.slot(),
                enabled: true,
                ..Default::default()
            })
            .collect();
        let on = slots.iter().position(|&s| s == file.slot()).unwrap_or(0);
        self.open_pick(Pick::Edit(EditPick::File(slots)), rows, on);
    }

    /// BN5 DS: who a party slot fields.
    fn pick_member(&mut self, slot: usize) {
        let lang = self.config.language.clone();
        let Some(model) = &self.library.model else { return };
        let Some(file) = party::file(model) else { return };
        let (choices, rows, on) = party::member_choices(&lang, model, file, slot);
        self.open_pick(Pick::Edit(EditPick::Member(slot, choices)), rows, on);
    }

    /// A choice from one of the editor's own lists.
    pub(super) fn picked_edit(&mut self, pick: EditPick, at: usize) {
        let edit = match pick {
            EditPick::Cross(crosses) => crosses.get(at).map(|c| party::set_cross(*c)),
            EditPick::File(slots) => slots.get(at).map(|s| party::play_file(*s)),
            EditPick::Member(slot, choices) => choices.get(at).map(|navi| party::set_member(slot, *navi)),
        };
        if let Some(edit) = edit {
            self.apply(edit);
        }
        self.show_edit();
    }

    pub(super) fn picked_navi(&mut self, id: usize) {
        self.apply(Edit::Navi(NaviEdit::SetNavi(id)));
        self.follow_tags();
        self.show_edit();
    }

    // ---- Done ----

    /// Save: the save written, and read again.
    fn save_edit(&mut self) {
        // (A part taken off the NaviCust and not put down goes back.)
        self.drop_held();
        let Some(model) = &mut self.library.model else { return };
        model.save.rebuild_checksum();
        let sram = model.save.to_sram_dump();
        let path = model.save_path.clone();
        if let Err(e) = STORAGE.write(&path, &sram) {
            log::error!("the save wasn't written: {e}");
            let lang = &self.config.language;
            self.say(t!(lang, "edit-not-saved", error = e.to_string()));
            self.show_edit();
            return;
        }
        log::info!("saved edited save: {}", path.display());
        let snapshot = tango_gamesupport_common_dataview::model::session_sram(model.save.as_ref());
        self.leave_edit();
        // (Ready over the save as it was: ready again over it as it is.)
        if matches!(self.fight.state.phase, tango_lobby::Phase::Lobby { .. }) && self.fight.state.local_ready() {
            if let Some(tango_lobby::Event::MatchReady) = self.fight.state.commit(snapshot) {
                self.hand_over();
            }
        }
        self.library.read_again();
        self.rescan();
    }

    /// Cancel: what was changed asked about, then forgotten.
    pub(super) fn cancel_edit(&mut self) {
        let changed = self.editing.as_ref().is_some_and(|e| e.changed);
        if changed && !matches!(self.over, Over::Ask(_)) {
            self.ask_discard();
            return;
        }
        self.discard_edit();
    }

    pub(super) fn discard_edit(&mut self) {
        self.close();
        self.leave_edit();
        self.library.read_again();
        self.library.load(&self.config);
        self.show();
        self.focus_save();
    }

    fn leave_edit(&mut self) {
        self.editing = None;
        self.screen = Screen::Play;
        self.ui.global::<Shell>().set_screen(Screen::Play);
        self.nav.enter("play", "saves");
        self.show_build();
        self.show_hints();
    }

    fn ask_discard(&mut self) {
        let lang = &self.config.language;
        let shell = self.ui.global::<Shell>();
        shell.set_ask_title(t!(lang, "edit-discard-title").into());
        shell.set_ask_body("".into());
        shell.set_ask_confirm(t!(lang, "edit-discard").into());
        shell.set_ask_cancel(t!(lang, "edit-keep-editing").into());
        shell.set_ask_danger(true);
        shell.set_ask_field(false);
        shell.set_ask_ready(true);
        shell.set_ask_error("".into());
        shell.set_asking(true);
        self.over = Over::Ask(Ask::Discard);
        self.nav.open("dialog.", Key::new("dialog.cancel", 0));
        self.show_hints();
    }

    /// The hints the editor gives: what Enter does where the focus is.
    pub(super) fn edit_hints(&self, pad: bool) -> Vec<(Vec<&'static str>, String)> {
        let Some(editing) = &self.editing else { return vec![] };
        let lang = &self.config.language;
        let focus = self.nav.focused().map(|k| k.id.as_str()).unwrap_or("");
        let at = self.nav.focused().map_or(0, |k| k.index.max(0) as usize);
        let enter = if pad { vec!["A"] } else { vec!["Enter"] };
        let escape = if pad { vec!["B"] } else { vec!["Esc"] };
        let mut hints = vec![];
        if editing.moving.is_some() {
            hints.push((if pad { vec!["✚"] } else { vec!["↑", "↓"] }, t!(lang, "hint-move")));
            hints.push((escape, t!(lang, "hint-drop")));
            return hints;
        }
        if editing.held.is_some() {
            hints.push((
                if pad {
                    vec!["✚"]
                } else {
                    vec!["↑", "↓", "←", "→"]
                },
                t!(lang, "hint-move"),
            ));
            hints.push((enter, t!(lang, "hint-place")));
            hints.push((
                if pad { vec!["Y"] } else { vec!["R"] },
                t!(lang, "navicust-edit-rotate"),
            ));
            hints.push((
                if pad { vec!["START"] } else { vec!["C"] },
                t!(lang, "navicust-edit-compress"),
            ));
            hints.push((escape, t!(lang, "hint-cancel")));
            return hints;
        }
        hints.push((
            if pad {
                vec!["✚"]
            } else {
                vec!["↑", "↓", "←", "→"]
            },
            t!(lang, "hint-move"),
        ));
        match (editing.page(), focus) {
            (Page::Folder, "edit.left") => {
                hints.push((enter, t!(lang, "hint-replace")));
                hints.push((if pad { vec!["Y"] } else { vec!["R"] }, t!(lang, "hint-regular")));
                if !pad {
                    hints.push((vec!["T"], t!(lang, "hint-tag")));
                }
                hints.push((if pad { vec!["START"] } else { vec!["M"] }, t!(lang, "hint-reorder")));
                hints.push((if pad { vec!["X"] } else { vec!["Del"] }, t!(lang, "hint-remove")));
            }
            (Page::Cards, "edit.left") => {
                hints.push((if pad { vec!["START"] } else { vec!["M"] }, t!(lang, "hint-reorder")));
                hints.push((if pad { vec!["X"] } else { vec!["Del"] }, t!(lang, "hint-remove")));
            }
            (Page::Navicust, "edit.installed") => {
                hints.push((enter, t!(lang, "hint-pick-up")));
                hints.push((if pad { vec!["X"] } else { vec!["Del"] }, t!(lang, "hint-remove")));
            }
            (Page::Cards4, "edit.left") => {
                hints.push((enter, t!(lang, "hint-replace")));
                hints.push((if pad { vec!["Y"] } else { vec!["R"] }, t!(lang, "hint-switch")));
                hints.push((if pad { vec!["X"] } else { vec!["Del"] }, t!(lang, "hint-remove")));
            }
            (Page::Deck, "edit.left") => {
                hints.push((enter, t!(lang, "hint-replace")));
                hints.push((if pad { vec!["X"] } else { vec!["Del"] }, t!(lang, "hint-remove")));
            }
            (Page::Party, "edit.left") => {
                let member = matches!(editing.lefts.get(at), Some(Left::Member(_)));
                let what = if member {
                    t!(lang, "hint-choose")
                } else {
                    t!(lang, "hint-add")
                };
                hints.push((enter, what));
                hints.push((if pad { vec!["X"] } else { vec!["Del"] }, t!(lang, "hint-remove")));
            }
            (Page::AutoBattleData, "edit.right" | "edit.used" | "edit.second") => {
                hints.push((
                    if pad { vec!["◀", "▶"] } else { vec!["←", "→"] },
                    t!(lang, "hint-count"),
                ));
                if focus == "edit.right" {
                    hints.push((enter, t!(lang, "hint-type-count")));
                }
                hints.push((if pad { vec!["X"] } else { vec!["Del"] }, t!(lang, "hint-zero")));
            }
            (Page::Folder | Page::Deck, "edit.right") if editing.replacing.is_some() => {
                hints.push((enter, t!(lang, "hint-put-in")))
            }
            (Page::Cards4 | Page::Party, "edit.right") => hints.push((enter, t!(lang, "hint-put-in"))),
            (Page::Navicust, "edit.right") => hints.push((enter, t!(lang, "hint-take"))),
            (Page::Cards, "edit.right") => hints.push((enter, t!(lang, "hint-add"))),
            _ => hints.push((enter, t!(lang, "hint-choose"))),
        }
        if editing.pages.len() > 1 {
            hints.push((if pad { vec!["L", "R"] } else { vec!["Q", "W"] }, t!(lang, "hint-tab")));
        }
        let back = match focus {
            "edit.right" | "edit.search" | "edit.sort" | "edit.used" | "edit.second"
                if editing.page() != Page::Navicust =>
            {
                t!(lang, "hint-back")
            }
            _ => t!(lang, "save-edit-cancel"),
        };
        hints.push((escape, back));
        hints
    }

    /// The library's search, typed.
    pub(super) fn search_edit(&mut self, text: String) {
        if let Some(editing) = &mut self.editing {
            editing.search = text;
        }
        self.show_edit();
    }
}

// ---- What the editor shows ----

fn show_folder(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, editing: &mut Editing) {
    let Some(chips) = model.save.view_chips() else { return };
    let folder = chips.equipped_folder_index();
    let size = chips.folder_size();
    let regular = chips.regular_chip_index(folder).flatten();
    let tags: Vec<usize> = editing.tags.clone();
    let limits = model
        .save
        .view_navi()
        .map(|n| n.folder_limits(&*model.assets))
        .unwrap_or_default();
    let usage = FolderUsage::scan(model.save.as_ref(), model.assets.as_ref(), folder);
    let selections = FolderSelections {
        regular,
        tags: match tags[..] {
            [a, b] => Some([a, b]),
            _ => None,
        },
    };
    let filled = (0..size).filter(|&s| chips.chip(folder, s).is_some()).count();
    let rows = (0..size).map(|slot| {
        let chip = chips.chip(folder, slot);
        let line = build_view::chip_line(lang, model, chip.as_ref().map(|c| c.id));
        let issues = usage.issues_for_slot(
            model.save.as_ref(),
            model.assets.as_ref(),
            folder,
            slot,
            &limits,
            selections,
        );
        let mut note = vec![];
        if regular == Some(slot) {
            note.push("REG");
        }
        if tags.contains(&slot) {
            note.push("TAG");
        }
        EditRow {
            place: (slot + 1).to_string().into(),
            icon: line.icon,
            name: line.name,
            kind: line.kind,
            note: note.join(" ").into(),
            code: chip.map(|c| c.code.to_string()).unwrap_or_default().into(),
            off: line.off,
            bad: !issues.is_empty(),
            picked: editing.moving == Some(slot) || editing.replacing == Some(slot),
            ..Default::default()
        }
    });
    view.set_left(list(rows.collect()));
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
    let search = editing.search.to_lowercase();
    let mut entries = chip_entries(model, editing.sort());
    entries.retain(|(_, name, _)| search.is_empty() || name.to_lowercase().contains(&search));
    let full = filled >= size && editing.replacing.is_none();
    let have_mb = model.assets.chips_have_mb();
    let rows: Vec<EditRow> = entries
        .iter()
        .map(|(id, _, code)| {
            let line = build_view::chip_line(lang, model, Some(*id));
            let info = model.assets.chip(*id);
            let addable = !full && usage.chip_issues(model.assets.as_ref(), *id, &limits, 1).is_empty();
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
                off: !addable,
                ..Default::default()
            }
        })
        .collect();
    editing.entries = entries.into_iter().map(|(id, _, code)| Entry::Chip(id, code)).collect();
    view.set_right(list(rows));
    view.set_right_title(t!(lang, "edit-library").into());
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
            Sort::Used | Sort::Color | Sort::Hp | Sort::Speed => std::cmp::Ordering::Equal,
        };
        by.then(a.0.cmp(&b.0)).then(a.2.cmp(&b.2))
    });
    rows.into_iter().map(|(id, name, code, _)| (id, name, code)).collect()
}

fn show_navicust(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, editing: &mut Editing) {
    let Some(grid) = navicust::Grid::of(model) else { return };
    let Some(parts) = model.save.view_navicust() else {
        return;
    };
    view.set_columns(grid.columns as i32);
    view.set_rows(grid.rows as i32);
    view.set_command_line(grid.command_line as i32);
    view.set_cells(list(build_view::grid_cells(&grid)));
    match editing.held.as_ref().and_then(|held| Some((held, ghost(model, held)?))) {
        Some((held, (cells, legal))) => {
            let has = |c: isize, r: isize| cells.contains(&(c, r));
            let squares = cells.iter().map(|&(c, r)| GhostCell {
                column: c as i32,
                row: r as i32,
                top: !has(c, r - 1),
                right: !has(c + 1, r),
                bottom: !has(c, r + 1),
                left: !has(c - 1, r),
                corner: has(c + 1, r) && has(c, r + 1) && has(c + 1, r + 1),
            });
            view.set_ghost(list(squares.collect()));
            view.set_ghost_legal(legal);
            let info = model.assets.navicust_part(held.id);
            let (fill, line) = info
                .as_ref()
                .and_then(|p| p.color())
                .map(|c| navicust::colors(&c))
                .unwrap_or_default();
            view.set_ghost_color(build_view::color(fill));
            view.set_ghost_shade(build_view::color(line));
            view.set_ghost_plus(info.is_some_and(|p| !p.is_solid()));
        }
        None => view.set_ghost(list(vec![])),
    }
    let installed = (0..parts.count()).filter_map(|i| parts.navicust_part(i));
    let rows: Vec<EditRow> = installed.map(|part| part_row(lang, model, part.id, false)).collect();
    let count = rows.len();
    view.set_left(list(rows));
    view.set_left_title(t!(lang, "navicust-edit-grid").into());
    view.set_left_count(t!(lang, "navicust-edit-count", count = count as i64).into());
    view.set_left_short(false);
    view.set_counts(list(vec![]));

    let search = editing.search.to_lowercase();
    let mut ids: Vec<(usize, String)> = vec![];
    let mut per_name: std::collections::HashMap<String, usize> = Default::default();
    for id in 0..model.assets.num_navicust_parts() {
        let Some(info) = model.assets.navicust_part(id) else {
            continue;
        };
        if info.color().is_none() || !info.uncompressed_bitmap().iter().any(|&set| set) {
            continue;
        }
        let Some(name) = info.name().filter(|n| !n.trim().is_empty()) else {
            continue;
        };
        if !search.is_empty() && !name.to_lowercase().contains(&search) {
            continue;
        }
        // (A ROM has many look-alikes of a part: a few are enough.)
        let seen = per_name.entry(name.clone()).or_default();
        if *seen >= 9 {
            continue;
        }
        *seen += 1;
        ids.push((id, name));
    }
    match editing.sort() {
        Sort::Name => ids.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0))),
        Sort::Color => {
            let rank = |id: usize| {
                model
                    .assets
                    .navicust_part(id)
                    .and_then(|p| p.color())
                    .map_or(u8::MAX, |c| color_rank(&c))
            };
            ids.sort_by_key(|&(id, _)| (rank(id), id));
        }
        _ => {}
    }
    view.set_right(list(
        ids.iter().map(|(id, _)| part_row(lang, model, *id, false)).collect(),
    ));
    view.set_right_title(t!(lang, "edit-parts").into());
    editing.entries = ids.into_iter().map(|(id, _)| Entry::Part(id)).collect();
}

/// Where a part's color sorts: as the game's own palette lists them.
fn color_rank(color: &tango_gamesupport_common_dataview::rom::NavicustPartColor) -> u8 {
    use tango_gamesupport_common_dataview::rom::NavicustPartColor as C;
    match color {
        C::White => 0,
        C::Yellow => 1,
        C::Pink => 2,
        C::Red => 3,
        C::Blue => 4,
        C::Green => 5,
        C::Orange => 6,
        C::Purple => 7,
        C::Gray => 8,
    }
}

fn part_row(lang: &LanguageIdentifier, model: &SaveModel, id: usize, picked: bool) -> EditRow {
    let info = model.assets.navicust_part(id);
    let name = info
        .as_ref()
        .and_then(|p| p.name())
        .unwrap_or_else(|| t!(lang, "build-navicust-part-unknown", id = id as i64));
    let swatch = info.as_ref().and_then(|p| p.color()).map(|c| navicust::colors(&c).0);
    EditRow {
        swatch: swatch.map(build_view::color).unwrap_or_default(),
        plus: info.as_ref().is_some_and(|p| !p.is_solid()),
        name: name.into(),
        picked,
        ..Default::default()
    }
}

/// The squares the part held covers (some may be off the board), and
/// whether it can go there: on the board, on nothing, not in its cut
/// corners, and not wholly in its ring.
fn ghost(model: &SaveModel, held: &Held) -> Option<(Vec<(isize, isize)>, bool)> {
    let grid = navicust::Grid::of(model)?;
    let info = model.assets.navicust_part(held.id)?;
    let bitmap = info
        .compressed_bitmap()
        .filter(|_| held.compressed)
        .unwrap_or_else(|| info.uncompressed_bitmap());
    let (h, w) = bitmap.dim();
    let mut offsets = vec![];
    for by in 0..h {
        for bx in 0..w {
            if bitmap[[by, bx]] {
                offsets.push((by, bx));
            }
        }
    }
    // (A quarter turn clockwise on a square: (y, x) to (x, n - 1 - y).)
    for _ in 0..held.rot % 4 {
        for o in offsets.iter_mut() {
            *o = (o.1, h - 1 - o.0);
        }
    }
    let middle = (h / 2) as isize;
    let mut cells = vec![];
    let mut legal = held.column >= 0 && held.row >= 0;
    let mut on_board = true;
    for (by, bx) in offsets {
        let column = held.column + bx as isize - middle;
        let row = held.row + by as isize - middle;
        cells.push((column, row));
        if column < 0 || row < 0 || column >= grid.columns as isize || row >= grid.rows as isize {
            legal = false;
            continue;
        }
        let cell = grid.cell(column as usize, row as usize);
        if cell.hidden || cell.part.is_some() {
            legal = false;
        }
        on_board &= cell.outside;
    }
    // (Wholly in the ring is off the board.)
    if grid.has_ring() && on_board {
        legal = false;
    }
    Some((cells, legal))
}

fn show_cards(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, editing: &mut Editing) {
    let Some(cards) = model.save.view_patch_card56s() else {
        return;
    };
    let used = build::patch_card56_total_mb(model.save.as_ref(), model.assets.as_ref()).unwrap_or(0);
    let over = build::patch_card56_overflow_slots(model.save.as_ref(), model.assets.as_ref());
    let rows = (0..cards.count()).filter_map(|slot| {
        let card = cards.patch_card(slot)?;
        let info = model.assets.patch_card56(card.id);
        Some(EditRow {
            place: (slot + 1).to_string().into(),
            name: info
                .as_ref()
                .and_then(|c| c.name())
                .unwrap_or_else(|| t!(lang, "build-patch-card-unknown", id = card.id as i64))
                .into(),
            side: info.map(|c| format!("{}MB", c.mb())).unwrap_or_default().into(),
            off: !card.enabled,
            bad: over.contains(&slot),
            picked: editing.moving == Some(slot),
            ..Default::default()
        })
    });
    let registered: Vec<usize> = (0..cards.count())
        .filter_map(|s| cards.patch_card(s))
        .map(|c| c.id)
        .collect();
    view.set_left(list(rows.collect()));
    view.set_left_title(t!(lang, "save-tab-patch-cards").into());
    view.set_left_count(t!(lang, "patch-card-edit-count", count = registered.len() as i64).into());
    let limit = build::MAX_PATCH_CARD56_MB;
    view.set_left_short(used > limit);
    let mb = BuildCount {
        text: t!(lang, "patch-card-edit-mb", mb = used as i64, limit = limit as i64).into(),
        over: used > limit,
    };
    view.set_counts(list(vec![mb]));

    let search = editing.search.to_lowercase();
    let mut ids: Vec<(usize, String, u8)> = vec![];
    for id in 0..model.assets.num_patch_card56s() {
        if registered.contains(&id) {
            continue;
        }
        let Some(info) = model.assets.patch_card56(id) else {
            continue;
        };
        let Some(name) = info.name().filter(|n| !n.trim().is_empty()) else {
            continue;
        };
        if !search.is_empty() && !name.to_lowercase().contains(&search) {
            continue;
        }
        ids.push((id, name, info.mb()));
    }
    match editing.sort() {
        Sort::Name => ids.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0))),
        Sort::Mb => ids.sort_by(|a, b| a.2.cmp(&b.2).then(a.0.cmp(&b.0))),
        _ => {}
    }
    let rows = ids.iter().map(|(_, name, mb)| EditRow {
        name: name.as_str().into(),
        side: format!("{mb}MB").into(),
        ..Default::default()
    });
    view.set_right(list(rows.collect()));
    view.set_right_title(t!(lang, "edit-cards").into());
    editing.entries = ids.into_iter().map(|(id, _, _)| Entry::Card(id)).collect();
}

fn show_card_detail(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, id: usize) {
    let info = model.assets.patch_card56(id);
    view.set_detail_name(
        info.as_ref()
            .and_then(|c| c.name())
            .unwrap_or_else(|| t!(lang, "build-patch-card-unknown", id = id as i64))
            .into(),
    );
    view.set_detail_code("".into());
    view.set_detail_image(Image::default());
    let effects = info.as_ref().map(|c| c.effects()).unwrap_or_default();
    let text: Vec<String> = effects.iter().filter_map(|e| e.name.clone()).collect();
    view.set_detail_text(text.join("\n").into());
    let facts = info.map(|c| vec![fact(t!(lang, "folder-sort-mb"), format!("{} MB", c.mb()))]);
    view.set_detail_facts(list(facts.unwrap_or_default()));
}

fn show_part_detail(view: &EditView, model: &SaveModel, id: usize) {
    let info = model.assets.navicust_part(id);
    view.set_detail_name(info.as_ref().and_then(|p| p.name()).unwrap_or_default().into());
    view.set_detail_code("".into());
    view.set_detail_image(Image::default());
    let text = info.and_then(|p| p.description()).map(|d| build_view::one_line(&d));
    view.set_detail_text(text.unwrap_or_default().into());
    view.set_detail_facts(list(vec![]));
}

fn fact(label: String, value: String) -> Fact {
    Fact {
        label: label.into(),
        value: value.into(),
    }
}

fn navi_name(model: &SaveModel, id: usize) -> String {
    model
        .assets
        .navi(id)
        .and_then(|n| n.name())
        .unwrap_or_else(|| format!("#{id}"))
}

fn fonts_of(model: &SaveModel) -> &'static str {
    crate::fonts::family(build_view::game_script(model))
}

fn page_name(lang: &LanguageIdentifier, page: Page) -> String {
    match page {
        Page::Folder => t!(lang, "save-tab-folder"),
        Page::Navicust => t!(lang, "save-tab-navicust"),
        Page::Cards | Page::Cards4 => t!(lang, "save-tab-patch-cards"),
        Page::AutoBattleData => t!(lang, "save-tab-auto-battle-data"),
        Page::Deck => t!(lang, "save-tab-program-deck"),
        Page::Party => t!(lang, "save-tab-party"),
    }
}

fn sort_name(lang: &LanguageIdentifier, page: Page, sort: Sort) -> String {
    match (page, sort) {
        (Page::Navicust, Sort::Name) => t!(lang, "navicust-sort-name"),
        (Page::Navicust, Sort::Color) => t!(lang, "navicust-sort-color"),
        (Page::Navicust, _) => t!(lang, "navicust-sort-id"),
        (Page::Cards, Sort::Name) => t!(lang, "patch-card-sort-name"),
        (Page::Cards, Sort::Mb) => t!(lang, "patch-card-sort-mb"),
        (Page::Cards, _) => t!(lang, "patch-card-sort-id"),
        (_, Sort::Used) => t!(lang, "auto-battle-data-edit-used"),
        (_, Sort::Id) => t!(lang, "folder-sort-id"),
        (_, Sort::Name) => t!(lang, "folder-sort-name"),
        (_, Sort::Code) => t!(lang, "folder-sort-code"),
        (Page::Deck, Sort::Attack) => t!(lang, "folder-sort-ap"),
        (_, Sort::Attack) => t!(lang, "folder-sort-attack"),
        (_, Sort::Mb) => t!(lang, "folder-sort-mb"),
        (_, Sort::Element) => t!(lang, "folder-sort-element"),
        (_, Sort::Hp) => t!(lang, "folder-sort-hp"),
        (_, Sort::Speed) => t!(lang, "folder-sort-sp"),
        (_, Sort::Color) => t!(lang, "navicust-sort-color"),
    }
}

/// Why a chip can't go in, said.
fn reason(lang: &LanguageIdentifier, kind: BuildViolationKind) -> String {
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
