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
    /// Chinese's headings, as WOFF2, a third of the font's size.
    static CHINESE_HEADINGS: &[u8] = include_bytes!("../fonts/chakra-petch-sc/ChakraPetchSC-SemiBold.woff2");
    pub static EMOJI: &[u8] = include_bytes!("../fonts/NotoEmoji-Regular.ttf");

    /// The face of Chinese's headings (Chakra Petch SC), unpacked.
    pub fn chinese_headings() -> Vec<u8> {
        wuff::decompress_woff2(CHINESE_HEADINGS).expect("the bundled font unpacks")
    }
}

#[cfg(test)]
mod tests {
    /// The packed face unpacks to a TrueType font.
    #[test]
    fn chinese_headings_unpack() {
        assert_eq!(super::fonts::chinese_headings()[..4], [0, 1, 0, 0]);
    }
}
