//! The app's strings, in every language Tango has, and [`t!`], which looks
//! them up. Their files are the app's own (`tango/locales`), where Crowdin
//! reads and writes them.

pub use fluent_templates::fluent_bundle::FluentValue;
use fluent_templates::Loader;
use unic_langid::LanguageIdentifier;

fluent_templates::static_loader! {
    static STRINGS = {
        locales: "../tango/locales",
        fallback_language: "en-US",
        // (Otherwise what is put into a string is wrapped in invisible
        // direction marks, which end up in what is copied.)
        customise: |bundle| bundle.set_use_isolating(false),
    };
}

/// The string `key` names in `lang`, or in English where that language
/// doesn't have it. `None` if no file does.
pub fn t_opt(lang: &LanguageIdentifier, key: &str, args: &[(&'static str, FluentValue<'_>)]) -> Option<String> {
    let args: std::collections::HashMap<std::borrow::Cow<'static, str>, FluentValue<'_>> =
        args.iter().map(|(k, v)| ((*k).into(), v.clone())).collect();
    STRINGS.try_lookup_with_args(lang, key, &args)
}

/// As [`t_opt`]; a key no file has is shown as itself, in brackets that
/// make it stand out.
pub fn t(lang: &LanguageIdentifier, key: &str, args: &[(&'static str, FluentValue<'_>)]) -> String {
    t_opt(lang, key, args).unwrap_or_else(|| format!("⟦{key}⟧"))
}

/// The string `$key` names, with Fluent's arguments after it. The key is a
/// literal, so the test below finds every one that is used.
#[macro_export]
macro_rules! t {
    ($lang:expr, $key:literal $(, $k:ident = $v:expr)* $(,)?) => {
        $crate::t($lang, $key, &[$((stringify!($k), $crate::FluentValue::from($v))),*])
    };
}

/// How a language is written: what the UI's faces depend on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    Latin,
    Cyrillic,
    Japanese,
    SimplifiedChinese,
    TraditionalChinese,
}

pub fn script(lang: &LanguageIdentifier) -> Script {
    let mut lang = lang.clone();
    lang.maximize();
    match lang.script.as_ref().map(|s| s.as_str()) {
        Some("Jpan") => Script::Japanese,
        Some("Hans") => Script::SimplifiedChinese,
        Some("Hant") => Script::TraditionalChinese,
        Some("Cyrl") => Script::Cyrillic,
        _ => Script::Latin,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tango_library::lang::{FALLBACK_LANG, SUPPORTED_LANGS};

    /// The string literals after each `marker` in `text`.
    fn literals<'a>(text: &'a str, marker: &str) -> Vec<&'a str> {
        text.split(marker)
            .skip(1)
            .filter_map(|rest| rest.trim_start().strip_prefix('"')?.split('"').next())
            .collect()
    }

    fn sources(dir: &str, extension: &str) -> Vec<String> {
        let mut out = vec![];
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
        // (Not every game's UI has markup of its own.)
        let mut dirs: Vec<_> = dir.exists().then_some(dir).into_iter().collect();
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == extension) {
                    out.push(std::fs::read_to_string(path).unwrap());
                }
            }
        }
        out
    }

    /// The crates in the workspace that say something: the app, and the
    /// games' UI.
    fn speakers() -> Vec<String> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        std::fs::read_dir(root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name == "tango" || (name.starts_with("tango-gamesupport-") && name.ends_with("-ui")))
            .collect()
    }

    /// Every key the UI, the app and the games ask for exists.
    #[test]
    fn every_key_used_exists() {
        let mut keys = vec![];
        let speakers = speakers();
        assert!(speakers.len() > 1, "found only {speakers:?}");
        for text in speakers
            .iter()
            .chain(&["tango-ui".to_string(), "tango-window".to_string()])
            .flat_map(|name| sources(&format!("../{name}/ui"), "slint"))
        {
            keys.extend(literals(&text, "Tr.t(").iter().map(|k| k.to_string()));
            keys.extend(literals(&text, "Tr.up(").iter().map(|k| k.to_string()));
        }
        for text in speakers
            .iter()
            .flat_map(|name| sources(&format!("../{name}/src"), "rs"))
        {
            for (at, call) in text.match_indices("t!(") {
                // (Not the end of another macro's name: `assert!(`.)
                if text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                let rest = &text[at + call.len()..];
                if let Some(key) = rest
                    .split_once(',')
                    .and_then(|(_, rest)| rest.trim_start().strip_prefix('"'))
                {
                    keys.push(key.split('"').next().unwrap().to_string());
                }
            }
        }
        assert!(keys.len() > 60, "found only {}", keys.len());
        for key in keys {
            assert!(in_files(&key), "no string for {key}");
        }
    }

    fn in_files(key: &str) -> bool {
        sources("../tango/locales/en-US", "ftl")
            .iter()
            .any(|text| text.lines().any(|line| line.starts_with(&format!("{key} ="))))
    }

    /// Each language has every string, in the English's order.
    #[test]
    fn every_string_is_in_every_language() {
        let read = |lang: &LanguageIdentifier| {
            let path = format!("{}/../tango/locales/{lang}/main.ftl", env!("CARGO_MANIFEST_DIR"));
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
        };
        let keys = |text: &str| -> Vec<String> {
            text.lines()
                .filter(|l| !l.starts_with([' ', '#', '}']))
                .filter_map(|l| Some(l.split_once(" =")?.0.to_string()))
                .collect()
        };
        let english = keys(&read(&FALLBACK_LANG));
        assert!(!english.is_empty());
        for lang in SUPPORTED_LANGS {
            let text = read(lang);
            assert_eq!(keys(&text), english, "{lang}");
            for arg in ["$count", "$error"] {
                assert!(text.contains(arg), "{lang} lacks {arg}");
            }
        }
    }

    /// Counts follow the language's own plural rules.
    #[test]
    fn counts_are_worded_by_the_language() {
        let of = |lang: &str, n: i64| t!(&lang.parse().unwrap(), "play-saves-count", count = n);
        assert_eq!(of("en-US", 1), "1 save");
        assert_eq!(of("en-US", 6), "6 saves");
        assert_eq!(of("ru-RU", 1), "1 сохранение");
        assert_eq!(of("ru-RU", 3), "3 сохранения");
        assert_eq!(of("ru-RU", 6), "6 сохранений");
        assert_eq!(of("ja-JP", 6), "セーブ 6 件");
    }

    #[test]
    fn scripts_follow_the_language() {
        for lang in SUPPORTED_LANGS {
            let expected = match lang.language.as_str() {
                "ja" => Script::Japanese,
                "ru" => Script::Cyrillic,
                "zh" if *lang == "zh-TW" => Script::TraditionalChinese,
                "zh" => Script::SimplifiedChinese,
                _ => Script::Latin,
            };
            assert_eq!(script(lang), expected, "{lang}");
        }
    }
}
