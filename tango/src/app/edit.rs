//! Editing a save: its folder, its NaviCust, its patch cards, its navi; and
//! its auto battle data. What one game alone has (`own`) is asked of that
//! game's own UI, which says what is in the lists and what Enter does.
//!
//! The edits are the shared model's (`model::apply_edit`), made to the save
//! chosen as it is held in memory; Save writes it, Cancel reads it again.

use super::{App, Ask, Over, Pick};
use crate::build_view::{self, list};
use crate::library::STORAGE;
use crate::nav::{Direction, Key};
use crate::violations::reason;
use crate::{navicust, own, t};
use slint::{ComponentHandle, Model as _, ModelRc, VecModel};
use tango_gamesupport_common_dataview::build::{self, BuildViolationKind, FolderSelections, FolderUsage};
use tango_gamesupport_common_dataview::model::{
    self, ChipEdit, Edit, NaviEdit, NavicustEdit, PatchCard56Edit, SaveModel,
};
use tango_gamesupport_common_dataview::rom::{self, ChipClass};
use tango_gamesupport_common_dataview::save::{ChipCode, FolderLimits, NavicustPart};
use tango_gamesupport_common_ui::rows::{chip_detail, emblem, emblem_tint, navi_name};
use tango_gamesupport_common_ui::{Choices, Detail, Lists, Row, State, Tab, Then};
use tango_library::storage::Storage as _;
use tango_ui::{
    BuildCount, BuildTab, Control, EditPage, EditRow, EditView, Fact, GhostCell, NaviPlate, Part, RowAct, RowActs,
    RowDrag, Screen, Shell, Theme,
};
use unic_langid::LanguageIdentifier;

pub use crate::input::EditKey;

mod abd;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Folder,
    Navicust,
    Cards,
    AutoBattleData,
    /// A page the save's game alone has.
    Own(Tab),
}

impl Page {
    /// The tab of the build it edits.
    fn tab(self) -> Tab {
        match self {
            Page::Folder => Tab::Folder,
            Page::Navicust => Tab::Navicust,
            Page::Cards => Tab::PatchCards,
            Page::AutoBattleData => Tab::AutoBattleData,
            Page::Own(tab) => tab,
        }
    }

    /// Where the focus begins on it, and goes back to: a phone has no room
    /// for the parts beside the NaviCust.
    fn main(self, phone: bool) -> Control {
        match self {
            Page::Navicust if phone => Control::EditGrid,
            Page::Navicust => Control::EditRight,
            _ => Control::EditLeft,
        }
    }
}

/// A row of the right-hand list.
#[derive(Clone)]
enum Entry {
    Chip(usize, ChipCode),
    Part(usize),
    Card(usize),
    /// A chip whose uses the auto battle data counts.
    Counted(usize),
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
    /// The folder slot marked, the one the cursor was last on: the
    /// library's next chip goes in it, in place of the one there.
    filling: usize,
    /// The row being moved.
    moving: Option<usize>,
    /// The Tag chips picked: a pair is set once there are two.
    tags: Vec<usize>,
    held: Option<Held>,
    /// The wheel's way since its last quarter turn of the part held.
    wheel: i32,
    /// The chips on the auto battle data's left list, which has headings
    /// and empty places among them.
    dealt: Vec<Option<usize>>,
    /// The row the pointer is on: it shows beside the lists in place of
    /// the one the focus is on.
    hovered: Option<Key>,
    /// What the game's own page remembers.
    own: State,
    /// The chip whose uses are being counted, and its row in the list.
    counting: Option<(usize, usize)>,
    /// On a phone: what can go in it shows, in place of what is in it.
    adding: bool,
    message: String,
    changed: bool,
}

/// What the library sorts by, per page.
const CHIP_SORTS: [Sort; 6] = [Sort::Id, Sort::Name, Sort::Code, Sort::Attack, Sort::Mb, Sort::Element];
const PART_SORTS: [Sort; 3] = [Sort::Id, Sort::Name, Sort::Color];
const CARD_SORTS: [Sort; 3] = [Sort::Id, Sort::Name, Sort::Mb];
const COUNTED_SORTS: [Sort; 3] = [Sort::Id, Sort::Name, Sort::Used];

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
            Page::AutoBattleData => &COUNTED_SORTS,
            // (It has its own: `GameUi::sorts`.)
            Page::Own(_) => &[],
        }
    }

    /// The library's row that counts chip `id`'s uses.
    fn row_counting(&self, id: usize) -> Option<usize> {
        let counts = |entry: &Entry| matches!(entry, Entry::Counted(c) if *c == id);
        self.entries.iter().position(counts)
    }

    fn sort(&self) -> Sort {
        self.sorts().get(self.sort).copied().unwrap_or(Sort::Id)
    }
}

/// The pages a save can be edited on.
fn pages(model: &mut SaveModel) -> Vec<Page> {
    let own = own::of(model).map(|own| (Page::Own(own.tab()), own.alone()));
    if let Some((page, true)) = own {
        return vec![page];
    }
    let can = model::probe_editability(model.save.as_mut());
    let mut pages = vec![];
    if can.navicust {
        pages.push(Page::Navicust);
    }
    if can.folder {
        pages.push(Page::Folder);
    }
    if let Some((page, _)) = own {
        pages.push(page);
    } else if can.patch_cards {
        pages.push(Page::Cards);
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
        (model.editability.any() || own::of(model).is_some()) && self.playing.is_none()
    }

    /// Edit the save chosen: the tab of it that is shown, or its folder if
    /// that tab can't be edited.
    pub(super) fn edit_save(&mut self) {
        if !self.can_edit() || self.fight.state.handoff_pending() {
            return;
        }
        let at = self.tab_at();
        let Some(model) = &mut self.library.model else { return };
        let shown = build_view::tabs(model).get(at).copied();
        let pages = pages(model);
        let page_of = |tab| pages.iter().position(|p| Some(p.tab()) == tab);
        let page = page_of(shown).or_else(|| page_of(Some(Tab::Folder))).unwrap_or(0);
        let phone = self.ui.global::<Theme>().get_phone();
        let main = pages.get(page).map_or(Control::EditLeft, |p| p.main(phone));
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
            filling: 0,
            moving: None,
            tags,
            held: None,
            wheel: 0,
            dealt: vec![],
            hovered: None,
            own: State::default(),
            counting: None,
            adding: false,
            message: String::new(),
            changed: false,
        });
        self.close();
        self.screen = Screen::Edit;
        self.ui.global::<Shell>().set_screen(Screen::Edit);
        self.nav.enter(Screen::Edit, main);
        // (From the top, not where the last edit ended.)
        self.nav.focus(main, 0);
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
        // (Whichever of the lists the focus is in, or on its way to.)
        let adding = match self.nav.going().map(|key| key.id) {
            _ if !self.ui.global::<Theme>().get_phone() => false,
            Some(Control::EditRight | Control::EditSearch | Control::EditSort) => true,
            Some(Control::EditLeft | Control::EditGrid | Control::EditInstalled) => false,
            _ => editing.adding,
        };
        if adding != editing.adding {
            // (The row the finger was on goes with its list.)
            editing.hovered = None;
            editing.adding = adding;
        }
        view.set_adding(adding);
        view.set_title(crate::library::save_name(&self.config, &model.save_path).into());
        view.set_face(fonts_of(model).into());
        let broken = build_view::broken(model);
        let tabs = editing.pages.iter().map(|p| BuildTab {
            text: page_name(&lang, *p).into(),
            bad: broken.contains(&p.tab()),
        });
        view.set_tabs(list(tabs.collect()));
        view.set_tab(editing.page as i32);
        let own = own::of(model);
        let navis = own.as_ref().and_then(|own| own.navis());
        view.set_navi_plate(Default::default());
        let files = own.and_then(|own| own.files(&lang));
        match navis {
            Some(navis) => {
                view.set_can_navi(true);
                view.set_navi(navis.now().into());
            }
            None => {
                let navi = model.save.view_navi().map(|n| n.navi());
                view.set_can_navi(model.editability.navi && !model.assets.navi_order().is_empty());
                view.set_navi_plate(navi.map(|navi| navi_plate(model, navi)).unwrap_or_default());
            }
        }
        view.set_can_file(files.as_ref().is_some_and(|files| files.rows.len() > 1));
        view.set_file(files.map(|files| files.now()).unwrap_or_default().into());
        view.set_changed(editing.changed);
        view.set_legal(broken.is_empty());
        view.set_message(editing.message.as_str().into());
        // (What is wrong on the tab shown; or that something is on another.)
        let mut problems = crate::violations::on_tab(&lang, model, editing.page().tab());
        if problems.is_empty() && !broken.is_empty() {
            problems.push(t!(&lang, "edit-not-legal"));
        }
        view.set_problems(problems.join("\n").into());
        let sorts = sort_names(&lang, model, editing);
        view.set_sort(sorts.get(editing.sort).cloned().unwrap_or_default().into());
        view.set_search(editing.search.as_str().into());
        view.set_holding(editing.held.is_some());
        view.set_drags(matches!(editing.page(), Page::Folder | Page::Cards | Page::Own(_)));
        match editing.page() {
            Page::Folder => {
                view.set_page(EditPage::Lists);
                show_folder(&lang, &view, model, editing);
            }
            Page::Navicust => {
                view.set_page(EditPage::Navicust);
                show_navicust(&lang, &view, model, editing);
            }
            Page::Cards => {
                view.set_page(EditPage::Lists);
                show_cards(&lang, &view, model, editing);
            }
            Page::AutoBattleData => {
                view.set_page(EditPage::Counts);
                abd::show(&lang, &view, model, editing);
            }
            Page::Own(_) => {
                if let Some(own) = own::of(model) {
                    view.set_own(own.page().into());
                    view.set_page(match own.page() {
                        "" => EditPage::Lists,
                        _ => EditPage::Own,
                    });
                    let lists = own.lists(&lang, editing.sort, &editing.search, &mut editing.own);
                    show_lists(&view, lists);
                }
            }
        }
        self.show_detail();
    }

    /// The focus moved: the chip whose uses are counted, and the slot what
    /// is chosen goes in on a game's own page, follow it.
    pub(super) fn edit_focus_moved(&mut self) {
        let Some(key) = self.nav.focused().cloned() else { return };
        let Some(editing) = &mut self.editing else { return };
        let at = key.index.max(0) as usize;
        match (editing.page(), key.id) {
            (Page::Folder, Control::EditLeft) if editing.filling != at => {
                editing.filling = at;
                self.show_edit();
            }
            (Page::AutoBattleData, Control::EditRight) => {
                if let Some(Entry::Counted(id)) = editing.entries.get(at) {
                    editing.counting = Some((*id, at));
                }
            }
            // (Its counts show for a chip of the deck too, and can be typed.)
            (Page::AutoBattleData, Control::EditLeft) => {
                if let Some(id) = editing.dealt.get(at).copied().flatten() {
                    editing.counting = Some((id, editing.row_counting(id).unwrap_or(0)));
                }
            }
            (Page::Own(_), Control::EditLeft) => {
                let own = self.library.model.as_ref().and_then(own::of);
                let slot = own.and_then(|own| own.slot_at(at));
                if slot.is_some() && slot != editing.own.slot {
                    editing.own.slot = slot;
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
    pub(super) fn edit_hovered(&mut self, id: Control, index: i32, on: bool) {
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
        let focus = self.nav.focused();
        let at = focus.map(|k| k.index.max(0) as usize).unwrap_or(0);
        let page = editing.page();
        if page == Page::AutoBattleData {
            let id = match focus.map(|k| k.id) {
                Some(Control::EditRight) => match editing.entries.get(at) {
                    Some(Entry::Counted(id)) => Some(*id),
                    _ => None,
                },
                Some(Control::EditUsed | Control::EditSecond) => editing.counting.map(|(id, _)| id),
                Some(Control::EditLeft) => editing.dealt.get(at).copied().flatten(),
                _ => None,
            };
            abd::show_counts(&view, model, id);
        }
        // (The row the pointer is on, unless a count is being typed.)
        let focus = match (&editing.hovered, focus.map(|k| k.id)) {
            (_, Some(Control::EditUsed | Control::EditSecond)) => focus,
            (Some(hovered), _) => Some(hovered),
            _ => focus,
        };
        view.set_acts(focus.map(|key| self.acts(key)).unwrap_or_else(no_acts));
        // (A count is typed in the fields beside it.)
        let does = focus
            .filter(|_| page != Page::AutoBattleData)
            .and_then(|key| self.does(key));
        view.set_does(does.unwrap_or_default().into());
        let at = focus.map(|k| k.index.max(0) as usize).unwrap_or(at);
        let detail = match (page, focus.map(|k| k.id)) {
            (Page::Own(_), _) => focus
                .and_then(row_of)
                .zip(own::of(model))
                .map(|(row, own)| own.detail(lang, row, &editing.own)),
            (Page::AutoBattleData, Some(Control::EditUsed | Control::EditSecond)) => {
                editing.counting.map(|(id, _)| chip_detail(lang, model, id))
            }
            (Page::AutoBattleData, Some(Control::EditLeft)) => {
                let id = editing.dealt.get(at).copied().flatten();
                id.map(|id| chip_detail(lang, model, id))
            }
            (Page::Folder, Some(Control::EditLeft)) => model.save.view_chips().and_then(|v| {
                let chip = v.chip(v.equipped_folder_index(), at)?;
                Some(Detail {
                    wrong: crate::violations::on_slot(lang, model, page.tab(), at),
                    ..folder_chip_detail(lang, model, chip.id, chip.code)
                })
            }),
            (Page::Cards, Some(Control::EditLeft)) => {
                let card = model.save.view_patch_card56s().and_then(|v| v.patch_card(at));
                card.map(|card| Detail {
                    wrong: crate::violations::on_slot(lang, model, page.tab(), at),
                    ..card_detail(lang, model, card.id)
                })
            }
            (_, Some(Control::EditRight)) => editing.entries.get(at).map(|entry| match entry {
                Entry::Chip(id, code) => Detail {
                    wrong: Adding::to(model, editing.filling)
                        .and_then(|adding| adding.breaks(lang, model, *id))
                        .into_iter()
                        .collect(),
                    ..folder_chip_detail(lang, model, *id, *code)
                },
                Entry::Card(id) => card_detail(lang, model, *id),
                Entry::Part(id) => part_detail(model, *id),
                Entry::Counted(id) => chip_detail(lang, model, *id),
            }),
            (Page::Navicust, _) => editing.held.as_ref().map(|held| part_detail(model, held.id)),
            _ => None,
        };
        let detail = detail.unwrap_or_default();
        view.set_detail_name(detail.name.into());
        view.set_detail_code(detail.code.into());
        view.set_detail_text(detail.text.into());
        view.set_detail_wrong(detail.wrong.join("\n").into());
        view.set_detail_image(detail.image);
        let facts = detail.facts.into_iter().map(|(label, value)| Fact {
            label: label.into(),
            value: value.into(),
        });
        view.set_detail_facts(list(facts.collect()));
        view.set_detail_gauge(list(detail.gauge));
    }

    /// A control of the editor's.
    pub(super) fn activate_edit(&mut self, id: Control, at: usize) {
        match id {
            Control::EditSave => self.save_edit(),
            Control::EditCancel => self.cancel_edit(),
            Control::EditTab => self.edit_page(at),
            Control::EditNavi => self.pick_navi(),
            Control::EditFile => self.pick_file(),
            Control::EditSort => self.edit_key(EditKey::Sort),
            Control::EditClear => {
                let Some(editing) = &mut self.editing else { return };
                let edit = match editing.page() {
                    Page::Folder => Edit::Chips(ChipEdit::ClearFolder),
                    Page::Navicust => Edit::Navicust(NavicustEdit::ClearAll),
                    Page::Cards => Edit::PatchCard56s(PatchCard56Edit::ClearAll),
                    Page::AutoBattleData => abd::clear(),
                    Page::Own(_) => {
                        let own = self.library.model.as_ref().and_then(own::of);
                        let Some(own) = own else { return };
                        own.clear(&mut editing.own)
                    }
                };
                editing.tags.clear();
                editing.filling = 0;
                editing.moving = None;
                self.apply(edit);
            }
            Control::EditTurn | Control::EditCompress => {
                self.turn_held(id == Control::EditCompress);
                self.nav.focus(Control::EditGrid, 0);
            }
            Control::EditPutAway => self.off_press(2),
            Control::EditAdd => {
                let gap = self.first_gap();
                let Some(editing) = &mut self.editing else { return };
                if let Some(gap) = gap {
                    editing.filling = gap;
                }
                editing.message.clear();
                self.nav.focus(Control::EditRight, 0);
            }
            Control::EditClose => {
                self.edit_back();
            }
            // (On a phone a tap says what it is: what can be done with it is
            // under the list.)
            Control::EditLeft | Control::EditRight if self.on_phone() && !self.nav.by_keys() => {}
            Control::EditLeft => self.left_chosen(at),
            Control::EditInstalled => self.pick_up(at),
            Control::EditRight => self.right_chosen(at),
            Control::EditGrid => self.place_held(),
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
        editing.filling = 0;
        editing.moving = None;
        editing.own = State::default();
        editing.message.clear();
        let main = editing.page().main(self.ui.global::<Theme>().get_phone());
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

    /// Enter on a row of the left list: a folder slot to fill.
    fn left_chosen(&mut self, slot: usize) {
        let Some(editing) = &mut self.editing else { return };
        editing.message.clear();
        if editing.moving.is_some() {
            editing.moving = None;
            return;
        }
        match editing.page() {
            // The keys go on to the library, for what to put there. The
            // pointer goes there by itself: the slot clicked is marked.
            Page::Folder if self.nav.by_keys() || self.ui.global::<Theme>().get_phone() => {
                editing.filling = slot;
                self.nav.focus(Control::EditRight, 0);
            }
            Page::Folder => editing.filling = slot,
            Page::AutoBattleData => {
                let row = editing.dealt.get(slot).copied().flatten();
                if let Some(row) = row.and_then(|id| editing.row_counting(id)) {
                    self.nav.focus(Control::EditRight, row as i32);
                }
            }
            Page::Own(_) => self.own_does(Row::Left(slot), None),
            Page::Navicust | Page::Cards => {}
        }
    }

    /// Enter on a row of the library: it goes into the folder (in the slot
    /// being replaced, if one is), the parts' is held, the cards' added.
    fn right_chosen(&mut self, at: usize) {
        let Some(editing) = &self.editing else { return };
        if matches!(editing.page(), Page::Own(_)) {
            self.own_does(Row::Right(at), None);
            return;
        }
        let Some(entry) = editing.entries.get(at).cloned() else {
            return;
        };
        match entry {
            Entry::Chip(id, code) => {
                self.put_chip(id, code);
            }
            Entry::Part(id) => self.hold(id),
            Entry::Card(id) => self.toggle_card(id),
            Entry::Counted(id) => {
                if let Some(editing) = &mut self.editing {
                    editing.counting = Some((id, at));
                }
                self.nav.focus(Control::EditUsed, 0);
            }
        }
    }

    /// Enter on a row of the game's own page; or the row let go `onto`
    /// another of the left list.
    fn own_does(&mut self, row: Row, onto: Option<usize>) {
        let goes = self.nav.by_keys() || self.on_phone();
        let (Some(editing), Some(model)) = (&mut self.editing, &self.library.model) else {
            return;
        };
        let lang = &self.config.language;
        let Some(own) = own::of(model) else { return };
        let then = match onto {
            Some(onto) => own.dropped(lang, row, onto, &mut editing.own),
            None => own.enter(lang, row, &mut editing.own),
        };
        drop(own);
        editing.message.clear();
        match then {
            Then::Nothing => {}
            Then::Right(row) if goes => self.nav.focus(Control::EditRight, row as i32),
            // (The pointer goes there by itself.)
            Then::Right(_) => {}
            Then::Edit(edits, to) => {
                for edit in edits {
                    self.apply(edit);
                }
                if let Some(row) = to {
                    self.nav.focus(Control::EditLeft, row as i32);
                }
            }
            Then::Say(why_not) => editing.message = why_not,
            Then::Pick(choices) => self.pick_one_of(choices),
        }
    }

    /// A chip of the library put in the folder's marked slot, in place of
    /// the one there, and the mark on to the next; or why it can't be is
    /// said, and it isn't.
    fn put_chip(&mut self, id: usize, code: ChipCode) -> bool {
        let lang = self.config.language.clone();
        let (Some(editing), Some(model)) = (&mut self.editing, &self.library.model) else {
            return false;
        };
        let Some(adding) = Adding::to(model, editing.filling) else {
            return false;
        };
        if let Some(why_not) = adding.breaks(&lang, model, id) {
            editing.message = why_not;
            return false;
        }
        let size = model.save.view_chips().map(|v| v.folder_size()).unwrap_or(0);
        let slot = editing.filling;
        editing.message.clear();
        editing.tags.retain(|&t| t != slot);
        editing.filling = (slot + 1).min(size.saturating_sub(1));
        let chip = Some(tango_gamesupport_common_dataview::save::Chip { id, code });
        self.apply(Edit::Chips(ChipEdit::PutChip { slot, chip }));
        self.follow_tags();
        if let Some(editing) = &self.editing {
            self.nav.focus(Control::EditLeft, editing.filling as i32);
        }
        true
    }

    /// A card of the library put in at the end of the list; one that is in
    /// taken out again. One that would take the cards past their MB isn't
    /// put in: why is said.
    fn toggle_card(&mut self, id: usize) {
        let lang = self.config.language.clone();
        let (Some(editing), Some(model)) = (&mut self.editing, &self.library.model) else {
            return;
        };
        editing.message.clear();
        if let Some(slot) = card_in(model, id) {
            self.apply(Edit::PatchCard56s(PatchCard56Edit::RemoveCard { slot }));
            return;
        }
        if let Some(mb) = card_too_big(model, id) {
            editing.message = t!(&lang, "edit-card-needs", mb = mb as i64);
            return;
        }
        self.apply(Edit::PatchCard56s(PatchCard56Edit::AddCard { id }));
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
        let Some(editing) = &mut self.editing else { return };
        // (What was said was about the edit before.)
        editing.message.clear();
        let page = editing.page();
        let focus = self.nav.focused().cloned();
        let on = |id: Control| focus.as_ref().is_some_and(|k| k.id == id);
        let at = focus.as_ref().map(|k| k.index.max(0) as usize).unwrap_or(0);
        match (key, page) {
            (EditKey::Sort, _) => {
                let (Some(editing), Some(model)) = (&mut self.editing, &self.library.model) else {
                    return;
                };
                let sorts = sort_names(&self.config.language, model, editing).len();
                editing.sort = (editing.sort + 1) % sorts.max(1);
            }
            (EditKey::Regular, Page::Navicust) | (EditKey::Compress, Page::Navicust) => {
                self.turn_held(key == EditKey::Compress);
            }
            (EditKey::Remove, Page::Navicust) if on(Control::EditGrid) => self.off_press(2),
            (EditKey::Regular, Page::Folder) if on(Control::EditLeft) => self.toggle_regular(at),
            (EditKey::Tag, Page::Folder) if on(Control::EditLeft) => self.toggle_tag(at),
            (EditKey::Move, Page::Folder | Page::Cards) if on(Control::EditLeft) => {
                let holds = self.holds(at);
                let Some(editing) = &mut self.editing else { return };
                editing.moving = match editing.moving {
                    Some(_) => None,
                    None if holds => Some(at),
                    None => None,
                };
            }
            // (Its slot stays where it is, empty, to be filled.)
            (EditKey::Remove, Page::Folder) if on(Control::EditLeft) => {
                if self.holds(at) {
                    self.let_go();
                    if let Some(editing) = &mut self.editing {
                        editing.tags.retain(|&t| t != at);
                        editing.filling = at;
                    }
                    self.apply(Edit::Chips(ChipEdit::PutChip { slot: at, chip: None }));
                    self.follow_tags();
                }
            }
            (EditKey::Remove, Page::Cards) if on(Control::EditLeft) => {
                if self.holds(at) {
                    self.let_go();
                    self.apply(Edit::PatchCard56s(PatchCard56Edit::RemoveCard { slot: at }));
                }
            }
            (EditKey::Regular | EditKey::Remove, Page::Own(_)) if on(Control::EditLeft) => {
                let own = self.library.model.as_ref().and_then(own::of);
                let edit = own.and_then(|own| match key {
                    EditKey::Remove => own.remove(at),
                    _ => own.switch(at).map(|(_, edit)| edit),
                });
                if let Some(edit) = edit {
                    self.apply(edit);
                }
            }
            (EditKey::Remove, Page::AutoBattleData)
                if on(Control::EditRight) || on(Control::EditUsed) || on(Control::EditSecond) =>
            {
                let id = match self.editing.as_ref().and_then(|e| e.entries.get(at)) {
                    Some(Entry::Counted(id)) if on(Control::EditRight) => Some(*id),
                    _ => self.editing.as_ref().and_then(|e| e.counting).map(|(id, _)| id),
                };
                if let Some(id) = id {
                    self.apply(abd::set_used(id, 0));
                    self.apply(abd::set_second(id, 0));
                }
            }
            (EditKey::Remove, Page::Navicust) if on(Control::EditInstalled) => {
                let slot = self.installed_slots().get(at).copied();
                if let Some(slot) = slot {
                    self.apply(Edit::Navicust(NavicustEdit::RemovePart { slot }));
                }
            }
            _ => return,
        }
        self.show_edit();
    }

    /// What can be done with row `key`, which has its buttons out.
    fn acts(&self, key: &Key) -> RowActs {
        let (Some(editing), Some(model)) = (&self.editing, &self.library.model) else {
            return no_acts();
        };
        let at = key.index.max(0) as usize;
        let none = RowActs {
            nav: key.id,
            row: key.index,
            ..no_acts()
        };
        match (editing.page(), key.id) {
            (Page::Folder, Control::EditLeft) if self.holds(at) => {
                let Some(chips) = model.save.view_chips() else {
                    return no_acts();
                };
                let folder = chips.equipped_folder_index();
                let regular = chips.regular_chip_index(folder);
                RowActs {
                    regular: regular.is_some(),
                    is_regular: regular.flatten() == Some(at),
                    tag: chips.tag_chip_indexes(folder).is_some(),
                    is_tag: editing.tags.contains(&at),
                    remove: true,
                    ..none
                }
            }
            (Page::Cards, Control::EditLeft) if self.holds(at) => RowActs { remove: true, ..none },
            (Page::Navicust, Control::EditInstalled) if at < self.installed_slots().len() => {
                RowActs { remove: true, ..none }
            }
            (Page::Own(_), Control::EditLeft) => {
                let Some(own) = own::of(model) else { return no_acts() };
                let switch = own.switch(at);
                RowActs {
                    switch: switch.is_some(),
                    is_on: switch.is_some_and(|(on, _)| on),
                    remove: own.remove(at).is_some(),
                    ..none
                }
            }
            _ => no_acts(),
        }
    }

    /// A row's button clicked: its key, on that row.
    pub(super) fn act_on_row(&mut self, id: Control, index: i32, act: RowAct) {
        let did = self.nav.pointed(id, index);
        self.did(did);
        self.edit_key(match act {
            RowAct::Enter => {
                match id {
                    Control::EditLeft => self.left_chosen(index.max(0) as usize),
                    _ => self.right_chosen(index.max(0) as usize),
                }
                self.show_edit();
                return;
            }
            RowAct::Regular | RowAct::Switch => EditKey::Regular,
            RowAct::Tag => EditKey::Tag,
            RowAct::Remove => EditKey::Remove,
        });
    }

    /// What Enter does on a row, in a word; nothing, if it does nothing.
    fn does(&self, key: &Key) -> Option<String> {
        let (Some(editing), Some(model)) = (&self.editing, &self.library.model) else {
            return None;
        };
        let lang = &self.config.language;
        Some(match (editing.page(), key.id) {
            (Page::Folder, Control::EditLeft) if self.holds(key.index.max(0) as usize) => t!(lang, "hint-replace"),
            (Page::Folder, Control::EditLeft) => t!(lang, "hint-add"),
            (Page::Folder, Control::EditRight) => t!(lang, "hint-put-in"),
            (Page::Cards, Control::EditRight) => match editing.entries.get(key.index.max(0) as usize) {
                Some(Entry::Card(id)) if card_in(model, *id).is_some() => t!(lang, "hint-remove"),
                _ => t!(lang, "hint-add"),
            },
            (Page::Navicust, Control::EditInstalled) => t!(lang, "hint-pick-up"),
            (Page::Navicust, Control::EditRight) => t!(lang, "hint-take"),
            (Page::AutoBattleData, Control::EditRight) => t!(lang, "hint-type-count"),
            (Page::Own(_), Control::EditLeft | Control::EditRight) => {
                own::of(model)?.enter_hint(lang, row_of(key)?, &editing.own)
            }
            _ => return None,
        })
    }

    /// Where row `from` of list `id`, being dragged, would go, let go at
    /// `at` in the window.
    fn landing(&self, id: Control, from: usize, at: (f32, f32)) -> Option<Landing> {
        let (editing, model) = (self.editing.as_ref()?, self.library.model.as_ref()?);
        let registry = self.nav.registry();
        let registry = registry.borrow();
        let library = id == Control::EditRight;
        if !library && (registry.over(Control::EditRight, at) || registry.over(Control::EditSearch, at)) {
            return Some(Landing::Out);
        }
        let onto = registry.row_at(Control::EditLeft, at)?;
        let places = self.places();
        match editing.page() {
            // (A chip in place of the slot's; a card in at the place, past
            // the last at the end.)
            Page::Folder if library => Some(Landing::On(onto.min(places.checked_sub(1)?))),
            Page::Cards if library => Some(Landing::Between(onto.min(places))),
            Page::Folder | Page::Cards => Some(Landing::Between(onto.min(places.checked_sub(1)?))),
            Page::Own(_) => {
                let row = if library { Row::Right(from) } else { Row::Left(from) };
                own::of(model)?.lands(row, onto, &editing.own).map(Landing::On)
            }
            Page::Navicust | Page::AutoBattleData => None,
        }
    }

    /// A row being dragged is at `at`: where it would go is shown.
    pub(super) fn row_over(&mut self, id: Control, from: usize, at: (f32, f32)) {
        let landing = self.landing(id, from, at);
        let drag = self.ui.global::<RowDrag>();
        let (to, opens) = match landing {
            Some(Landing::Between(to)) => (to as i32, true),
            Some(Landing::On(to)) => (to as i32, false),
            Some(Landing::Out) | None => (-1, false),
        };
        drag.set_to(to);
        drag.set_opens(opens);
        drag.set_removing(matches!(landing, Some(Landing::Out)));
    }

    /// A row dragged is let go at `at`.
    pub(super) fn row_dropped(&mut self, id: Control, from: usize, at: (f32, f32)) {
        let Some(landing) = self.landing(id, from, at) else {
            return;
        };
        let Some(editing) = &mut self.editing else { return };
        editing.message.clear();
        let library = id == Control::EditRight;
        match (landing, editing.page()) {
            (Landing::Out, _) => self.act_on_row(id, from as i32, RowAct::Remove),
            (Landing::On(to), Page::Own(_)) => {
                let row = if library { Row::Right(from) } else { Row::Left(from) };
                self.own_does(row, Some(to));
            }
            (Landing::On(to) | Landing::Between(to), _) if library => self.put_at(from, to),
            (Landing::On(to) | Landing::Between(to), _) => self.move_row(from, to),
        }
        if let Some(editing) = &mut self.editing {
            // (The pointer is on what is there now.)
            editing.hovered = None;
        }
        self.show_edit();
    }

    /// A row of the library put at a place in the left list: a chip in
    /// place of the one there, the slot then marked; a card in before the
    /// one there (past the last, at the end), or moved there if it is in.
    fn put_at(&mut self, row: usize, to: usize) {
        let places = self.places();
        let Some(editing) = &mut self.editing else { return };
        match editing.entries.get(row).cloned() {
            Some(Entry::Chip(id, code)) => {
                let was = std::mem::replace(&mut editing.filling, to);
                if self.put_chip(id, code) {
                    if let Some(editing) = &mut self.editing {
                        editing.filling = to;
                    }
                    self.nav.focus(Control::EditLeft, to as i32);
                } else if let Some(editing) = &mut self.editing {
                    editing.filling = was;
                }
            }
            Some(Entry::Card(id)) => {
                let Some(model) = &self.library.model else { return };
                if let Some(at) = card_in(model, id) {
                    self.move_row(at, to.min(places.saturating_sub(1)));
                    return;
                }
                self.toggle_card(id);
                let added = self.library.model.as_ref().and_then(|model| card_in(model, id));
                if added.is_some() && to < places {
                    self.move_row(places, to);
                }
            }
            _ => {}
        }
    }

    /// A row of the left list moved to the place of another, and the focus
    /// with it.
    fn move_row(&mut self, from: usize, to: usize) {
        let Some(editing) = &self.editing else { return };
        if !self.holds(from) || to >= self.places() {
            return;
        }
        let edit = match editing.page() {
            Page::Folder => Edit::Chips(ChipEdit::MoveChip { from, to }),
            Page::Cards => Edit::PatchCard56s(PatchCard56Edit::MoveCard { from, to }),
            Page::Navicust | Page::AutoBattleData | Page::Own(_) => return,
        };
        self.let_go();
        if from != to {
            self.apply(edit);
            self.follow_tags();
        }
        if let Some(editing) = &mut self.editing {
            if editing.page() == Page::Folder {
                editing.filling = to;
            }
        }
        self.nav.focus(Control::EditLeft, to as i32);
    }

    /// No row is being moved: the rows are about to change places.
    fn let_go(&mut self) {
        if let Some(editing) = &mut self.editing {
            editing.moving = None;
        }
    }

    /// How many places the left list's rows can be moved to: the folder's
    /// slots, filled or not; the cards there are.
    fn places(&self) -> usize {
        let (Some(editing), Some(model)) = (&self.editing, &self.library.model) else {
            return 0;
        };
        match editing.page() {
            Page::Folder => model.save.view_chips().map(|v| v.folder_size()).unwrap_or(0),
            Page::Cards => model.save.view_patch_card56s().map(|v| v.count()).unwrap_or(0),
            // (Their rows don't move.)
            Page::Navicust | Page::AutoBattleData | Page::Own(_) => 0,
        }
    }

    /// Whether row `at` of the left list holds something to move or take
    /// out: a folder's slot that isn't empty, a card.
    fn holds(&self, at: usize) -> bool {
        let (Some(editing), Some(model)) = (&self.editing, &self.library.model) else {
            return false;
        };
        match editing.page() {
            Page::Folder => model
                .save
                .view_chips()
                .is_some_and(|v| v.chip(v.equipped_folder_index(), at).is_some()),
            Page::Cards => at < self.places(),
            Page::Navicust | Page::AutoBattleData | Page::Own(_) => false,
        }
    }

    /// The folder's first empty slot, if it has one.
    fn first_gap(&self) -> Option<usize> {
        let view = self.library.model.as_ref()?.save.view_chips()?;
        let folder = view.equipped_folder_index();
        (0..view.folder_size()).find(|&slot| view.chip(folder, slot).is_none())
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
        if editing.held.is_some() && self.nav.focused().is_some_and(|k| k.id == Control::EditGrid) {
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
        if to < 0 || to as usize >= self.places() {
            return true;
        }
        let to = to as usize;
        self.move_row(from, to);
        if let Some(editing) = &mut self.editing {
            editing.moving = Some(to);
        }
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
        let main = editing.page().main(self.ui.global::<Theme>().get_phone());
        if editing.held.is_some() {
            self.drop_held();
            self.nav.focus(main, 0);
            self.show_edit();
            return true;
        }
        if editing.adding && editing.page() == Page::Navicust {
            self.nav.focus(main, 0);
            self.show_edit();
            return true;
        }
        if self
            .nav
            .focused()
            .is_some_and(|k| k.id == Control::EditUsed || k.id == Control::EditSecond)
        {
            // (On a phone they are under either list.)
            let (id, row) = editing.counting.unzip();
            match self.ui.global::<Theme>().get_phone() && !editing.adding {
                true => {
                    let row = editing.dealt.iter().position(|dealt| *dealt == id);
                    self.nav.focus(Control::EditLeft, row.unwrap_or(0) as i32);
                }
                false => self.nav.focus(Control::EditRight, row.unwrap_or(0) as i32),
            }
            self.show_edit();
            return true;
        }
        let on_left = self
            .nav
            .focused()
            .is_some_and(|k| k.id == Control::EditLeft || k.id == Control::EditInstalled);
        if !on_left && editing.page() != Page::Navicust {
            let own = self.library.model.as_ref().and_then(own::of);
            let row = match (editing.page(), own) {
                (Page::Own(_), Some(own)) => own.back(&mut editing.own),
                (Page::Folder, _) => editing.filling,
                _ => 0,
            };
            self.nav.focus(Control::EditLeft, row as i32);
            self.show_edit();
            return true;
        }
        self.cancel_edit();
        true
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
        let (id, second) = match key.id {
            Control::EditRight => match editing.entries.get(key.index.max(0) as usize) {
                Some(Entry::Counted(id)) => (*id, false),
                _ => return false,
            },
            Control::EditUsed => match editing.counting {
                Some((id, _)) => (id, false),
                None => return false,
            },
            Control::EditSecond => match editing.counting {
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
    pub(super) fn typed_count(&mut self, field: Control, text: &str) {
        let Some((id, _)) = self.editing.as_ref().and_then(|e| e.counting) else {
            return;
        };
        let count = abd::parse_count(text);
        let edit = match field {
            Control::EditUsed => abd::set_used(id, count),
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
            self.nav
                .focus(Control::EditRight, self.nav.focused().map_or(0, |k| k.index));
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
        self.nav.focus(Control::EditGrid, 0);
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
        self.nav.focus(Control::EditGrid, 0);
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
        if self.nav.focused().is_none_or(|k| k.id != Control::EditGrid) {
            self.nav.focus(Control::EditGrid, 0);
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
        self.nav.focus(Page::Navicust.main(self.on_phone()), 0);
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
            if model
                .assets
                .navicust_part(held.id)
                .is_some_and(|p| can_compress(p.as_ref()))
            {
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
        self.nav.focus(Page::Navicust.main(self.on_phone()), 0);
    }

    // ---- The navi ----

    fn pick_navi(&mut self) {
        let Some(model) = &self.library.model else { return };
        if let Some(navis) = own::of(model).and_then(|own| own.navis()) {
            self.pick_one_of(navis);
            return;
        }
        // By their emblems, in the rows the game's own order has.
        // (As many as go in a row on a phone.)
        let current = model.save.view_navi().map(|n| n.navi());
        let mut ids = vec![];
        let all = model.assets.navi_order().concat();
        let order = match self.on_phone() {
            true => all.chunks(4).collect(),
            false => model.assets.navi_order().to_vec(),
        };
        let rows = order.iter().map(|row| {
            let plates = row.iter().map(|&id| {
                ids.push(id);
                NaviPlate {
                    index: ids.len() as i32 - 1,
                    on: Some(id) == current,
                    ..navi_plate(model, id)
                }
            });
            list(plates.collect())
        });
        let rows = rows.collect();
        let on = ids.iter().position(|&id| Some(id) == current).unwrap_or(0);
        let view = self.ui.global::<EditView>();
        view.set_navis(list(rows));
        view.set_choosing_navi(true);
        self.open_over(Pick::Navi(ids), Key::new(Control::PickNavi, on as i32));
    }

    /// Which of the save's files is played.
    fn pick_file(&mut self) {
        let own = self.library.model.as_ref().and_then(own::of);
        if let Some(files) = own.and_then(|own| own.files(&self.config.language)) {
            self.pick_one_of(files);
        }
    }

    /// A list opened whose rows are each an edit.
    fn pick_one_of(&mut self, choices: Choices) {
        let Choices { rows, edits, on } = choices;
        self.open_pick(Pick::Edit(edits), rows, on);
    }

    pub(super) fn picked_edit(&mut self, edit: Edit) {
        self.apply(edit);
        self.show_edit();
    }

    pub(super) fn picked_navi(&mut self, id: usize) {
        self.apply(Edit::Navi(NaviEdit::SetNavi(id)));
        self.follow_tags();
        self.show_edit();
    }

    // ---- Done ----

    /// Save: the save written, and read again. (Not one that breaks its
    /// game's rules.)
    fn save_edit(&mut self) {
        // (A part taken off the NaviCust and not put down goes back.)
        self.drop_held();
        let Some(model) = &mut self.library.model else { return };
        if !build_view::broken(model).is_empty() {
            self.show_edit();
            return;
        }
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
        self.nav.enter(
            Screen::Play,
            if self.on_phone() {
                Control::SaveChoose
            } else {
                Control::Saves
            },
        );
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
        self.nav.open(Part::Dialog, Key::new(Control::DialogCancel, 0));
        self.show_hints();
    }

    /// The hints the editor gives: what Enter does where the focus is.
    pub(super) fn edit_hints(&self, pad: bool) -> Vec<(Vec<&'static str>, String)> {
        let Some(editing) = &self.editing else { return vec![] };
        let lang = &self.config.language;
        let focus = self.nav.focused().map(|k| k.id).unwrap_or_default();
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
            let compressed = editing.held.as_ref().is_some_and(|held| held.compressed);
            hints.push((
                if pad { vec!["START"] } else { vec!["C"] },
                if compressed {
                    t!(lang, "navicust-edit-uncompress")
                } else {
                    t!(lang, "navicust-edit-compress")
                },
            ));
            hints.push((if pad { vec!["X"] } else { vec!["Del"] }, t!(lang, "hint-remove")));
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
        let acts = self.nav.focused().map(|key| self.acts(key)).unwrap_or_else(no_acts);
        // (On a button, or a field, Enter is that.)
        let does = self.nav.focused().and_then(|key| self.does(key));
        let on_row = matches!(focus, Control::EditLeft | Control::EditRight | Control::EditInstalled);
        let does = does.or_else(|| (!on_row).then(|| t!(lang, "hint-choose")));
        let remove = (if pad { vec!["X"] } else { vec!["Del"] }, t!(lang, "hint-remove"));
        match (editing.page(), focus) {
            (Page::AutoBattleData, Control::EditRight | Control::EditUsed | Control::EditSecond) => {
                hints.push((
                    if pad { vec!["◀", "▶"] } else { vec!["←", "→"] },
                    t!(lang, "hint-count"),
                ));
                if focus == Control::EditRight {
                    hints.extend(does.map(|does| (enter, does)));
                }
                hints.push((if pad { vec!["X"] } else { vec!["Del"] }, t!(lang, "hint-zero")));
            }
            (page, _) => {
                hints.extend(does.map(|does| (enter, does)));
                if acts.regular {
                    hints.push((if pad { vec!["Y"] } else { vec!["R"] }, t!(lang, "hint-regular")));
                }
                if acts.switch {
                    hints.push((if pad { vec!["Y"] } else { vec!["R"] }, t!(lang, "hint-switch")));
                }
                if acts.tag {
                    hints.push((if pad { vec!["SELECT"] } else { vec!["T"] }, t!(lang, "hint-tag")));
                }
                if acts.remove {
                    if matches!(page, Page::Folder | Page::Cards) {
                        hints.push((if pad { vec!["START"] } else { vec!["M"] }, t!(lang, "hint-reorder")));
                    }
                    hints.push(remove);
                }
            }
        }
        if editing.pages.len() > 1 {
            hints.push((if pad { vec!["L", "R"] } else { vec!["Q", "W"] }, t!(lang, "hint-tab")));
        }
        let back = match focus {
            Control::EditRight | Control::EditSearch | Control::EditSort | Control::EditUsed | Control::EditSecond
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

/// Where a row being dragged would go.
enum Landing {
    /// To a place in the left list, the rows there making room.
    Between(usize),
    /// To what a row of the left list holds: in for it, or with it.
    On(usize),
    /// Out: it is over the library.
    Out,
}

/// No row has its buttons out.
fn no_acts() -> RowActs {
    RowActs {
        row: -1,
        ..Default::default()
    }
}

/// The left list's rows, each changed where it stands: made anew, they
/// would lose the pointer that is on one of them.
fn set_left(view: &EditView, rows: Vec<EditRow>) {
    let shown: ModelRc<EditRow> = view.get_left();
    let Some(model) = shown.as_any().downcast_ref::<VecModel<EditRow>>() else {
        view.set_left(list(rows));
        return;
    };
    while model.row_count() > rows.len() {
        model.remove(model.row_count() - 1);
    }
    for (at, row) in rows.into_iter().enumerate() {
        match model.row_data(at) {
            Some(was) if was == row => {}
            Some(_) => model.set_row_data(at, row),
            None => model.push(row),
        }
    }
}

/// The row of the lists `key` is, if it is one.
fn row_of(key: &Key) -> Option<Row> {
    let at = key.index.max(0) as usize;
    match key.id {
        Control::EditLeft => Some(Row::Left(at)),
        Control::EditRight => Some(Row::Right(at)),
        _ => None,
    }
}

/// A game's own page.
fn show_lists(view: &EditView, lists: Lists) {
    set_left(view, lists.left);
    view.set_left_title(lists.left_title.into());
    view.set_left_count(lists.left_count.into());
    view.set_left_short(lists.left_short);
    view.set_counts(list(lists.counts));
    view.set_right(list(lists.right));
    view.set_right_title(lists.right_title.into());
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
            limits: folder_limits(model),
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
        issues.first().map(|issue| reason(lang, *issue))
    }
}

/// Where card `id` is in the list, if it is.
fn card_in(model: &SaveModel, id: usize) -> Option<usize> {
    let cards = model.save.view_patch_card56s()?;
    (0..cards.count()).position(|slot| cards.patch_card(slot).is_some_and(|c| c.id == id))
}

/// The MB card `id` has, if it would take the cards past theirs.
fn card_too_big(model: &SaveModel, id: usize) -> Option<u32> {
    let used = build::patch_card56_total_mb(model.save.as_ref(), model.assets.as_ref()).unwrap_or(0);
    let mb = model.assets.patch_card56(id)?.mb() as u32;
    (used + mb > build::MAX_PATCH_CARD56_MB).then_some(mb)
}

fn folder_limits(model: &SaveModel) -> FolderLimits {
    let navi = model.save.view_navi();
    navi.map(|n| n.folder_limits(&*model.assets)).unwrap_or_default()
}

fn show_folder(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, editing: &mut Editing) {
    let Some(chips) = model.save.view_chips() else { return };
    let folder = chips.equipped_folder_index();
    let size = chips.folder_size();
    let regular = chips.regular_chip_index(folder).flatten();
    let tags: Vec<usize> = editing.tags.clone();
    let limits = folder_limits(model);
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
        EditRow {
            place: (slot + 1).to_string().into(),
            icon: line.icon,
            name: line.name,
            kind: line.kind,
            regular: regular == Some(slot),
            tag: tags.contains(&slot),
            code: chip.map(|c| c.code.to_string()).unwrap_or_default().into(),
            off: line.off,
            bad: !issues.is_empty(),
            picked: editing.moving.map_or(editing.filling == slot, |moving| moving == slot),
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
    let search = editing.search.to_lowercase();
    let mut entries = chip_entries(model, editing.sort());
    entries.retain(|(_, name, _)| search.is_empty() || name.to_lowercase().contains(&search));
    let adding = Adding::to(model, editing.filling);
    let have_mb = model.assets.chips_have_mb();
    let rows: Vec<EditRow> = entries
        .iter()
        .map(|(id, _, code)| {
            let line = build_view::chip_line(lang, model, Some(*id));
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
            Sort::Used | Sort::Color => std::cmp::Ordering::Equal,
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
            view.set_can_compress(info.as_ref().is_some_and(|p| can_compress(p.as_ref())));
            view.set_compressed(held.compressed);
            view.set_ghost_plus(info.is_some_and(|p| !p.is_solid()));
        }
        None => view.set_ghost(list(vec![])),
    }
    let installed = (0..parts.count()).filter_map(|i| parts.navicust_part(i));
    let rows: Vec<EditRow> = installed.map(|part| part_row(lang, model, part.id, false)).collect();
    let count = rows.len();
    set_left(view, rows);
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

/// Whether a part has another shape to be compressed to.
fn can_compress(part: &dyn rom::NavicustPart) -> bool {
    part.compressed_bitmap()
        .is_some_and(|shape| shape != part.uncompressed_bitmap())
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
    // (And an empty row after them, where one dragged in goes at the end.)
    let gap = EditRow {
        place: (cards.count() + 1).to_string().into(),
        name: "—".into(),
        off: true,
        ..Default::default()
    };
    let registered: Vec<usize> = (0..cards.count())
        .filter_map(|s| cards.patch_card(s))
        .map(|c| c.id)
        .collect();
    set_left(view, rows.chain([gap]).collect());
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
    // (One in says so: Enter takes it out again. One that wouldn't fit is
    // greyed, and says why.)
    let rows = ids.iter().map(|(id, name, mb)| {
        let is_in = registered.contains(id);
        let too_big = !is_in && card_too_big(model, *id).is_some();
        EditRow {
            name: name.as_str().into(),
            side: format!("{mb}MB").into(),
            note: match (is_in, too_big) {
                (true, _) => t!(lang, "edit-card-installed"),
                (false, true) => t!(lang, "edit-card-needs", mb = *mb as i64),
                (false, false) => String::new(),
            }
            .into(),
            off: too_big,
            bad: too_big,
            ..Default::default()
        }
    });
    view.set_right(list(rows.collect()));
    view.set_right_title(t!(lang, "edit-cards").into());
    editing.entries = ids.into_iter().map(|(id, _, _)| Entry::Card(id)).collect();
}

/// A chip, with the code it has or would have in the folder, and how many
/// of it the folder has.
fn folder_chip_detail(lang: &LanguageIdentifier, model: &SaveModel, id: usize, code: ChipCode) -> Detail {
    let mut detail = chip_detail(lang, model, id);
    detail.code = code.to_string();
    if let Some(chips) = model.save.view_chips() {
        let folder = chips.equipped_folder_index();
        let copies = (0..chips.folder_size()).filter(|&s| chips.chip(folder, s).is_some_and(|c| c.id == id));
        detail.facts.push((t!(lang, "edit-copies"), copies.count().to_string()));
    }
    detail
}

fn card_detail(lang: &LanguageIdentifier, model: &SaveModel, id: usize) -> Detail {
    let info = model.assets.patch_card56(id);
    let name = info.as_ref().and_then(|c| c.name());
    let effects = info.as_ref().map(|c| c.effects()).unwrap_or_default();
    let effects: Vec<String> = effects.iter().filter_map(|e| e.name.clone()).collect();
    let mb = info.map(|c| (t!(lang, "folder-sort-mb"), format!("{} MB", c.mb())));
    Detail {
        name: name.unwrap_or_else(|| t!(lang, "build-patch-card-unknown", id = id as i64)),
        text: effects.join("\n"),
        facts: mb.into_iter().collect(),
        ..Default::default()
    }
}

fn part_detail(model: &SaveModel, id: usize) -> Detail {
    let info = model.assets.navicust_part(id);
    let text = info.as_ref().and_then(|p| p.description());
    Detail {
        name: info.and_then(|p| p.name()).unwrap_or_default(),
        text: text.map(|d| build_view::one_line(&d)).unwrap_or_default(),
        ..Default::default()
    }
}

fn fonts_of(model: &SaveModel) -> &'static str {
    crate::fonts::family(build_view::game_script(model))
}

fn page_name(lang: &LanguageIdentifier, page: Page) -> String {
    page.tab().title(lang)
}

/// A navi, by its emblem.
fn navi_plate(model: &SaveModel, id: usize) -> NaviPlate {
    NaviPlate {
        name: navi_name(model, id).into(),
        emblem: emblem(model, id).unwrap_or_default(),
        tint: emblem_tint(model, id),
        ..Default::default()
    }
}

/// What the page's right list can be sorted by.
fn sort_names(lang: &LanguageIdentifier, model: &SaveModel, editing: &Editing) -> Vec<String> {
    let page = editing.page();
    match page {
        Page::Own(_) => own::of(model).map(|own| own.sorts(lang)).unwrap_or_default(),
        _ => editing
            .sorts()
            .iter()
            .map(|sort| sort_name(lang, page, *sort))
            .collect(),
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
        (_, Sort::Attack) => t!(lang, "folder-sort-attack"),
        (_, Sort::Mb) => t!(lang, "folder-sort-mb"),
        (_, Sort::Element) => t!(lang, "folder-sort-element"),
        (_, Sort::Color) => t!(lang, "navicust-sort-color"),
    }
}
