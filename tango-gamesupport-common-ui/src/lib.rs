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
pub mod folder;
mod groups;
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

    /// The page that tab is edited on, where it is one of the game's own.
    fn own_page(&self) -> Option<Box<dyn edit::Page>> {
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

    /// What the editor has around the page of tab `tab`, where the game has
    /// something there that isn't on the page itself.
    fn extras(&self, _tab: Tab, _lang: &LanguageIdentifier) -> Option<Extras> {
        None
    }

    /// What breaks a rule of this game's alone, on a tab games share.
    fn problems(&self, _lang: &LanguageIdentifier) -> Vec<rules::Problem> {
        vec![]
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

    /// What on the tab breaks the game's rules.
    fn problems(&self, lang: &LanguageIdentifier) -> Vec<rules::Problem>;
}

/// Who a save plays, for the line under its name.
#[derive(Default)]
pub struct Identity {
    pub name: String,
    pub emblem: Image,
    pub stats: Vec<(String, String)>,
}

/// What a game has around a page of the editor's ([`GameUi::extras`]).
pub struct Extras {
    /// What is picked over it, each with its name.
    pub settings: Vec<(String, Choices)>,
    /// The bugs MegaMan has, said in a line under it (which keeps its room
    /// with nothing to say), where the page is about any.
    pub bugs: Option<String>,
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
