//! What each control (`Control`, in `ui/nav.slint`) belongs to, and where
//! the focus is: on a control, and on a row of it.

use crate::Control;

/// A way the focus goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// A control, and its index (a row's place in its list, else 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub id: Control,
    pub index: i32,
}

impl Key {
    pub fn new(id: Control, index: i32) -> Key {
        Key { id, index }
    }

    /// Its row: its index, which is never less than the first.
    pub fn row(self) -> usize {
        self.index.max(0) as usize
    }
}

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
    Patches,
    Replays,
    /// The making of a video from a replay.
    Render,
    /// A game's menu.
    Menu,
    /// A replay's bar, or training's.
    Bar,
    /// The builds beside a game.
    Setup,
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
            | C::Fight
            | C::Training
            | C::Solo => Part::Play,
            C::Saves | C::SavesClose | C::SavesNew => Part::Saves,
            C::GamesClose | C::GamesTile => Part::Games,
            C::PickClose | C::PickNavi | C::PickRows => Part::Pick,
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
            C::EditAdd
            | C::EditCancel
            | C::EditClear
            | C::EditClose
            | C::EditCompress
            | C::EditFile
            | C::EditGrid
            | C::EditInstalled
            | C::EditLeft
            | C::EditNavi
            | C::EditPutAway
            | C::EditRight
            | C::EditSave
            | C::EditSearch
            | C::EditSecond
            | C::EditSort
            | C::EditTab
            | C::EditTurn
            | C::EditUsed => Part::Edit,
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
            | C::MenuLink
            | C::MenuQuit
            | C::MenuResume
            | C::MenuSettings
            | C::MenuSetup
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
            C::SetupMineClose
            | C::SetupMineCopy
            | C::SetupMineCopyImage
            | C::SetupMineGroup
            | C::SetupMinePage
            | C::SetupMineResume
            | C::SetupMineTab
            | C::SetupTheirsClose
            | C::SetupTheirsCopy
            | C::SetupTheirsCopyImage
            | C::SetupTheirsGroup
            | C::SetupTheirsPage
            | C::SetupTheirsResume
            | C::SetupTheirsTab => Part::Setup,
            C::Sections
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
            | C::SettingsShowOpponentSetup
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

    /// Whose build beside a game it is a control of: mine (0), or theirs
    /// (1).
    pub fn side(self) -> Option<usize> {
        use Control as C;
        match self {
            C::SetupMineClose
            | C::SetupMineCopy
            | C::SetupMineCopyImage
            | C::SetupMineGroup
            | C::SetupMinePage
            | C::SetupMineResume
            | C::SetupMineTab => Some(0),
            C::SetupTheirsClose
            | C::SetupTheirsCopy
            | C::SetupTheirsCopyImage
            | C::SetupTheirsGroup
            | C::SetupTheirsPage
            | C::SetupTheirsResume
            | C::SetupTheirsTab => Some(1),
            _ => None,
        }
    }

    /// The page it scrolls with, where it is on one (its name there is, if
    /// there is that page now: a page there only sometimes scrolls).
    pub fn page(self) -> Option<Control> {
        match self {
            Control::GamesTile | Control::PickNavi => Some(self),
            Control::LobbyBlind
            | Control::LobbyCopy
            | Control::LobbyDelay
            | Control::LobbyMatchType
            | Control::LobbySuggest => Some(Control::LobbyColumn),
            // (On the bar over the page.)
            Control::Sections | Control::SettingsResume => None,
            _ if self.part() == Some(Part::Settings) => Some(Control::SettingsPage),
            _ => None,
        }
    }
}
