//! The editor's pages: a [`Page`] for each tab of a save that can be
//! edited. The editor is the app's: the focus, the keys, the bar along the
//! top, the save's writing. A page has the rest: what its lists show, what
//! a row is, what a key or a click or a row let go does to the save.
//!
//! Each tab games share has its page beside its view; a game's own tab has
//! the game's ([`GameUi::own_page`]).

use crate::rows::list;
use crate::{auto_battle_data, cards, folder, navi, navicust, party};
use crate::{AutoBattleView, FolderView, NaviView, NavicustView, PartyView, PatchCardsView};
use crate::{Choices, EditView, GameUi, SheetView, Tab};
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
    /// What the library is sorted by: a place in [`Page::sorts`].
    pub sort: usize,
    pub descending: bool,
    /// What the library is searched for.
    pub search: &'a str,
    /// The folder has a line for each chip in each code, not for each slot.
    pub grouped: bool,
    /// The library has the chips of the game's other versions too.
    pub other_versions: bool,
    /// Where the focus is.
    pub focus: Option<Key>,
    /// A phone's: there is room for one list at a time.
    pub phone: bool,
    /// And one column of it: a page's list is on a sheet over it.
    pub upright: bool,
    /// The keys move the focus. (The pointer puts it where it goes.)
    pub keys: bool,
    /// The page whose sheet is open.
    pub sheet: SheetView<'a>,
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
    /// The navi's page.
    pub navi: NaviView<'a>,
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
    /// The focus put on a row of the library's, which is brought to its top,
    /// this far under it.
    FocusAtTop(Key, f32),
    /// The library shown from its top.
    LibraryTop,
    /// Why something wasn't done, said under the lists.
    Say(String),
    /// The folder grouped, or not.
    Group,
    /// The chips of the game's other versions in the library, or not.
    OtherVersions,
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
    /// To a place among what the save holds, the rows there making room.
    Between(usize),
    /// Onto a row of what the save holds: in for what it has, or with it.
    On(usize),
}

/// What the editor's keys do on a row, for its hints.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowActs {
    pub regular: bool,
    pub tag: bool,
    pub switch: bool,
    pub remove: bool,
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
    fn main(&self, upright: bool) -> Control;

    /// What the library can be sorted by, the first to begin with.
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

    /// What the page says of the row shown.
    fn aside(&self, _ed: &Editor, _shown: Option<Key>) {}

    /// What can be done with row `at`.
    fn acts(&self, _ed: &Editor, _at: Key) -> RowActs {
        RowActs::default()
    }

    /// What Enter does on `at`, in a word; nothing, if it does nothing.
    fn does(&self, _ed: &Editor, _at: Key) -> Option<String> {
        None
    }

    /// The hints for the focus.
    fn hints(&self, ed: &Editor) -> Hints {
        Hints::Row(row_hints(self, ed))
    }

    /// Whether M moves the rows of what the save holds.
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
    fn home(&mut self, ed: &Editor) -> Option<Key>;

    /// Whether its rows are dragged.
    fn drags(&self) -> bool {
        false
    }

    /// Where row `from` goes wherever it is let go over what the save holds.
    fn takes(&self, _ed: &Editor, _from: Key) -> Option<Landing> {
        None
    }

    /// Where row `from`, dragged onto row `onto` of what the save holds, would go.
    fn lands(&self, _ed: &Editor, _from: Key, _onto: usize) -> Option<Landing> {
        None
    }

    /// Row `from` let go where [`Page::lands`] says.
    fn dropped(&mut self, _ed: &Editor, _from: Key, _to: Landing) -> Vec<Do> {
        vec![]
    }

    /// Row `from` let go over the library; nothing, if it is taken out as Del
    /// takes it.
    fn dragged_out(&mut self, _ed: &Editor, _from: Key) -> Option<Vec<Do>> {
        None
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

/// Of `tabs`, those `model`'s save can be edited on; before them, the navi's,
/// if it can be changed.
pub fn editable(model: &mut SaveModel, tabs: Vec<Tab>) -> Vec<Tab> {
    let can = model::probe_editability(model.save.as_mut());
    let editable = |tab: &Tab| match tab {
        Tab::Navi => can.navi,
        Tab::Navicust => can.navicust,
        Tab::Folder => can.folder,
        Tab::PatchCards => can.patch_cards,
        Tab::AutoBattleData => can.auto_battle_data,
        Tab::Own => true,
    };
    let navi = navi::there(model).then_some(Tab::Navi);
    navi.into_iter().chain(tabs).filter(editable).collect()
}

/// The page `tab` is edited on.
pub fn page(model: &SaveModel, game: &dyn GameUi, tab: Tab) -> Box<dyn Page> {
    match tab {
        Tab::Navi => Box::new(navi::NaviPage),
        Tab::Navicust => Box::<navicust::edit::NavicustPage>::default(),
        Tab::Folder => Box::new(folder::edit::FolderPage::new(model)),
        Tab::PatchCards => Box::new(cards::edit::CardsPage::new(tab)),
        Tab::AutoBattleData => Box::<auto_battle_data::edit::CountsPage>::default(),
        Tab::Own if game.cards().is_some() => Box::new(cards::edit::CardsPage::new(tab)),
        Tab::Own if game.party().is_some() => Box::<party::PartyPage>::default(),
        Tab::Own => game.own_page().expect("a tab of a game's own has a page"),
    }
}

/// What the row the focus is on does: Enter, and the editor's keys.
pub fn row_hints<P: Page + ?Sized>(page: &P, ed: &Editor) -> Vec<(Keys, String)> {
    let lang = ed.lang;
    let acts = ed.focus.map(|at| page.acts(ed, at)).unwrap_or_default();
    // (On a button, or a field, Enter is that.)
    let does = ed.focus.and_then(|at| page.does(ed, at));
    let rows = [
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
        if page.reorders() && !ed.on(Control::LibRows) {
            out.push((Keys::Edit(EditKey::Move), t!(lang, "hint-reorder")));
        }
        out.push((Keys::Edit(EditKey::Remove), t!(lang, "hint-remove")));
    }
    out
}

/// The rows a list shows, each changed where it stands; or, for a list that
/// has none yet, its first.
pub fn refresh<T: Clone + PartialEq + 'static>(shown: ModelRc<T>, rows: Vec<T>) -> Option<ModelRc<T>> {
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

/// What the library is searched for, as names are matched with it.
pub fn matches(search: &str) -> impl Fn(&str) -> bool {
    let search = search.to_lowercase();
    move |name| search.is_empty() || name.to_lowercase().contains(&search)
}
