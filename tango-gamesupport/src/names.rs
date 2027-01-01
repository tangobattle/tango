//! What a family's games are called: looked up in its own `translations`,
//! apart from the app's strings.

use crate::{Family, Game};
use fluent_templates::fluent_bundle::concurrent::FluentBundle;
use fluent_templates::fluent_bundle::FluentResource;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use unic_langid::{langid, LanguageIdentifier};

/// The language every string is in.
static FALLBACK: LanguageIdentifier = langid!("en-US");

/// A family's strings in each language.
type Strings = HashMap<LanguageIdentifier, FluentBundle<FluentResource>>;

fn read(family: &Family) -> Strings {
    let mut by_lang = Strings::new();
    for (lang, ftl) in family.translations {
        let Ok(lang) = lang.parse::<LanguageIdentifier>() else {
            continue;
        };
        // The fragments are checked in; on a partial parse keep what parsed
        // (a missing key just falls back).
        let (Ok(strings) | Err((strings, _))) = FluentResource::try_new(ftl.to_string());
        let mut bundle = FluentBundle::new_concurrent(vec![lang.clone()]);
        // Plain strings, no placeholders — skip the bidi isolation marks
        // fluent wraps args in by default.
        bundle.set_use_isolating(false);
        let _ = bundle.add_resource(strings);
        by_lang.insert(lang, bundle);
    }
    by_lang
}

fn get(bundle: &FluentBundle<FluentResource>, key: &str) -> Option<String> {
    let pattern = bundle.get_message(key)?.value()?;
    let mut errors = vec![];
    let out = bundle.format_pattern(pattern, None, &mut errors);
    errors.is_empty().then(|| out.into_owned())
}

impl Family {
    /// The family's string `key` in `lang`, or else in English; nothing if it
    /// has none.
    pub fn text(&self, lang: &LanguageIdentifier, key: &str) -> Option<String> {
        /// Each family's, by its id, read when first asked for.
        static READ: LazyLock<Mutex<HashMap<&'static str, Strings>>> = LazyLock::new(Default::default);
        let mut families = READ.lock().unwrap();
        let by_lang = families.entry(self.id).or_insert_with(|| read(self));
        let mut langs = [lang, &FALLBACK].into_iter();
        langs.find_map(|lang| get(by_lang.get(lang)?, key))
    }

    /// What its version `variant` is called, short ("White", "Blue Moon"):
    /// without the series' title. The family's own short name, if it has only
    /// one.
    pub fn version_name(&self, lang: &LanguageIdentifier, variant: u8) -> String {
        self.text(lang, &format!("variant-{variant}-short"))
            .or_else(|| self.text(lang, "short"))
            .unwrap_or_else(|| format!("{} v{variant}", self.id))
    }
}

impl Game {
    /// What version `variant` of its family is called ([`Family::version_name`]).
    pub fn version_name(&self, lang: &LanguageIdentifier, variant: u8) -> String {
        self.family.version_name(lang, variant)
    }
}
