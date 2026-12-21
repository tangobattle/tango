//! Tango's UI: what `slint-build` makes of `ui/app.slint`. The app that
//! drives it is `tango`.

slint::include_modules!();

mod control;
pub use control::Part;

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
