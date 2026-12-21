//! Saying what in a build breaks its game's rules, a line each.

use tango_i18n::t;
use unic_langid::LanguageIdentifier;

/// "What: why", or only why when there's no what.
pub fn said(lang: &LanguageIdentifier, subject: &str, reason: String) -> String {
    if subject.is_empty() {
        reason
    } else {
        t!(lang, "build-violation", subject = subject.to_string(), reason = reason)
    }
}

/// Findings, grouped by what's wrong with them, in the order first met.
pub fn grouped<K: PartialEq, T>(findings: impl IntoIterator<Item = (K, T)>) -> Vec<(K, Vec<T>)> {
    let mut groups: Vec<(K, Vec<T>)> = vec![];
    for (kind, finding) in findings {
        match groups.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, group)) => group.push(finding),
            None => groups.push((kind, vec![finding])),
        }
    }
    groups
}

/// Names, each once, joined.
pub fn named(names: impl IntoIterator<Item = String>) -> String {
    let mut seen = vec![];
    for name in names {
        if !seen.contains(&name) {
            seen.push(name);
        }
    }
    seen.join(", ")
}
