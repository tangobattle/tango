//! What every screen and every game's page is drawn with, as a Slint
//! library (`ui/lib.slint`, imported as `@tango_ui`): the theme, the focus,
//! the widgets and the shell, with their types and globals, and the fonts.
//! It knows no game; `tango-window` has the screens, which show each save
//! with its game's view and editor.

slint::include_modules!();

mod control;
pub use control::{Direction, Key, Part};

/// The Noto faces the app registers itself (`ui/theme.slint` imports the
/// UI's own), for the scripts and the emoji the UI's faces don't have.
/// (Statics: a const this large is written out again wherever it is used.)
pub mod fonts {
    pub static LATIN: &[u8] = include_bytes!("../fonts/NotoSans-Regular.ttf");
    pub static JAPANESE: &[u8] = include_bytes!("../fonts/NotoSansJP-Regular.otf");
    pub static SIMPLIFIED: &[u8] = include_bytes!("../fonts/NotoSansSC-Regular.otf");
    pub static TRADITIONAL: &[u8] = include_bytes!("../fonts/NotoSansTC-Regular.otf");
    pub static EMOJI: &[u8] = include_bytes!("../fonts/NotoEmoji-Regular.ttf");
}
