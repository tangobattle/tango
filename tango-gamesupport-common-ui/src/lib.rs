//! What the app asks of the UI one game's saves have and no other's do
//! ([`GameUi`], which each `tango-gamesupport-<game>-ui` crate implements
//! for its game), and what those crates and the app both draw and word a
//! build with ([`rows`], [`words`]).
//!
//! A game's crate says what there is to show and what a choice does; the
//! focus, the keys and the save's reading and writing are the app's. The
//! Slint that shows a save is in `ui/`: here, what any game's save is drawn
//! with; in a game's crate, the pages only it has. `tango-ui` compiles it
//! all, into the one window.

pub mod rows;
pub mod words;

use slint::{Color, Image};
use tango_gamesupport_common_dataview::model::Edit;
use tango_i18n::t;
use tango_ui::{BuildCount, BuildData, EditRow, PickRow};
use unic_langid::LanguageIdentifier;

/// A tab of a save's: a part of its build, shown and edited on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    Navicust,
    Folder,
    PatchCards,
    AutoBattleData,
    ProgramDeck,
    Party,
}

impl Tab {
    pub fn title(self, lang: &LanguageIdentifier) -> String {
        match self {
            Tab::Navicust => t!(lang, "save-tab-navicust"),
            Tab::Folder => t!(lang, "save-tab-folder"),
            Tab::PatchCards => t!(lang, "save-tab-patch-cards"),
            Tab::AutoBattleData => t!(lang, "save-tab-auto-battle-data"),
            Tab::ProgramDeck => t!(lang, "save-tab-program-deck"),
            Tab::Party => t!(lang, "save-tab-party"),
        }
    }
}

/// What is one game's own about a save: a tab the shared views can't fill,
/// and who the save plays where they can't say.
///
/// One is made over a save each time something is asked of it, so it holds
/// nothing between: what the editor remembers from one key to the next is
/// its [`State`].
pub trait GameUi {
    fn tab(&self) -> Tab;

    /// Whether the tab is the only one the save has. If not, it is where
    /// other games' patch cards are.
    fn alone(&self) -> bool {
        false
    }

    // ---- The build, to look at ----

    fn show(&self, lang: &LanguageIdentifier, data: &mut BuildData);

    /// What `tango-ui/ui/games.slint` calls the page of the game's own markup
    /// the tab is edited on (and shown on, where [`GameUi::show`] says so).
    /// Without one, it is edited in the lists that games share.
    fn page(&self) -> &'static str {
        ""
    }

    /// The tab as it is copied.
    fn text(&self, lang: &LanguageIdentifier) -> String;

    /// Whether something on the tab breaks the game's rules.
    fn broken(&self) -> bool;

    /// What does, a line each.
    fn problems(&self, lang: &LanguageIdentifier) -> Vec<String>;

    /// Who the save plays, where that isn't the navi the shared view has.
    fn identity(&self, _lang: &LanguageIdentifier) -> Option<Identity> {
        None
    }

    // ---- The build, edited ----

    /// What the list on the right can be sorted by, the first to begin with.
    fn sorts(&self, lang: &LanguageIdentifier) -> Vec<String>;

    /// Both lists, the one on the right sorted by [`GameUi::sorts`]' `sort`
    /// and with only what `search` finds.
    fn lists(&self, lang: &LanguageIdentifier, sort: usize, search: &str, state: &mut State) -> Lists;

    /// What `row` is, beside the lists.
    fn detail(&self, lang: &LanguageIdentifier, row: Row, state: &State) -> Detail;

    /// Enter on `row`.
    fn enter(&self, lang: &LanguageIdentifier, row: Row, state: &mut State) -> Then;

    /// What row `at` of the left list holds, taken out; nothing, if it holds
    /// nothing.
    fn remove(&self, at: usize) -> Option<Edit>;

    /// Whether what row `at` of the left list holds is on, and the edit that
    /// turns it the other way; nothing, if it can't be.
    fn switch(&self, _at: usize) -> Option<(bool, Edit)> {
        None
    }

    /// The row of the left list that would take row `from`, of either list,
    /// dragged onto row `onto` of the left one; nothing, if none would.
    fn lands(&self, _from: Row, _onto: usize, _state: &State) -> Option<usize> {
        None
    }

    /// Row `from` let go on row `onto` of the left list, which
    /// [`GameUi::lands`] says takes it.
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

/// Who a save plays, for the line under its name.
#[derive(Default)]
pub struct Identity {
    pub name: String,
    pub emblem: Image,
    pub stats: Vec<(String, String)>,
}

/// What a tab's editor remembers from one key to the next.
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
    /// A bar of blocks, those with no color empty.
    pub gauge: Vec<Color>,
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
