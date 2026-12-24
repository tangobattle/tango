//! A save's build in the app, for every game: what the app asks of a
//! game's UI ([`GameUi`], which each `tango-gamesupport-<game>-ui` crate
//! implements, and [`OwnTab`], for a tab no other game has); the tabs games
//! share, each shown ([`view`]), checked ([`rules`]) and edited on its page
//! ([`edit`]); and what the games' crates draw and word their own with
//! ([`rows`], [`words`]).
//!
//! A tab games share is all here, in its module: the folder, the NaviCust,
//! the patch cards, the auto battle data. The app keeps the focus, the keys
//! and the save's reading and writing, and asks a tab's page the rest.
//!
//! The Slint that shows a save is in `ui/`: here, the parts any game's save
//! is drawn with, a library the games' crates and the window import as
//! `@tango_gamesupport_common_ui`; in a game's crate, its `SaveView` and
//! `SaveEdit`, made of those parts and its own pages. `tango-window` shows a
//! save with its game's.

pub mod edit;
pub mod rows;
pub mod rules;
pub mod view;
pub mod words;

mod auto_battle_data;
pub mod cards;
mod folder;
mod navi;
mod navicust;
pub mod party;

// The library's types and globals: the window's are these.
slint::include_modules!();

use slint::Image;
use tango_gamesupport_common_dataview::model::{Edit, SaveModel};
use tango_i18n::t;
use tango_ui::PickRow;
use unic_langid::LanguageIdentifier;

/// A tab of a save's: a part of its build, shown and edited on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    /// Who it plays. (Only edited: it is under the save's name to look at.)
    Navi,
    Navicust,
    Folder,
    PatchCards,
    AutoBattleData,
    /// The one its game alone has: [`GameUi::own`].
    Own,
}

impl Tab {
    /// Its name, as `game` has it.
    pub fn title(self, lang: &LanguageIdentifier, game: &dyn GameUi) -> String {
        match self {
            Tab::Navi => t!(lang, "edit-navi"),
            Tab::Navicust => t!(lang, "save-tab-navicust"),
            Tab::Folder => t!(lang, "save-tab-folder"),
            Tab::PatchCards => t!(lang, "save-tab-patch-cards"),
            Tab::AutoBattleData => t!(lang, "save-tab-auto-battle-data"),
            Tab::Own => game.own().map(|own| own.title(lang)).unwrap_or_default(),
        }
    }
}

/// The tabs that games share which `model`'s save has, in their order;
/// with `own`, the game's own in place of the patch cards.
pub fn shared_tabs(model: &SaveModel, own: bool) -> Vec<Tab> {
    let save = model.save.as_ref();
    let cards = save.view_patch_card56s().map(|_| Tab::PatchCards);
    [
        save.view_navicust().map(|_| Tab::Navicust),
        save.view_chips().map(|_| Tab::Folder),
        if own { Some(Tab::Own) } else { cards },
        save.view_auto_battle_data().map(|_| Tab::AutoBattleData),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// A game's UI over one of its saves: the pages it is shown and edited on,
/// its tabs, and what about them is the game's own.
///
/// One is made over a save each time something is asked of it, so it holds
/// nothing between: what the editor remembers from one key to the next is
/// its pages' ([`edit::Page`]).
pub trait GameUi {
    /// Whose library's `SaveView` and `SaveEdit` show the save: its crate's
    /// name, `env!("CARGO_PKG_NAME")`. (`tango-window` finds them by it.)
    fn key(&self) -> &'static str;

    /// The save's tabs, in their order.
    fn tabs(&self) -> Vec<Tab>;

    /// The tab of the save's that no other game has, if it has one.
    fn own(&self) -> Option<&dyn OwnTab> {
        None
    }

    /// The lists that tab is edited on, if it is.
    fn own_lists(&self) -> Option<&dyn OwnLists> {
        None
    }

    /// The game's patch cards, where they aren't the list BN5 and BN6 have:
    /// its own tab is edited on their page.
    fn cards(&self) -> Option<&dyn cards::edit::Cards> {
        None
    }

    /// The game's party, if its saves have one: its own tab is edited on the
    /// party's page.
    fn party(&self) -> Option<&dyn party::Party> {
        None
    }

    /// Who the save plays, where that isn't the navi the shared view has.
    fn identity(&self, _lang: &LanguageIdentifier) -> Option<Identity> {
        None
    }

    /// What the save's navi is picked from, where that isn't the navis the
    /// cartridge has.
    fn navis(&self) -> Option<Choices> {
        None
    }

    /// The files the save has in it, of which one is played.
    fn files(&self, _lang: &LanguageIdentifier) -> Option<Choices> {
        None
    }
}

/// A tab a game's saves have and no other's do ([`Tab::Own`]): what the
/// shared views can't fill.
pub trait OwnTab {
    fn title(&self, lang: &LanguageIdentifier) -> String;

    // ---- The build, to look at ----

    fn show(&self, lang: &LanguageIdentifier, data: &mut BuildData);

    /// The tab as it is copied.
    fn text(&self, lang: &LanguageIdentifier) -> String;

    /// Whether something on the tab breaks the game's rules.
    fn broken(&self) -> bool;

    /// What does, a line each.
    fn problems(&self, lang: &LanguageIdentifier) -> Vec<String>;
}

/// A game's own tab, edited on two lists ([`edit::OwnPage`]): what the save
/// has, on the left, and what it could have, on the right.
pub trait OwnLists {
    /// Whether the editor's page for the tab is the game's own markup, on
    /// `EditPage.own` (and the build view's, where [`OwnTab::show`] says
    /// so). If not, it is the lists that games share.
    fn drawn(&self) -> bool {
        false
    }

    /// What the list on the right can be sorted by, the first to begin with.
    fn sorts(&self, lang: &LanguageIdentifier) -> Vec<String>;

    /// Both lists, the one on the right sorted by [`OwnLists::sorts`]' `sort`
    /// and with only what `search` finds.
    fn lists(&self, lang: &LanguageIdentifier, sort: usize, search: &str, state: &mut State) -> Lists;

    /// What `row` is, beside the lists.
    fn detail(&self, lang: &LanguageIdentifier, row: Row, state: &State) -> Detail;

    /// Enter on `row`.
    fn enter(&self, lang: &LanguageIdentifier, row: Row, state: &mut State) -> Then;

    /// What row `at` of the left list holds, taken out; nothing, if it holds
    /// nothing.
    fn remove(&self, at: usize) -> Option<Edit>;

    /// The row of the left list that would take row `from`, of either list,
    /// dragged onto row `onto` of the left one; nothing, if none would.
    fn lands(&self, _from: Row, _onto: usize, _state: &State) -> Option<usize> {
        None
    }

    /// Row `from` let go on row `onto` of the left list, which
    /// [`OwnLists::lands`] says takes it.
    fn dropped(&self, _lang: &LanguageIdentifier, _from: Row, _onto: usize, _state: &mut State) -> Then {
        Then::Nothing
    }

    /// The button that empties the tab.
    fn clear(&self, state: &mut State) -> Edit;

    /// The row of the left list to go back to from the right one.
    fn back(&self, _state: &mut State) -> usize {
        0
    }

    /// The slot the focus coming onto row `at` of the left list chooses, for
    /// a tab whose slots are chosen so.
    fn slot_at(&self, _at: usize) -> Option<usize> {
        None
    }

    /// What Enter does on `row`, for the hints.
    fn enter_hint(&self, lang: &LanguageIdentifier, row: Row, state: &State) -> String;
}

/// Who a save plays, for the line under its name.
#[derive(Default)]
pub struct Identity {
    pub name: String,
    pub emblem: Image,
    pub stats: Vec<(String, String)>,
}

/// What the editor remembers of a game's own tab from one key to the next.
#[derive(Default)]
pub struct State {
    /// The slot what is chosen on the right goes in, if one is chosen.
    pub slot: Option<usize>,
    /// What each row of the right list is, by the game's own number for it.
    pub offered: Vec<usize>,
}

/// A row of one of the editor's lists: what the save has, on the left; what
/// it could have, on the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Left(usize),
    Right(usize),
}

/// What the editor shows on a tab.
#[derive(Default)]
pub struct Lists {
    pub left: Vec<EditRow>,
    pub left_title: String,
    pub left_count: String,
    /// The count is of too few.
    pub left_short: bool,
    pub counts: Vec<BuildCount>,
    pub right: Vec<EditRow>,
    pub right_title: String,
}

/// What a row is, beside the lists.
#[derive(Default)]
pub struct Detail {
    pub name: String,
    pub code: String,
    pub text: String,
    /// Why it breaks the game's rules, or can't be put in: a line each.
    pub wrong: Vec<String>,
    pub image: Image,
    pub facts: Vec<(String, String)>,
}

/// What Enter on a row, or a row let go on another, comes to.
pub enum Then {
    Nothing,
    /// The focus goes to a row of the right list.
    Right(usize),
    /// The edits are made, in their order, and the focus goes to a row of
    /// the left list if one is named.
    Edit(Vec<Edit>, Option<usize>),
    /// Nothing is changed, and why not is said.
    Say(String),
    Pick(Choices),
}

/// A list to pick from, and the edit each of its rows makes.
#[derive(Default)]
pub struct Choices {
    pub rows: Vec<PickRow>,
    pub edits: Vec<Edit>,
    /// The row that is so now.
    pub on: usize,
}

impl Choices {
    /// From each row's text, whether it is so now, and its edit.
    pub fn new(choices: impl IntoIterator<Item = (String, bool, Edit)>) -> Choices {
        let mut out = Choices::default();
        for (text, on, edit) in choices {
            if on {
                out.on = out.rows.len();
            }
            out.rows.push(PickRow {
                text: text.into(),
                on,
                enabled: true,
                ..Default::default()
            });
            out.edits.push(edit);
        }
        out
    }

    /// With a picture before each row's text, for those that have one.
    pub fn pictured(mut self, icons: impl IntoIterator<Item = Option<Image>>) -> Choices {
        for (row, icon) in self.rows.iter_mut().zip(icons) {
            row.icon = icon.unwrap_or_default();
        }
        self
    }

    /// What is so now, said.
    pub fn now(&self) -> String {
        self.rows.get(self.on).map(|r| r.text.to_string()).unwrap_or_default()
    }
}
