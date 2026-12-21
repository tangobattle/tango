//! Tango's UI: what `slint-build` makes of `ui/app.slint`. The app that
//! drives it is `tango`.

slint::include_modules!();

/// The Noto faces the app registers itself (`ui/theme.slint` imports the
/// UI's own), for the scripts and the emoji the UI's faces don't have.
pub mod fonts {
    pub const LATIN: &[u8] = include_bytes!("../fonts/NotoSans-Regular.ttf");
    pub const JAPANESE: &[u8] = include_bytes!("../fonts/NotoSansJP-Regular.otf");
    pub const SIMPLIFIED: &[u8] = include_bytes!("../fonts/NotoSansSC-Regular.otf");
    pub const TRADITIONAL: &[u8] = include_bytes!("../fonts/NotoSansTC-Regular.otf");
    pub const EMOJI: &[u8] = include_bytes!("../fonts/NotoEmoji-Regular.ttf");
}
