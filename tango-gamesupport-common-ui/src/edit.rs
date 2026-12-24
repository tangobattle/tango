//! The editor's pages: a [`Page`] for each tab of a save that can be
//! edited. The editor is the app's: the focus, the keys, the bar along the
//! top, the save's writing. A page has the rest: what its lists show, what
//! a row is, what a key or a click or a row let go does to the save.
//!
//! Each tab games share has its page beside its view; a game's own tab is
//! edited on the two lists its [`OwnLists`](crate::OwnLists) fills
//! ([`OwnPage`]).

use crate::rows::{emblem, emblem_tint, list, navi_name};
use crate::{auto_battle_data, cards, folder, navicust, party};
use crate::{AutoBattleView, FolderView, NavicustView, PartyView, PatchCardsView};
use crate::{Choices, Detail, EditPage, EditRow, EditView, GameUi, Lists, NaviPlate, Row, RowActs};
use crate::{State, Tab, Then};
use slint::{Model as _, ModelRc, VecModel};
use tango_gamesupport_common_dataview::model::{self, Edit, SaveModel};
use tango_i18n::t;
use tango_ui::{Control, Direction, Key};
use tayne_battlenetwork::navicust::{Cell, Pointer};
use unic_langid::LanguageIdentifier;

/// A key of the editor's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKey {
    /// R: Regular, or a part turned.
    Regular,
    /// T: Tag.
    Tag,
    /// M: picked up to be moved, or put down.
    Move,
    /// C: a part compressed, or not.
    Compress,
    /// S: the library sorted the next way.
    Sort,
    /// Delete: taken out.
    Remove,
}

/// The editor around a page, as the page is asked something: the save, its
/// game's UI, and how the editor is being used.
pub struct Editor<'a> {
    pub lang: &'a LanguageIdentifier,
    pub model: &'a SaveModel,
    pub game: &'a dyn GameUi,
    /// What the right list is sorted by: a place in [`Page::sorts`].
    pub sort: usize,
    pub descending: bool,
    /// What the right list is searched for.
    pub search: &'a str,
    /// Where the focus is.
    pub focus: Option<Key>,
    /// A phone's: there is room for one list at a time.
    pub phone: bool,
    /// And one column of it: a page's list is on a sheet over it.
    pub upright: bool,
    /// The keys move the focus. (The pointer puts it where it goes.)
    pub keys: bool,
    /// On a phone, the list of what can go in is the one showing.
    pub adding: bool,
    /// What the NaviCust's page shows.
    pub navicust: NavicustView<'a>,
    /// And the folder's.
    pub folder: FolderView<'a>,
    /// And the patch cards'.
    pub patch_cards: PatchCardsView<'a>,
    /// And the auto battle data's.
    pub auto_battle: AutoBattleView<'a>,
    /// The party's page.
    pub party: PartyView<'a>,
}

impl Editor<'_> {
    /// Whether the focus is on control `id`.
    pub fn on(&self, id: Control) -> bool {
        self.focus.is_some_and(|key| key.id == id)
    }
}

/// What a page asks of the editor, after a key or a click: done in order.
pub enum Do {
    Edit(Edit),
    /// The focus put on a row of a control.
    Focus(Key),
    /// Why something wasn't done, said under the lists.
    Say(String),
    /// A list opened, whose rows are each an edit.
    Pick(Choices),
    /// The NaviCust's programs opened, on their sheet, or shut.
    Programs(bool),
    /// The library of what can go in a list opened, on its sheet, the focus
    /// on one of its controls; or shut.
    Library(Option<Key>),
}

/// Where the pointer is on the NaviCust's page.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spot {
    /// The cell of the board under it.
    pub cell: Option<Cell>,
    /// It is over the programs.
    pub on_list: bool,
}

/// Where a row being dragged would go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landing {
    /// To a place in the left list, the rows there making room.
    Between(usize),
    /// To what a row of the left list holds: in for it, or with it.
    On(usize),
}

/// The keys a hint names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keys {
    /// All four ways.
    Arrows,
    UpDown,
    LeftRight,
    Enter,
    Back,
    Edit(EditKey),
}

/// The hints a page gives, for where the focus is.
pub enum Hints {
    /// What the row does: the editor's own go around them.
    Row(Vec<(Keys, String)>),
    /// The page's alone, while it holds something.
    Only(Vec<(Keys, String)>),
}

/// A tab of a save's, edited. The editor makes one for each tab when it
/// opens and asks it things with the save as it is then: what the page
/// remembers between is its own.
pub trait Page {
    /// The tab it edits.
    fn tab(&self) -> Tab;

    /// Where the focus begins on it, and goes back to (`upright`: with one
    /// column).
    fn main(&self, _upright: bool) -> Control {
        Control::EditLeft
    }

    /// What the right list can be sorted by, the first to begin with.
    fn sorts(&self, ed: &Editor) -> Vec<String>;

    /// Whether it is sorted down, to begin with, by the sort at `sort`.
    fn descends(&self, _sort: usize) -> bool {
        false
    }

    /// The page, as the save now is: what it has of the editor's view.
    fn show(&mut self, ed: &Editor, view: &EditView);

    /// The focus came onto `at`. Whether the page is shown again for it.
    fn focused(&mut self, _ed: &Editor, _at: Key) -> bool {
        false
    }

    /// Whose detail shows: the row the pointer is on, or the focus.
    fn shown(&self, focus: Option<Key>, pointed: Option<Key>) -> Option<Key> {
        pointed.or(focus)
    }

    /// What `at` is, beside the lists.
    fn detail(&self, ed: &Editor, at: Key) -> Option<Detail>;

    /// What else is beside the lists, for the focus, and for the row shown.
    fn aside(&self, _ed: &Editor, _shown: Option<Key>, _view: &EditView) {}

    /// What can be done with row `at`, which has its buttons out.
    fn acts(&self, _ed: &Editor, _at: Key) -> RowActs {
        no_acts()
    }

    /// What Enter does on `at`, in a word; nothing, if it does nothing.
    fn does(&self, _ed: &Editor, _at: Key) -> Option<String> {
        None
    }

    /// The hints for the focus.
    fn hints(&self, ed: &Editor) -> Hints {
        Hints::Row(row_hints(self, ed))
    }

    /// Whether M moves the left list's rows.
    fn reorders(&self) -> bool {
        false
    }

    /// Enter on `at`, or a click.
    fn activate(&mut self, _ed: &Editor, _at: Key) -> Vec<Do> {
        vec![]
    }

    /// One of the editor's keys; nothing, if it isn't the page's.
    fn key(&mut self, _ed: &Editor, _key: EditKey) -> Option<Vec<Do>> {
        None
    }

    /// A way, before the focus goes that way; nothing, if it goes.
    fn go(&mut self, _ed: &Editor, _dir: Direction) -> Option<Vec<Do>> {
        None
    }

    /// Esc, before the focus goes [`Page::home`]: nothing, if it goes.
    fn escape(&mut self, _ed: &Editor) -> Option<Vec<Do>> {
        None
    }

    /// Where Esc takes the focus from where it is; nothing, if Esc leaves
    /// the editor.
    fn home(&mut self, ed: &Editor) -> Option<Key> {
        (!ed.on(Control::EditLeft)).then(|| Key::new(Control::EditLeft, 0))
    }

    /// Whether its rows are dragged.
    fn drags(&self) -> bool {
        false
    }

    /// Where row `from`, dragged onto row `onto` of the left list, would go.
    fn lands(&self, _ed: &Editor, _from: Key, _onto: usize) -> Option<Landing> {
        None
    }

    /// Row `from` let go where [`Page::lands`] says.
    fn dropped(&mut self, _ed: &Editor, _from: Key, _to: Landing) -> Vec<Do> {
        vec![]
    }

    /// The button that empties the tab.
    fn clear(&mut self, ed: &Editor) -> Option<Edit>;

    /// What the page holds, put back: the save is about to be written.
    fn put_back(&mut self) -> Vec<Edit> {
        vec![]
    }

    /// Another page is turned to: what the page holds is put back, and
    /// where it was is forgotten.
    fn leave(&mut self) -> Vec<Edit> {
        self.put_back()
    }

    /// A field of the page's, typed in.
    fn typed(&mut self, _ed: &Editor, _field: Control, _text: &str) -> Vec<Do> {
        vec![]
    }

    /// What the pointer did on the NaviCust's page, and where; nothing, if
    /// nothing changed.
    fn pointer(&mut self, _ed: &Editor, _did: Pointer, _spot: Spot) -> Option<Vec<Do>> {
        None
    }

    /// Something of row `row` clicked (`id`): `what` of it was chosen.
    fn chose(&mut self, _ed: &Editor, _id: Control, _row: usize, _what: i32) -> Vec<Do> {
        vec![]
    }
}

/// Of `tabs`, those `model`'s save can be edited on.
pub fn editable(model: &mut SaveModel, tabs: Vec<Tab>) -> Vec<Tab> {
    let can = model::probe_editability(model.save.as_mut());
    let editable = |tab: &Tab| match tab {
        Tab::Navicust => can.navicust,
        Tab::Folder => can.folder,
        Tab::PatchCards => can.patch_cards,
        Tab::AutoBattleData => can.auto_battle_data,
        Tab::Own => true,
    };
    tabs.into_iter().filter(editable).collect()
}

/// The page `tab` is edited on.
pub fn page(model: &SaveModel, game: &dyn GameUi, tab: Tab) -> Box<dyn Page> {
    match tab {
        Tab::Navicust => Box::<navicust::edit::NavicustPage>::default(),
        Tab::Folder => Box::new(folder::edit::FolderPage::new(model)),
        Tab::PatchCards => Box::new(cards::edit::CardsPage::new(tab)),
        Tab::AutoBattleData => Box::<auto_battle_data::edit::CountsPage>::default(),
        Tab::Own if game.cards().is_some() => Box::new(cards::edit::CardsPage::new(tab)),
        Tab::Own if game.party().is_some() => Box::<party::PartyPage>::default(),
        Tab::Own => Box::<OwnPage>::default(),
    }
}

/// No row has its buttons out.
pub fn no_acts() -> RowActs {
    RowActs {
        row: -1,
        ..Default::default()
    }
}

/// The buttons of row `at`, with none of them on.
pub(crate) fn acts_of(at: Key) -> RowActs {
    RowActs {
        nav: at.id,
        row: at.index,
        ..no_acts()
    }
}

/// What the row the focus is on does: Enter, and the keys of its buttons.
pub fn row_hints<P: Page + ?Sized>(page: &P, ed: &Editor) -> Vec<(Keys, String)> {
    let lang = ed.lang;
    let acts = ed.focus.map(|at| page.acts(ed, at)).unwrap_or_else(no_acts);
    // (On a button, or a field, Enter is that.)
    let does = ed.focus.and_then(|at| page.does(ed, at));
    let rows = [
        Control::EditLeft,
        Control::EditRight,
        Control::Slot,
        Control::Card,
        Control::Slots,
        Control::PlacesPlace,
        Control::LibRows,
    ];
    let on_row = rows.into_iter().any(|id| ed.on(id));
    let does = does.or_else(|| (!on_row).then(|| t!(lang, "hint-choose")));
    let mut out: Vec<(Keys, String)> = does.map(|does| (Keys::Enter, does)).into_iter().collect();
    if acts.regular {
        out.push((Keys::Edit(EditKey::Regular), t!(lang, "hint-regular")));
    }
    if acts.switch {
        out.push((Keys::Edit(EditKey::Regular), t!(lang, "hint-switch")));
    }
    if acts.tag {
        out.push((Keys::Edit(EditKey::Tag), t!(lang, "hint-tag")));
    }
    if acts.remove {
        if page.reorders() {
            out.push((Keys::Edit(EditKey::Move), t!(lang, "hint-reorder")));
        }
        out.push((Keys::Edit(EditKey::Remove), t!(lang, "hint-remove")));
    }
    out
}

/// The left list's rows, each changed where it stands: made anew, they
/// would lose the pointer that is on one of them.
pub(crate) fn set_left(view: &EditView, rows: Vec<EditRow>) {
    if let Some(rows) = refresh(view.get_left(), rows) {
        view.set_left(rows);
    }
}

/// The rows a list shows, each changed where it stands; or, for a list that
/// has none yet, its first.
pub(crate) fn refresh<T: Clone + PartialEq + 'static>(shown: ModelRc<T>, rows: Vec<T>) -> Option<ModelRc<T>> {
    let Some(model) = shown.as_any().downcast_ref::<VecModel<T>>() else {
        return Some(list(rows));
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
    None
}

/// The two lists, and what is said over them.
fn show_lists(view: &EditView, lists: Lists) {
    set_left(view, lists.left);
    view.set_left_title(lists.left_title.into());
    view.set_left_count(lists.left_count.into());
    view.set_left_short(lists.left_short);
    view.set_counts(list(lists.counts));
    view.set_right(list(lists.right));
    view.set_right_title(lists.right_title.into());
}

/// What the right list is searched for, as names are matched with it.
pub(crate) fn matches(search: &str) -> impl Fn(&str) -> bool {
    let search = search.to_lowercase();
    move |name| search.is_empty() || name.to_lowercase().contains(&search)
}

// ---- A game's own tab ----

/// The page of the tab a game alone has, on the lists its
/// [`OwnLists`](crate::OwnLists) fills.
#[derive(Default)]
pub struct OwnPage {
    state: State,
}

/// The row of the lists `at` is, if it is one.
fn row_of(at: Key) -> Option<Row> {
    match at.id {
        Control::EditLeft => Some(Row::Left(at.row())),
        Control::EditRight => Some(Row::Right(at.row())),
        _ => None,
    }
}

/// What the game's own tab said to do, done.
fn then(ed: &Editor, then: Then) -> Vec<Do> {
    match then {
        Then::Nothing => vec![],
        Then::Right(row) if ed.keys || ed.phone => vec![Do::Focus(Key::new(Control::EditRight, row as i32))],
        // (The pointer goes there by itself.)
        Then::Right(_) => vec![],
        Then::Edit(edits, to) => {
            let to = to.map(|row| Do::Focus(Key::new(Control::EditLeft, row as i32)));
            edits.into_iter().map(Do::Edit).chain(to).collect()
        }
        Then::Say(why_not) => vec![Do::Say(why_not)],
        Then::Pick(choices) => vec![Do::Pick(choices)],
    }
}

impl Page for OwnPage {
    fn tab(&self) -> Tab {
        Tab::Own
    }

    fn sorts(&self, ed: &Editor) -> Vec<String> {
        ed.game.own_lists().map(|own| own.sorts(ed.lang)).unwrap_or_default()
    }

    fn show(&mut self, ed: &Editor, view: &EditView) {
        let Some(own) = ed.game.own_lists() else { return };
        view.set_page(match own.drawn() {
            true => EditPage::Own,
            false => EditPage::Lists,
        });
        view.set_drags(true);
        show_lists(view, own.lists(ed.lang, ed.sort, ed.search, &mut self.state));
    }

    /// (The slot what is chosen goes in follows the focus.)
    fn focused(&mut self, ed: &Editor, at: Key) -> bool {
        if at.id != Control::EditLeft {
            return false;
        }
        let slot = ed.game.own_lists().and_then(|own| own.slot_at(at.row()));
        let moved = slot.is_some() && slot != self.state.slot;
        if moved {
            self.state.slot = slot;
        }
        moved
    }

    fn detail(&self, ed: &Editor, at: Key) -> Option<Detail> {
        Some(ed.game.own_lists()?.detail(ed.lang, row_of(at)?, &self.state))
    }

    fn acts(&self, ed: &Editor, at: Key) -> RowActs {
        let Some(own) = ed.game.own_lists().filter(|_| at.id == Control::EditLeft) else {
            return no_acts();
        };
        RowActs {
            remove: own.remove(at.row()).is_some(),
            ..acts_of(at)
        }
    }

    fn does(&self, ed: &Editor, at: Key) -> Option<String> {
        Some(ed.game.own_lists()?.enter_hint(ed.lang, row_of(at)?, &self.state))
    }

    fn activate(&mut self, ed: &Editor, at: Key) -> Vec<Do> {
        let (Some(own), Some(row)) = (ed.game.own_lists(), row_of(at)) else {
            return vec![];
        };
        then(ed, own.enter(ed.lang, row, &mut self.state))
    }

    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        let at = ed.focus.filter(|at| at.id == Control::EditLeft)?.row();
        let own = ed.game.own_lists()?;
        let edit = match key {
            EditKey::Remove => own.remove(at),
            _ => return None,
        };
        Some(edit.map(Do::Edit).into_iter().collect())
    }

    fn home(&mut self, ed: &Editor) -> Option<Key> {
        if ed.on(Control::EditLeft) {
            return None;
        }
        let row = ed.game.own_lists().map_or(0, |own| own.back(&mut self.state));
        Some(Key::new(Control::EditLeft, row as i32))
    }

    fn drags(&self) -> bool {
        true
    }

    fn lands(&self, ed: &Editor, from: Key, onto: usize) -> Option<Landing> {
        let row = row_of(from)?;
        ed.game.own_lists()?.lands(row, onto, &self.state).map(Landing::On)
    }

    fn dropped(&mut self, ed: &Editor, from: Key, to: Landing) -> Vec<Do> {
        let (Some(own), Some(row), Landing::On(onto)) = (ed.game.own_lists(), row_of(from), to) else {
            return vec![];
        };
        then(ed, own.dropped(ed.lang, row, onto, &mut self.state))
    }

    fn clear(&mut self, ed: &Editor) -> Option<Edit> {
        Some(ed.game.own_lists()?.clear(&mut self.state))
    }

    fn leave(&mut self) -> Vec<Edit> {
        self.state = State::default();
        vec![]
    }
}

// ---- The navi ----

/// A navi, by its emblem.
pub fn navi_plate(model: &SaveModel, id: usize) -> NaviPlate {
    NaviPlate {
        name: navi_name(model, id).into(),
        emblem: emblem(model, id).unwrap_or_default(),
        tint: emblem_tint(model, id),
        ..Default::default()
    }
}

/// The navis a save's can be changed to, by their emblems, in the rows the
/// game's own order has (on a phone, as many as go in a row); the navi of
/// each plate; and the plate of the one it has now.
pub fn navi_plates(model: &SaveModel, phone: bool) -> (Vec<ModelRc<NaviPlate>>, Vec<usize>, usize) {
    let current = model.save.view_navi().map(|n| n.navi());
    let mut ids = vec![];
    let all = model.assets.navi_order().concat();
    let order = match phone {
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
    (rows, ids, on)
}
