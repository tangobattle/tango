//! What each control (`Control`, in
//! `ui/tayne/control.slint`) belongs to, and where
//! the focus is: on a control, and on a row of it.

use crate::Control;

pub use tayne::Direction;

/// A control, and its index (a row's place in its list, else 0).
pub type Key = tayne::Key<Control>;

/// What a control is part of: a screen, or what opens over one and holds
/// the keys while it is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    /// The bar along the top, and what any screen can have.
    Top,
    Play,
    /// The saves: a list on Play, over it where there is no room for one.
    Saves,
    /// The game chooser.
    Games,
    /// A list to pick from, or the navis.
    Pick,
    Dialog,
    Lobby,
    Edit,
    /// The NaviCust's programs: beside its board, or over the editor where
    /// there is no room for both.
    Programs,
    /// What can go in a list of a build's: beside it, or over the editor.
    Library,
    Patches,
    Replays,
    /// The making of a video from a replay.
    Render,
    /// A game's menu.
    Menu,
    /// A replay's bar, or training's.
    Bar,
    Settings,
    Welcome,
}

impl Control {
    /// What it is part of.
    pub fn part(self) -> Option<Part> {
        use Control as C;
        Some(match self {
            C::None => return None,
            C::Tab | C::Back | C::Exit | C::MissingOpen => Part::Top,
            C::Game
            | C::SaveChoose
            | C::SaveEdit
            | C::SaveMenu
            | C::SaveNew
            | C::Patch
            | C::PatchFetch
            | C::PatchVersion
            | C::BuildCopy
            | C::BuildCopyImage
            | C::BuildGroup
            | C::BuildPage
            | C::BuildReview
            | C::BuildTab
            | C::Link
            | C::LinkSuggest
            | C::Fight => Part::Play,
            C::Saves | C::SavesClose | C::SavesNew | C::SavesSearch | C::SavesVersion => Part::Saves,
            C::GamesClose | C::GamesTile => Part::Games,
            C::PickClose | C::PickRows | C::PickSearch => Part::Pick,
            C::DialogCancel | C::DialogConfirm | C::DialogField => Part::Dialog,
            C::LobbyBlind
            | C::LobbyColumn
            | C::LobbyCopy
            | C::LobbyDelay
            | C::LobbyLeave
            | C::LobbyMatchType
            | C::LobbyPage
            | C::LobbyReady
            | C::LobbyRetry
            | C::LobbySuggest => Part::Lobby,
            C::EditCancel
            | C::EditFile
            | C::EditNavi
            | C::Navi
            | C::NaviPick
            | C::Choice
            | C::Form
            | C::FormsAll
            | C::FormsNone
            | C::EditName
            | C::EditSave
            | C::EditSetting
            | C::EditTab
            | C::Cell
            | C::Clear
            | C::Color
            | C::Compress
            | C::Drag
            | C::FolderAdd
            | C::FolderSort
            | C::FolderGroup
            | C::OpenPrograms
            | C::Remove
            | C::PlacesPage
            | C::PlacesPlace
            | C::Card
            | C::CardLarge
            | C::Slot
            | C::Slots
            | C::Library
            | C::Turn
            | C::TurnBack => Part::Edit,
            C::Programs | C::ProgramsClose | C::ProgramsDirection | C::ProgramsSearch | C::ProgramsSort => {
                Part::Programs
            }
            C::LibClose
            | C::LibDirection
            | C::LibDown
            | C::LibJump
            | C::LibOthers
            | C::LibNavis
            | C::LibRegular
            | C::LibRemove
            | C::LibRows
            | C::SheetClose
            | C::SheetNavi
            | C::LibSearch
            | C::LibSort
            | C::LibSecond
            | C::LibStep
            | C::LibTag
            | C::LibUsed
            | C::LibUp => Part::Library,
            C::PatchesAction
            | C::PatchesFavorite
            | C::PatchesFilter
            | C::PatchesList
            | C::PatchesReadme
            | C::PatchesRefresh
            | C::PatchesReveal
            | C::PatchesSearch
            | C::PatchesVersion => Part::Patches,
            C::ReplaysEnqueue
            | C::ReplaysFetch
            | C::ReplaysGame
            | C::ReplaysIncomplete
            | C::ReplaysList
            | C::ReplaysQueue
            | C::ReplaysQueueClear
            | C::ReplaysQueuePlay
            | C::ReplaysRender
            | C::ReplaysReveal
            | C::ReplaysRevealChart
            | C::ReplaysSearch
            | C::ReplaysSide
            | C::ReplaysWatch
            | C::ReplaysWhen => Part::Replays,
            C::RenderClose
            | C::RenderOpen
            | C::RenderReveal
            | C::RenderRound
            | C::RenderSave
            | C::RenderScale
            | C::RenderStop
            | C::RenderTwosided => Part::Render,
            C::MenuDelay
            | C::MenuDockMine
            | C::MenuDockTheirs
            | C::MenuLink
            | C::MenuQuit
            | C::MenuResume
            | C::MenuSettings
            | C::MenuSetups
            | C::MenuSwap
            | C::MenuView
            | C::ReconnectQuit => Part::Menu,
            C::BarAutoplay
            | C::BarClipClear
            | C::BarClipExport
            | C::BarClipIn
            | C::BarClipOut
            | C::BarInputs
            | C::BarMenu
            | C::BarNext
            | C::BarPlay
            | C::BarSpeed
            | C::BarSpeedup
            | C::BarStep
            | C::BarSwap
            | C::BarView => Part::Bar,
            C::AboutList
            | C::AboutPage
            | C::AboutText
            | C::Sections
            | C::SettingsAbout
            | C::SettingsAccent
            | C::SettingsAddFiles
            | C::SettingsBinding
            | C::SettingsBindingsReset
            | C::SettingsDataFolder
            | C::SettingsDsPrimary
            | C::SettingsDsStacking
            | C::SettingsFractionalScaling
            | C::SettingsFullscreen
            | C::SettingsHideBorder
            | C::SettingsLanguage
            | C::SettingsMatchmaking
            | C::SettingsNickname
            | C::SettingsPage
            | C::SettingsPatchRepo
            | C::SettingsPatchUpdates
            | C::SettingsPrerelease
            | C::SettingsRelay
            | C::SettingsResume
            | C::SettingsStreamerMode
            | C::SettingsTheme
            | C::SettingsUiScale
            | C::SettingsVideoFilter
            | C::SettingsVolume
            | C::SettingsWindowSize => Part::Settings,
            C::WelcomeContinue | C::WelcomeFolder | C::WelcomeLanguage | C::WelcomeNickname | C::WelcomeRescan => {
                Part::Welcome
            }
        })
    }

    /// The page it scrolls with, where it is on one (its name there is, if
    /// there is that page now: a page there only sometimes scrolls).
    pub fn page(self) -> Option<Control> {
        match self {
            Control::GamesTile | Control::Navi | Control::SheetNavi => Some(self),
            Control::LobbyBlind
            | Control::LobbyCopy
            | Control::LobbyDelay
            | Control::LobbyMatchType
            | Control::LobbySuggest => Some(Control::LobbyColumn),
            // (On the bar over the page.)
            Control::AboutList | Control::Sections | Control::SettingsResume => None,
            Control::AboutText => Some(Control::AboutPage),
            _ if self.part() == Some(Part::Settings) => Some(Control::SettingsPage),
            _ => None,
        }
    }
}
