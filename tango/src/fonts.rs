//! The faces for the scripts the UI's own two have no letters of, and
//! which of them a language's text prefers.
//!
//! Japanese and the two Chinese scripts share code points and draw many
//! of them differently, so the language's own face has to come first.

use crate::i18n::Script;
use slint::fontique_010::fontique;
use std::sync::Arc;

/// Noto Sans's faces for the three scripts, registered.
pub struct Faces {
    families: Vec<(Script, fontique::FamilyId)>,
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
/// letters alone: Japanese among them is in one as bold and square
/// ([`Faces::prefer`]), and the other scripts have headings in the face of
/// everything else.
pub fn display(script: Script) -> &'static str {
    match script {
        Script::Latin | Script::Japanese => "Chakra Petch",
        _ => family(script),
    }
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
        let mut collection = slint::fontique_010::shared_collection();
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
        Faces { families }
    }

    /// The faces letters are looked for in when the text's own lacks them,
    /// the UI language's first.
    pub fn prefer(&self, script: Script) {
        let mut collection = slint::fontique_010::shared_collection();
        let first = self.families.iter().filter(|(s, _)| *s == script);
        let rest = self.families.iter().filter(|(s, _)| *s != script);
        // (With a Japanese UI only its headings look here: the rest of it
        // is in a face that has every letter.)
        let heading = (script == Script::Japanese).then(|| collection.family_id("Corporate Logo ver3"));
        let order: Vec<fontique::FamilyId> = heading
            .flatten()
            .into_iter()
            .chain(first.chain(rest).map(|(_, family)| *family))
            .collect();
        for script in [b"Hani", b"Hira", b"Kana", b"Bopo"] {
            let script = fontique::Script::from_bytes(*script);
            collection.set_fallbacks(fontique::FallbackKey::new(script, None), order.iter().copied());
        }
    }
}
