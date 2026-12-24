//! Editing a save: the editor around its pages. Each tab of the save is
//! edited on its page (`tango_gamesupport_common_ui::edit`), which says what
//! its lists show and what a key, a click or a row let go does to the save.
//! The editor has the focus, the keys and the drags; the bar along the top,
//! with the tabs, the navi and the save's file; and Save and Cancel.
//!
//! The edits are the shared model's (`model::apply_edit`), made to the save
//! chosen as it is held in memory; Save writes it, Cancel reads it again.

use super::{App, Ask, Over, Pick};
use crate::build_view::{self, list};
use crate::library::STORAGE;
use crate::nav::{Direction, Key};
use crate::{games, t};
use slint::ComponentHandle;
use std::path::Path;
use tango_gamesupport_common_dataview::model::{self, Edit, SaveModel};
use tango_gamesupport_common_ui::edit::{self as pages, Do, EditKey, Editor, Hints, Keys, Landing, Page, Spot};
use tango_gamesupport_common_ui::{rules, view, Choices, EditView, EditorTab, GameUi, RowAct, RowDrag, SheetView, Tab};
use tango_gamesupport_common_ui::{NavicustView, PartyView};
use tango_library::save;
use tango_library::storage::Storage as _;
use tango_ui::{Control, Drag, FactLine, Hint, PadButton, Part, PickRow, Screen, Shell, Theme};
use tayne_battlenetwork::navicust::{cell_under, Pointer};

pub(super) struct Editing {
    /// A page for each tab of the save's that can be edited.
    pages: Vec<Box<dyn Page>>,
    page: usize,
    /// What the right list is sorted by, of what the page sorts by.
    sort: usize,
    descending: bool,
    search: String,
    /// The row the pointer is on: it shows beside the lists in place of
    /// the one the focus is on.
    hovered: Option<Key>,
    /// On a phone: what can go in it shows, in place of what is in it.
    adding: bool,
    message: String,
    changed: bool,
    /// The save's name, as it is typed over the one its file has.
    name: String,
    file_name: String,
}

impl Editing {
    fn renamed(&self) -> bool {
        self.name.trim() != self.file_name
    }

    fn tabs(&self) -> Vec<Tab> {
        self.pages.iter().map(|page| page.tab()).collect()
    }

    /// A page for each of `tabs`: those it has, kept, and new ones.
    fn follow(&mut self, model: &SaveModel, game: &dyn GameUi, tabs: Vec<Tab>) {
        if tabs == self.tabs() {
            return;
        }
        let shown = self.pages.get(self.page).map(|page| page.tab());
        let mut had = std::mem::take(&mut self.pages);
        let page = |tab| match had.iter().position(|page| page.tab() == tab) {
            Some(at) => had.swap_remove(at),
            None => pages::page(model, game, tab),
        };
        self.pages = tabs.into_iter().map(page).collect();
        self.page = self
            .pages
            .iter()
            .position(|page| Some(page.tab()) == shown)
            .unwrap_or(0);
    }
}

/// Where a row being dragged would go.
enum Drop {
    /// Out: it is over the library.
    Out,
    To(Landing),
}

impl App {
    /// Whether the save chosen can be edited at all.
    pub(super) fn can_edit(&self) -> bool {
        let Some(model) = &self.library.model else { return false };
        let own = games::of(model).is_some_and(|game| game.own().is_some());
        (model.editability.any() || own) && self.playing.is_none()
    }

    /// Edit the save chosen: the tab of it that is shown, or its folder if
    /// that tab can't be edited.
    pub(super) fn edit_save(&mut self) {
        if !self.can_edit() || self.fight.state.handoff_pending() {
            return;
        }
        let at = self.tab_at();
        let upright = self.upright();
        let Some(model) = &mut self.library.model else { return };
        let Some(tabs) = games::of(model).map(|game| game.tabs()) else {
            return;
        };
        let shown = tabs.get(at).copied();
        let tabs = pages::editable(model, tabs);
        let page_of = |tab| tabs.iter().position(|t| Some(*t) == tab);
        let page = page_of(shown).or_else(|| page_of(Some(Tab::Folder))).unwrap_or(0);
        let Some(game) = games::of(model) else { return };
        let of = |&tab: &Tab| pages::page(model, game.as_ref(), tab);
        let pages: Vec<Box<dyn Page>> = tabs.iter().map(of).collect();
        drop(game);
        let stem = model.save_path.file_stem();
        let name = stem.map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let main = pages.get(page).map_or(Control::EditLeft, |p| p.main(upright));
        self.editing = Some(Editing {
            pages,
            page,
            sort: 0,
            descending: false,
            search: String::new(),
            hovered: None,
            adding: false,
            message: String::new(),
            changed: false,
            file_name: name.clone(),
            name,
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

    /// The page shown, asked something with the editor as it is now.
    fn ask_page<T>(&self, ask: impl FnOnce(&dyn Page, &Editor) -> T) -> Option<T> {
        let (editing, model) = (self.editing.as_ref()?, self.library.model.as_ref()?);
        let game = games::of(model)?;
        let ed = Editor {
            lang: &self.config.language,
            model,
            game: game.as_ref(),
            sort: editing.sort,
            descending: editing.descending,
            search: &editing.search,
            focus: self.nav.focused().copied(),
            phone: self.on_phone(),
            upright: self.upright(),
            keys: self.nav.by_keys(),
            adding: editing.adding,
            navicust: self.ui.global(),
            folder: self.ui.global(),
            patch_cards: self.ui.global(),
            auto_battle: self.ui.global(),
            sheet: self.ui.global(),
            party: self.ui.global(),
            navi: self.ui.global(),
        };
        Some(ask(editing.pages.get(editing.page)?.as_ref(), &ed))
    }

    /// The page shown, told something: it may change what it remembers.
    fn tell_page<T>(&mut self, tell: impl FnOnce(&mut dyn Page, &Editor) -> T) -> Option<T> {
        let (focus, phone, keys) = (self.nav.focused().copied(), self.on_phone(), self.nav.by_keys());
        let upright = self.upright();
        let (editing, model) = (self.editing.as_mut()?, self.library.model.as_ref()?);
        let game = games::of(model)?;
        let ed = Editor {
            lang: &self.config.language,
            model,
            game: game.as_ref(),
            sort: editing.sort,
            descending: editing.descending,
            search: &editing.search,
            focus,
            phone,
            upright,
            keys,
            adding: editing.adding,
            navicust: self.ui.global(),
            folder: self.ui.global(),
            patch_cards: self.ui.global(),
            auto_battle: self.ui.global(),
            sheet: self.ui.global(),
            party: self.ui.global(),
            navi: self.ui.global(),
        };
        Some(tell(editing.pages.get_mut(editing.page)?.as_mut(), &ed))
    }

    /// What the page asked done, done.
    fn run(&mut self, done: Vec<Do>) {
        for step in done {
            match step {
                Do::Edit(edit) => self.apply(edit),
                Do::Focus(key) => self.nav.focus(key.id, key.index),
                Do::Say(why_not) => self.say(why_not),
                Do::Pick(choices) => self.pick_one_of(choices),
                Do::Programs(open) => self.open_programs(open),
                Do::Library(on) => self.open_library(on),
            }
        }
    }

    /// The editor, shown as the save now is.
    pub(super) fn show_edit(&mut self) {
        let lang = self.config.language.clone();
        let (phone, keys) = (self.on_phone(), self.nav.by_keys());
        let upright = self.upright();
        // (With two columns what is on a sheet is beside the page.)
        if !upright {
            self.open_programs(false);
            self.open_library(None);
        }
        let focus = self.nav.focused().copied();
        let going = self.nav.going().map(|key| key.id);
        let name_wrong = self.name_wrong();
        let can_rename = !self.loadout_held();
        let (Some(editing), Some(model)) = (&mut self.editing, &mut self.library.model) else {
            return;
        };
        // (A navi changed may have taken a page away, or brought one.)
        let Some(tabs) = games::of(model).map(|game| game.tabs()) else {
            return;
        };
        let tabs = pages::editable(model, tabs);
        let model = &*model;
        let Some(game) = games::of(model) else { return };
        editing.follow(model, game.as_ref(), tabs);
        // (Whichever of the lists the focus is in, or on its way to.)
        let adding = match going {
            _ if !phone => false,
            Some(Control::EditRight | Control::EditSearch | Control::EditSort) => true,
            Some(Control::EditLeft | Control::Programs | Control::OpenPrograms) => false,
            _ => editing.adding,
        };
        if adding != editing.adding {
            // (The row the finger was on goes with its list.)
            editing.hovered = None;
            editing.adding = adding;
        }
        let view = self.ui.global::<EditView>();
        view.set_adding(adding);
        view.set_name(editing.name.as_str().into());
        view.set_name_wrong(name_wrong.is_some());
        view.set_can_rename(can_rename);
        view.set_face(build_view::face(model).into());
        view.set_game(game.key().into());
        let broken = view::broken(model, game.as_ref());
        let tabs = editing.pages.iter().map(|page| tango_ui::Tab {
            text: page.tab().title(&lang, game.as_ref()).into(),
            enabled: true,
            flagged: broken.contains(&page.tab()),
            live: false,
        });
        view.set_tabs(list(tabs.collect()));
        view.set_tab(editing.page as i32);
        // (Any other navi is chosen on a tab of its own.)
        let navis = game.navis();
        view.set_can_navi(navis.is_some());
        view.set_navi(navis.map(|navis| navis.now()).unwrap_or_default().into());
        let files = game.files(&lang);
        view.set_can_file(files.as_ref().is_some_and(|files| files.rows.len() > 1));
        view.set_file(files.map(|files| files.now()).unwrap_or_default().into());
        view.set_changed(editing.changed || editing.renamed());
        view.set_legal(broken.is_empty() && name_wrong.is_none());
        // (Why it can't have its name stays said until it can.)
        let message = name_wrong.as_deref().unwrap_or(&editing.message);
        view.set_message(message.into());
        view.set_search(editing.search.as_str().into());
        let ed = Editor {
            lang: &lang,
            model,
            game: game.as_ref(),
            sort: editing.sort,
            descending: editing.descending,
            search: &editing.search,
            focus,
            phone,
            upright,
            keys,
            adding,
            navicust: self.ui.global(),
            folder: self.ui.global(),
            patch_cards: self.ui.global(),
            auto_battle: self.ui.global(),
            sheet: self.ui.global(),
            party: self.ui.global(),
            navi: self.ui.global(),
        };
        let Some(page) = editing.pages.get_mut(editing.page) else {
            return;
        };
        // (What is wrong on the tab shown; or that something is on another.)
        let mut problems = rules::on_tab(&lang, model, game.as_ref(), page.tab());
        if problems.is_empty() && !broken.is_empty() {
            problems.push(t!(&lang, "edit-not-legal"));
        }
        view.set_problems(problems.join("\n").into());
        let sorts = page.sorts(&ed);
        view.set_sort(sorts.get(ed.sort).cloned().unwrap_or_default().into());
        view.set_drags(false);
        page.show(&ed, &view);
        drop(game);
        self.show_detail();
    }

    /// The focus moved: what the page keeps by it follows.
    pub(super) fn edit_focus_moved(&mut self) {
        let Some(at) = self.nav.focused().copied() else { return };
        if self.tell_page(|page, ed| page.focused(ed, at)) == Some(true) {
            self.show_edit();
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
        let view = self.ui.global::<EditView>();
        let pointed = self.editing.as_ref().and_then(|editing| editing.hovered);
        let shown = self.ask_page(|page, ed| {
            let at = page.shown(ed.focus, pointed);
            page.aside(ed, at, &view);
            let acts = at.map_or_else(pages::no_acts, |at| page.acts(ed, at));
            let does = at.and_then(|at| page.does(ed, at));
            (acts, does, at.and_then(|at| page.detail(ed, at)))
        });
        let Some((acts, does, detail)) = shown else { return };
        view.set_acts(acts);
        view.set_does(does.unwrap_or_default().into());
        let detail = detail.unwrap_or_default();
        view.set_detail_name(detail.name.into());
        view.set_detail_code(detail.code.into());
        view.set_detail_text(detail.text.into());
        view.set_detail_wrong(detail.wrong.join("\n").into());
        view.set_detail_image(detail.image);
        let facts = detail.facts.into_iter().map(|(label, value)| FactLine {
            label: label.into(),
            value: value.into(),
        });
        view.set_detail_facts(list(facts.collect()));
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
                self.say(String::new());
                if let Some(edit) = self.tell_page(|page, ed| page.clear(ed)).flatten() {
                    self.apply(edit);
                }
            }
            Control::EditClose => {
                self.edit_back();
            }
            Control::ProgramsClose => self.open_programs(false),
            Control::LibClose | Control::SheetClose => self.open_library(None),
            Control::LibSort => {
                self.pick_sort();
                return;
            }
            Control::LibDirection => {
                if let Some(editing) = &mut self.editing {
                    editing.descending = !editing.descending;
                }
            }
            // (On a phone a tap says what it is: what can be done with it is
            // under the list.)
            Control::EditLeft | Control::EditRight if self.on_phone() && !self.nav.by_keys() => {}
            // (A phone's: it shows what can go in.)
            Control::EditAdd => {
                self.enter_on(Key::new(id, at as i32));
                self.nav.focus(Control::EditRight, 0);
            }
            _ => self.enter_on(Key::new(id, at as i32)),
        }
        self.show_edit();
    }

    /// Enter on `at`, or a click, as the page takes it.
    fn enter_on(&mut self, at: Key) {
        self.say(String::new());
        let done = self.tell_page(|page, ed| page.activate(ed, at));
        self.run(done.unwrap_or_default());
    }

    fn edit_page(&mut self, at: usize) {
        let Some(editing) = &self.editing else { return };
        if at >= editing.pages.len() || at == editing.page {
            return;
        }
        let back = self.tell_page(|page, _| page.leave()).unwrap_or_default();
        for edit in back {
            self.apply(edit);
        }
        self.open_programs(false);
        self.open_library(None);
        let upright = self.upright();
        // (Chosen in the bar, the tabs keep the focus: Down goes into the page.)
        let in_bar = self.nav.focused().is_some_and(|key| key.id == Control::EditTab);
        let Some(editing) = &mut self.editing else { return };
        editing.page = at;
        editing.sort = 0;
        editing.descending = false;
        editing.search.clear();
        editing.message.clear();
        let main = editing.pages[at].main(upright);
        match in_bar {
            true => self.nav.focus(Control::EditTab, at as i32),
            false => self.nav.focus(main, 0),
        }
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

    /// One of the editor's keys.
    pub(super) fn edit_key(&mut self, key: EditKey) {
        // (What was said was about the edit before.)
        self.say(String::new());
        if key == EditKey::Sort {
            let sorts = self.ask_page(|page, ed| page.sorts(ed).len()).unwrap_or(0);
            let Some(editing) = &self.editing else { return };
            self.sort_by((editing.sort + 1) % sorts.max(1));
        } else {
            let Some(done) = self.tell_page(|page, ed| page.key(ed, key)).flatten() else {
                return;
            };
            self.run(done);
        }
        self.show_edit();
    }

    /// The library sorted by the page's sort at `sort`, the way it begins.
    fn sort_by(&mut self, sort: usize) {
        let descending = self.ask_page(|page, _| page.descends(sort)).unwrap_or(false);
        let Some(editing) = &mut self.editing else { return };
        editing.sort = sort;
        editing.descending = descending;
    }

    fn pick_sort(&mut self) {
        let Some((sorts, on)) = self.ask_page(|page, ed| (page.sorts(ed), ed.sort)) else {
            return;
        };
        let rows = sorts.into_iter().map(|name| PickRow {
            text: name.into(),
            enabled: true,
            ..Default::default()
        });
        self.open_pick(Pick::Sort, rows.collect(), on);
    }

    pub(super) fn picked_sort(&mut self, sort: usize) {
        self.sort_by(sort);
        self.show_edit();
        self.nav.list_to_top(&self.ui, Control::LibRows);
    }

    /// A row's button clicked: its key, on that row.
    pub(super) fn act_on_row(&mut self, id: Control, index: i32, act: RowAct) {
        let did = self.nav.pointed(id, index);
        self.did(did);
        self.edit_key(match act {
            RowAct::Enter => {
                self.enter_on(Key::new(id, index));
                self.show_edit();
                return;
            }
            RowAct::Regular | RowAct::Switch => EditKey::Regular,
            RowAct::Tag => EditKey::Tag,
            RowAct::Remove => EditKey::Remove,
        });
    }

    /// Where row `from` of list `id`, being dragged, would go, let go at
    /// `at` in the window.
    fn landing(&self, id: Control, from: usize, at: (f32, f32)) -> Option<Drop> {
        // (`Nav` places what is on the screen in what no notch or bar is
        // over. Read here: compiled in a library of its own, `RowDrag` would
        // take what only the app sets for a constant.)
        let nav = self.ui.global::<tango_ui::Nav>();
        let at = (at.0 - nav.get_safe_left(), at.1 - nav.get_safe_top() + nav.get_lift());
        let onto = {
            let main = self.ask_page(|page, ed| page.main(ed.upright))?;
            let registry = self.nav.registry();
            let registry = registry.borrow();
            let (held, library, search) = match id {
                Control::Slot | Control::Slots | Control::Card | Control::LibRows => {
                    (main, Control::LibRows, Control::LibSearch)
                }
                _ => (Control::EditLeft, Control::EditRight, Control::EditSearch),
            };
            if id != library && (registry.over(library, at) || registry.over(search, at)) {
                return Some(Drop::Out);
            }
            registry.row_under(held, at)?
        };
        let from = Key::new(id, from as i32);
        self.ask_page(|page, ed| page.lands(ed, from, onto))
            .flatten()
            .map(Drop::To)
    }

    /// A row being dragged is at `at`: where it would go is shown.
    pub(super) fn row_over(&mut self, id: Control, from: usize, at: (f32, f32)) {
        // (Said again by the page, if it can't go in where it is now.)
        self.ui.global::<PartyView>().set_drag_why(Default::default());
        let landing = self.landing(id, from, at);
        let (to, opens) = match landing {
            Some(Drop::To(Landing::Between(to))) => (to as i32, true),
            Some(Drop::To(Landing::On(to))) => (to as i32, false),
            Some(Drop::Out) | None => (-1, false),
        };
        let removing = matches!(landing, Some(Drop::Out));
        if matches!(id, Control::Slot | Control::Slots | Control::Card | Control::LibRows) {
            let into = self.ask_page(|page, ed| page.main(ed.upright));
            let drag = self.ui.global::<Drag>();
            drag.set_to(to);
            drag.set_swap(!opens);
            drag.set_removing(removing);
            drag.set_into(into.unwrap_or_default());
            return;
        }
        let drag = self.ui.global::<RowDrag>();
        drag.set_to(to);
        drag.set_opens(opens);
        drag.set_removing(removing);
    }

    /// A row dragged is let go at `at`.
    pub(super) fn row_dropped(&mut self, id: Control, from: usize, at: (f32, f32)) {
        let Some(landing) = self.landing(id, from, at) else {
            return;
        };
        self.say(String::new());
        match landing {
            Drop::Out => self.act_on_row(id, from as i32, RowAct::Remove),
            Drop::To(to) => {
                let from = Key::new(id, from as i32);
                let done = self.tell_page(|page, ed| page.dropped(ed, from, to));
                self.run(done.unwrap_or_default());
            }
        }
        if let Some(editing) = &mut self.editing {
            // (The pointer is on what is there now.)
            editing.hovered = None;
        }
        self.show_edit();
    }

    /// A way, as the page takes it first. Whether it was the page's.
    pub(super) fn edit_go(&mut self, dir: Direction) -> bool {
        let Some(done) = self.tell_page(|page, ed| page.go(ed, dir)).flatten() else {
            return false;
        };
        self.run(done);
        self.show_edit();
        true
    }

    /// Esc in the editor: what the page holds put down, or the focus back
    /// where the page begins; there, the editing left. Whether it was the
    /// editor's.
    pub(super) fn edit_back(&mut self) -> bool {
        if self.editing.is_none() {
            return false;
        }
        if self.sheet() == EditorTab::Navicust {
            self.open_programs(false);
            return true;
        }
        if self.library_open() {
            self.open_library(None);
            return true;
        }
        if let Some(done) = self.tell_page(|page, ed| page.escape(ed)).flatten() {
            self.run(done);
            self.show_edit();
            return true;
        }
        if let Some(home) = self.tell_page(|page, ed| page.home(ed)).flatten() {
            self.nav.focus(home.id, home.index);
            self.show_edit();
            return true;
        }
        self.cancel_edit();
        true
    }

    /// A field of the page's, typed in.
    pub(super) fn edit_typed(&mut self, field: Control, text: &str) {
        let done = self.tell_page(|page, ed| page.typed(ed, field, text));
        self.run(done.unwrap_or_default());
        self.show_edit();
    }

    /// Whether the window is a phone's with one column.
    fn upright(&self) -> bool {
        self.on_phone() && !self.ui.global::<Theme>().get_split()
    }

    /// The NaviCust's programs opened on their sheet, or shut.
    fn open_programs(&mut self, open: bool) {
        if (self.sheet() == EditorTab::Navicust) == open {
            return;
        }
        self.show_sheet(if open { EditorTab::Navicust } else { EditorTab::None });
        match open {
            true => self.nav.open(Part::Programs, Key::new(Control::Programs, 0)),
            false => self.nav.close(Part::Programs),
        }
        self.show_hints();
    }

    /// The page whose sheet is open.
    fn sheet(&self) -> EditorTab {
        self.ui.global::<SheetView>().get_open()
    }

    fn show_sheet(&self, of: EditorTab) {
        self.ui.global::<SheetView>().set_open(of);
    }

    fn library_open(&self) -> bool {
        !matches!(self.sheet(), EditorTab::None | EditorTab::Navicust)
    }

    /// The library opened on its sheet, the focus on `on`; or shut.
    fn open_library(&mut self, on: Option<Key>) {
        if self.library_open() == on.is_some() {
            return;
        }
        self.show_sheet(match on {
            Some(_) => self.ui.global::<EditView>().get_page(),
            None => EditorTab::None,
        });
        match on {
            Some(on) => self.nav.open(Part::Library, on),
            None => self.nav.close(Part::Library),
        }
        self.show_hints();
    }

    /// What the pointer did on the NaviCust's page, as its markup tells it.
    pub(super) fn navicust_pointer(&mut self, kind: i32, value: i32) {
        let Some(did) = Pointer::of(kind, value) else { return };
        let spot = did.place().map(|at| self.spot(at)).unwrap_or_default();
        if !matches!(did, Pointer::Over(_) | Pointer::Wheel(_)) {
            self.say(String::new());
        }
        let done = self.tell_page(|page, ed| page.pointer(ed, did, spot));
        let Some(done) = done.flatten() else { return };
        self.run(done);
        self.show_edit();
        self.show_hints();
    }

    /// Where a point of the window is on the NaviCust's page.
    fn spot(&self, (x, y): (f32, f32)) -> Spot {
        // (`Nav` places what is on the screen in what no notch or bar is
        // over, as in `landing`.)
        let nav = self.ui.global::<tango_ui::Nav>();
        let at = (x - nav.get_safe_left(), y - nav.get_safe_top() + nav.get_lift());
        let columns = self.ui.global::<NavicustView>().get_columns();
        let registry = self.nav.registry();
        let registry = registry.borrow();
        Spot {
            cell: cell_under(at, columns, |cell| registry.rect(&Key::new(Control::Cell, cell))),
            on_list: registry.over(Control::Programs, at),
        }
    }

    /// Something of a row of the page's clicked: a color of a program's.
    pub(super) fn edit_chose(&mut self, id: Control, row: usize, what: i32) {
        let done = self.tell_page(|page, ed| page.chose(ed, id, row, what));
        self.run(done.unwrap_or_default());
        self.show_edit();
        self.show_hints();
    }

    // ---- The navi ----

    /// What a game's own navis are picked from.
    fn pick_navi(&mut self) {
        let game = self.library.model.as_ref().and_then(games::of);
        if let Some(navis) = game.and_then(|game| game.navis()) {
            self.pick_one_of(navis);
        }
    }

    /// Which of the save's files is played.
    fn pick_file(&mut self) {
        let game = self.library.model.as_ref().and_then(games::of);
        if let Some(files) = game.and_then(|game| game.files(&self.config.language)) {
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

    // ---- Done ----

    /// Save: the save written, and read again. (Not one that breaks its
    /// game's rules.)
    fn save_edit(&mut self) {
        // (A part taken off the NaviCust and not put down goes back.)
        let back = self.tell_page(|page, _| page.put_back()).unwrap_or_default();
        for edit in back {
            self.apply(edit);
        }
        let named = self.name_wrong().is_none();
        let Some(model) = &mut self.library.model else { return };
        if !named || !build_view::broken(model).is_empty() {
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
        if let Err(e) = self.rename_edited(&path) {
            log::error!("the save wasn't renamed: {e}");
            // (What was changed in it is saved.)
            if let Some(editing) = &mut self.editing {
                editing.changed = false;
            }
            self.say(self.explain(&e));
            self.show_edit();
            return;
        }
        let Some(model) = &self.library.model else { return };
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

    /// The save's file given the name typed for it, if it is another.
    fn rename_edited(&mut self, path: &Path) -> Result<(), save::Error> {
        let Some(name) = self.editing.as_ref().filter(|e| e.renamed()).map(|e| e.name.trim()) else {
            return Ok(());
        };
        let path = save::rename(&STORAGE, path, name)?;
        log::info!("renamed the save: {}", path.display());
        if let Some(model) = &mut self.library.model {
            model.save_path = path.clone();
        }
        self.library.selection.follow_save_file(path);
        self.library.selection.persist(&mut self.config.library);
        self.config.save(&STORAGE);
        Ok(())
    }

    /// Why the save can't have the name typed for it.
    fn name_wrong(&self) -> Option<String> {
        let editing = self.editing.as_ref().filter(|e| e.renamed())?;
        let path = &self.library.model.as_ref()?.save_path;
        let wrong = save::renamed(&STORAGE, path, editing.name.trim()).err()?;
        Some(self.explain(&wrong))
    }

    /// The save's name, typed: its file has it once the save is saved.
    pub(super) fn name_edited_save(&mut self, text: String) {
        if let Some(editing) = &mut self.editing {
            editing.name = text;
            editing.message.clear();
        }
        self.show_edit();
    }

    /// Cancel: what was changed asked about, then forgotten.
    pub(super) fn cancel_edit(&mut self) {
        let changed = self.editing.as_ref().is_some_and(|e| e.changed || e.renamed());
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
        self.open_programs(false);
        self.open_library(None);
        self.ui.global::<NavicustView>().set_holding(false);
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

    /// The hints the editor gives: the page's for where the focus is, and
    /// the editor's own around them.
    pub(super) fn edit_hints(&self) -> Vec<Hint> {
        let Some(editing) = &self.editing else { return vec![] };
        let lang = &self.config.language;
        let Some((hints, main)) = self.ask_page(|page, ed| (page.hints(ed), page.main(ed.upright))) else {
            return vec![];
        };
        let named = |hints: Vec<(Keys, String)>| hints.into_iter().map(|(keys, text)| hint(keys, text));
        let row = match hints {
            Hints::Only(hints) => return named(hints).collect(),
            Hints::Row(row) => row,
        };
        let mut hints = vec![hint(Keys::Arrows, t!(lang, "hint-move"))];
        hints.extend(named(row));
        if editing.pages.len() > 1 {
            hints.push(Hint {
                key: "Q".into(),
                key2: "W".into(),
                pad: PadButton::Shoulders,
                text: t!(lang, "hint-tab").into(),
                ..Default::default()
            });
        }
        // (Away from where the page begins, Esc goes back there.)
        let focus = self.nav.focused().map(|k| k.id).unwrap_or_default();
        let back = match focus {
            _ if focus.part() == Some(Part::Library) => t!(lang, "hint-back"),
            Control::EditRight | Control::EditSearch | Control::EditSort if main == Control::EditLeft => {
                t!(lang, "hint-back")
            }
            _ => t!(lang, "save-edit-cancel"),
        };
        hints.push(hint(Keys::Back, back));
        hints
    }

    /// The library's search, typed.
    pub(super) fn search_edit(&mut self, text: String) {
        if let Some(editing) = &mut self.editing {
            editing.search = text;
        }
        self.show_edit();
        // (What is found, from its top.)
        self.nav.list_to_top(&self.ui, Control::LibRows);
    }
}

/// The hint that `keys` do `text`, on a keyboard and on a pad.
fn hint(keys: Keys, text: String) -> Hint {
    let (key, pad) = match keys {
        Keys::Arrows => ("↑↓←→", PadButton::Move),
        Keys::UpDown => ("↑↓", PadButton::Move),
        Keys::LeftRight => ("←→", PadButton::Move),
        Keys::Enter => ("Enter", PadButton::South),
        Keys::Back => ("Esc", PadButton::East),
        Keys::Edit(EditKey::Regular) => ("R", PadButton::North),
        Keys::Edit(EditKey::Tag) => ("T", PadButton::Select),
        Keys::Edit(EditKey::Move) => ("M", PadButton::Start),
        Keys::Edit(EditKey::Compress) => ("C", PadButton::Start),
        // (A pad has no button for it.)
        Keys::Edit(EditKey::Sort) => ("S", PadButton::None),
        Keys::Edit(EditKey::Remove) => ("Del", PadButton::West),
    };
    Hint {
        key: key.into(),
        pad,
        text: text.into(),
        ..Default::default()
    }
}
