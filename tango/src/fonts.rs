//! The faces for the scripts the UI's own two have no letters of, and
//! which of them a language's text prefers.
//!
//! Japanese and the two Chinese scripts share code points and draw many
//! of them differently, so the language's own face has to come first.

use crate::i18n::Script;
use slint::fontique_012::fontique;
use std::sync::Arc;

/// Noto Sans's faces for the three scripts, registered.
pub struct Faces {
    families: Vec<(Script, fontique::FamilyId)>,
    /// Chinese's headings' face, registered the first time it is wanted: it
    /// is unpacked for it.
    chinese_headings: Option<fontique::FamilyId>,
}

use tango_ui::fonts::{EMOJI, JAPANESE, LATIN, SIMPLIFIED, TRADITIONAL};

/// The face for text in `script`, by name.
pub fn family(script: Script) -> &'static str {
    match script {
        Script::Latin | Script::Cyrillic => "Noto Sans",
        Script::Japanese => "Noto Sans JP",
        Script::SimplifiedChinese => "Noto Sans SC",
        Script::TraditionalChinese => "Noto Sans TC",
    }
}

/// The face for headings, buttons and labels. Chakra Petch has Latin
/// letters alone: Japanese and Chinese among them are each in one as bold and
/// square ([`Faces::prefer`]), and Cyrillic has headings in the face of
/// everything else.
pub fn display(script: Script) -> &'static str {
    match script {
        Script::Cyrillic => family(script),
        _ => "Chakra Petch",
    }
}

/// The weight of a bold heading: Chinese's face has one, its semibold.
pub fn bold(script: Script) -> i32 {
    if chinese(script) {
        600
    } else {
        700
    }
}

fn chinese(script: Script) -> bool {
    matches!(script, Script::SimplifiedChinese | Script::TraditionalChinese)
}

/// The face of [`family`], its file.
pub fn data(script: Script) -> &'static [u8] {
    match script {
        Script::Latin | Script::Cyrillic => LATIN,
        Script::Japanese => JAPANESE,
        Script::SimplifiedChinese => SIMPLIFIED,
        Script::TraditionalChinese => TRADITIONAL,
    }
}

impl Faces {
    pub fn register() -> Faces {
        let mut collection = slint::fontique_012::shared_collection();
        let mut families = vec![];
        for (script, data) in [
            (Script::Japanese, JAPANESE),
            (Script::SimplifiedChinese, SIMPLIFIED),
            (Script::TraditionalChinese, TRADITIONAL),
        ] {
            let registered = collection.register_fonts(fontique::Blob::new(Arc::new(data)), None);
            families.extend(registered.into_iter().map(|(family, _)| (script, family)));
        }
        // (After the system's own: a color one comes first where there's
        // one.)
        let emoji: Vec<fontique::FamilyId> = collection
            .register_fonts(fontique::Blob::new(Arc::new(EMOJI)), None)
            .into_iter()
            .map(|(family, _)| family)
            .collect();
        for script in [b"Zsye", b"Zsym", b"Zyyy"] {
            let key = fontique::FallbackKey::new(fontique::Script::from_bytes(*script), None);
            collection.append_fallbacks(key, emoji.iter().copied());
        }
        Faces {
            families,
            chinese_headings: None,
        }
    }

    /// The faces letters are looked for in when the text's own lacks them,
    /// the UI language's first.
    pub fn prefer(&mut self, script: Script) {
        let mut collection = slint::fontique_012::shared_collection();
        let first = self.families.iter().filter(|(s, _)| *s == script);
        let rest = self.families.iter().filter(|(s, _)| *s != script);
        // (With a Japanese or a Chinese UI only its headings look here: the
        // rest of it is in a face that has every letter.)
        let heading = if chinese(script) {
            if self.chinese_headings.is_none() {
                let font = fontique::Blob::new(Arc::new(tango_ui::fonts::chinese_headings()));
                let registered = collection.register_fonts(font, None);
                self.chinese_headings = registered.first().map(|(family, _)| *family);
            }
            self.chinese_headings
        } else if script == Script::Japanese {
            collection.family_id("Corporate Logo ver3")
        } else {
            None
        };
        let order: Vec<fontique::FamilyId> = heading
            .into_iter()
            .chain(first.chain(rest).map(|(_, family)| *family))
            .collect();
        for script in [b"Hani", b"Hira", b"Kana", b"Bopo"] {
            let script = fontique::Script::from_bytes(*script);
            collection.set_fallbacks(fontique::FallbackKey::new(script, None), order.iter().copied());
        }
        // (The numbers' face, which a few words are in too, has no Cyrillic.)
        let latin = collection.family_id("Noto Sans");
        collection.set_fallbacks(
            fontique::FallbackKey::new(fontique::Script::from_bytes(*b"Cyrl"), None),
            latin.into_iter(),
        );
    }
}
