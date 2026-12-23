//! The single point where games are registered with the app.
//!
//! Every game Tango supports lives in its own `tango-gamesupport-<game>`
//! crate, which groups its variants and their localized strings into one
//! or more [`tango_gamesupport::Family`] values exported as `FAMILIES`.
//! The registration list below pairs these families with their optional
//! editors. It supplies [`FAMILIES`], the [`GAMES`] registry ([`detect`] /
//! [`find_by_family_and_variant`] / [`find_by_rom_info`]), and the
//! game-name localizer ([`family_str`] and the display helpers). Add games
//! here and forward their features through the frontend manifests.
//!
//! Game-name localization is deliberately separate from the app's general
//! `crate::i18n` path: each family owns its own Fluent bundle keyed by
//! *bare* names (`name`, `short`, `variant-<n>`, `match-type-<m>-<s>`,
//! `save-<template>`), so there's no `game-<family>` key prefix to keep in
//! sync — the family supplies the namespace.

use crate::rom::GameRef;
use std::collections::HashMap;
use std::sync::LazyLock;

use fluent_templates::fluent_bundle::concurrent::FluentBundle;
use fluent_templates::fluent_bundle::FluentResource;

pub use tango_gamesupport::{Family, Game, Region};

/// A game's families.
struct GameSupport {
    families: &'static [&'static Family],
}

macro_rules! register_games {
    (
        $(
            $feature:literal => $crate_name:ident $(:: $crate_rest:ident)*
        ),*
        $(,)?
    ) => {
        static SUPPORT: &[GameSupport] = &[
            $(
                #[cfg(feature = $feature)]
                GameSupport {
                    families: $crate_name $(:: $crate_rest)* ::FAMILIES,
                },
            )*
        ];
    };
}

// The sole registration list. A save goes to the first game here that takes
// it; the order pickers use is `picker_position`'s.
register_games! {
    "gamesupport-bn1" => tango_gamesupport_bn1,
    "gamesupport-exeoss" => tango_gamesupport_exeoss,
    "gamesupport-bn2" => tango_gamesupport_bn2,
    "gamesupport-bn3" => tango_gamesupport_bn3,
    "gamesupport-bn4" => tango_gamesupport_bn4,
    "gamesupport-exe45" => tango_gamesupport_exe45,
    "gamesupport-bn5" => tango_gamesupport_bn5,
    "gamesupport-bn5ds" => tango_gamesupport_bn5ds,
    "gamesupport-bn6" => tango_gamesupport_bn6,
    "gamesupport-bcc" => tango_gamesupport_bcc,
}

/// Every enabled family, in registration order.
pub static FAMILIES: LazyLock<Vec<&'static Family>> = LazyLock::new(|| {
    SUPPORT
        .iter()
        .flat_map(|support| support.families.iter().copied())
        .collect()
});

/// The flat game registry, derived from [`FAMILIES`].
pub static GAMES: LazyLock<Vec<GameRef>> = LazyLock::new(|| tango_gamesupport::games_of(&FAMILIES));

/// Identify a ROM dump against the registry. A dump trimmed below its
/// cart size is grown back to the full image in place — see
/// [`tango_gamesupport::detect`].
pub fn detect(rom: &mut Vec<u8>) -> Option<GameRef> {
    tango_gamesupport::detect(&GAMES, rom)
}

/// Look a registered game up by `(family, variant)`.
pub fn find_by_family_and_variant(family: &str, variant: u8) -> Option<GameRef> {
    tango_gamesupport::find_by_family_and_variant(&GAMES, family, variant)
}

/// Look a registered game up by ROM code + revision.
pub fn find_by_rom_info(code: &[u8; 4], revision: u8) -> Option<GameRef> {
    tango_gamesupport::find_by_rom_info(&GAMES, code, revision)
}

/// Why a replay side's recorded game can't be resolved for re-simulation.
#[derive(thiserror::Error, Debug)]
pub enum ReplaySideError {
    /// No registration for the recorded family/variant — the game's
    /// crate isn't compiled in, or the recording is from a build that
    /// knew games this one doesn't.
    #[error("unsupported game {family} v{variant}")]
    UnknownGame { family: String, variant: u32 },
    /// The family's simulation version has moved since the recording
    /// (or the recording is from a newer build). Either way the engine
    /// support isn't the one the match ran on.
    #[error("this recording's {family} simulation version ({recorded}) doesn't match this build's ({current})")]
    SimVersionMismatch {
        family: String,
        recorded: tango_match::SimVersion,
        current: tango_match::SimVersion,
    },
}

/// Resolve a replay side's recorded game info to its registration, for
/// re-simulating the recording.
///
/// A replay is re-simulated, not decoded, so playing one back on engine
/// support that has changed since it was recorded produces a different
/// match. `tango_match::Backend::sim_version` is the lever for that:
/// a breaking bump to it invalidates the games that changed and their existing
/// recordings, and nobody else's. This is the one place the recorded and
/// current versions are compared — every path that re-simulates a
/// replay (playback, stats, export, the library scan's filter) resolves
/// its sides through here.
pub fn find_for_replay_side(gi: &tango_replay::metadata::GameInfo) -> Result<GameRef, ReplaySideError> {
    let unknown = || ReplaySideError::UnknownGame {
        family: gi.rom_family.clone(),
        variant: gi.rom_variant,
    };
    let game = u8::try_from(gi.rom_variant)
        .ok()
        .and_then(|variant| find_by_family_and_variant(&gi.rom_family, variant))
        .ok_or_else(unknown)?;
    let recorded = gi.sim_version.clone().map(Into::into).unwrap_or_default();
    let current = game.pvp.sim_version();
    if !current.compatible(&recorded) {
        return Err(ReplaySideError::SimVersionMismatch {
            family: gi.rom_family.clone(),
            recorded,
            current,
        });
    }
    Ok(game)
}

// ---------- game-name localization (dedicated path, separate from i18n) ----------

/// Per-family Fluent bundles, one per `(family id, locale)`, built from
/// each enabled family's `translations`. Keyed by the family id (so a
/// borrowed `&str` family looks up directly) then by language.
static FAMILY_LOCALES: LazyLock<
    HashMap<&'static str, HashMap<unic_langid::LanguageIdentifier, FluentBundle<FluentResource>>>,
> = LazyLock::new(|| {
    let mut map: HashMap<&'static str, HashMap<unic_langid::LanguageIdentifier, FluentBundle<FluentResource>>> =
        HashMap::new();
    for family in FAMILIES.iter() {
        let by_lang = map.entry(family.id).or_default();
        for (lang_str, ftl) in family.translations {
            let Ok(lang) = lang_str.parse::<unic_langid::LanguageIdentifier>() else {
                continue;
            };
            // The fragments are checked in; on a partial parse keep
            // what parsed (a missing key just falls back).
            let res = match FluentResource::try_new(ftl.to_string()) {
                Ok(r) => r,
                Err((r, _errs)) => r,
            };
            let mut bundle = FluentBundle::new_concurrent(vec![lang.clone()]);
            // Plain strings, no placeholders — skip the bidi isolation
            // marks fluent wraps args in by default.
            bundle.set_use_isolating(false);
            let _ = bundle.add_resource(res);
            by_lang.insert(lang, bundle);
        }
    }
    map
});

/// Look the bare `key` up in `family`'s bundle for `lang`, falling back to
/// the en-US fragment. Returns `None` if the family/key isn't defined.
/// This is the dedicated game-string path — game names never go through
/// `crate::i18n::t_opt`.
pub fn family_str(family: &str, lang: &unic_langid::LanguageIdentifier, key: &str) -> Option<String> {
    fn get(bundle: &FluentBundle<FluentResource>, key: &str) -> Option<String> {
        let msg = bundle.get_message(key)?;
        let pattern = msg.value()?;
        let mut errors = vec![];
        let out = bundle.format_pattern(pattern, None, &mut errors);
        if !errors.is_empty() {
            return None;
        }
        Some(out.into_owned())
    }

    let by_lang = FAMILY_LOCALES.get(family)?;
    if let Some(bundle) = by_lang.get(lang) {
        if let Some(s) = get(bundle, key) {
            return Some(s);
        }
    }
    if *lang != crate::lang::FALLBACK_LANG {
        if let Some(bundle) = by_lang.get(&crate::lang::FALLBACK_LANG) {
            if let Some(s) = get(bundle, key) {
                return Some(s);
            }
        }
    }
    None
}

pub fn region_to_language(region: Region) -> unic_langid::LanguageIdentifier {
    match region {
        Region::US => unic_langid::langid!("en-US"),
        Region::JP => unic_langid::langid!("ja-JP"),
    }
}

/// Best-effort full display name (e.g. "Mega Man Battle Network 6:
/// Cybeast Gregar"). Looks up the family's `variant-<variant>` string;
/// falls back to the family `name`, then to "<family> v<variant>".
pub fn display_name(lang: &unic_langid::LanguageIdentifier, game: GameRef) -> String {
    let (family, variant) = game.family_and_variant();
    family_str(family, lang, &format!("variant-{variant}"))
        .or_else(|| family_str(family, lang, "name"))
        .unwrap_or_else(|| format!("{family} v{variant}"))
}

/// Short tag (e.g. "BN6") via the family's `short` string; falls back to
/// `<family> v<variant>` so unknowns still produce something identifying.
pub fn short_name(lang: &unic_langid::LanguageIdentifier, game: GameRef) -> String {
    let (family, variant) = game.family_and_variant();
    family_str(family, lang, "short").unwrap_or_else(|| format!("{family} v{variant}"))
}

/// Short *variant* tag (e.g. "White", "Blue Moon") via the family's
/// `variant-<variant>-short` string — the bare color/team name without
/// the series title, for disambiguating saves/templates within a family.
/// Falls back to the family short tag for single-variant families.
pub fn variant_short_name(lang: &unic_langid::LanguageIdentifier, game: GameRef) -> String {
    let (family, variant) = game.family_and_variant();
    family_str(family, lang, &format!("variant-{variant}-short")).unwrap_or_else(|| short_name(lang, game))
}

/// Localized match-type label for a (mode, subtype) pair (e.g.
/// "Single" / "Triple" / "Lightweight"). Falls back to "M.S" for
/// pairs the locale doesn't name.
pub fn match_type_name(
    lang: &unic_langid::LanguageIdentifier,
    family: &str,
    match_type: u8,
    match_subtype: u8,
) -> String {
    family_str(family, lang, &format!("match-type-{match_type}-{match_subtype}"))
        .unwrap_or_else(|| format!("{match_type}.{match_subtype}"))
}

/// All registered games belonging to a family (e.g. "bn3" → US White + US
/// Blue). The family string is region-specific (`exe3` JP vs `bn3` US
/// are distinct families), so the members differ only by color variant.
pub fn games_in_family(family: &str) -> impl Iterator<Item = GameRef> + '_ {
    GAMES
        .iter()
        .copied()
        .filter(move |g| g.family_and_variant().0 == family)
}

/// Best-effort family display name (e.g. "Mega Man Battle Network 3") via
/// the family's `name` string; falls back to the raw family string.
pub fn family_display_name(lang: &unic_langid::LanguageIdentifier, family: &str) -> String {
    family_str(family, lang, "name").unwrap_or_else(|| family.to_string())
}

/// The family's display name for a `(family, variant)` pair off the wire
/// or out of a recording, which may name a family this build has no
/// support for: then the raw pair, rather than pretending not to know
/// what the peer said.
pub fn family_display_name_or_raw(
    lang: &unic_langid::LanguageIdentifier,
    family: &str,
    variant: impl std::fmt::Display,
) -> String {
    family_str(family, lang, "name").unwrap_or_else(|| format!("{family} v{variant}"))
}

/// Resolve a (possibly persisted) family string to its `&'static`
/// form, or None if no game uses it. Lets restored config — owned
/// `String`s — drive the `&'static str` family state.
pub fn family_static(family: &str) -> Option<&'static str> {
    GAMES.iter().map(|g| g.family_and_variant().0).find(|f| *f == family)
}

/// The families as pickers list them, a row of six at a time.
const BN_ROW: [&str; 6] = ["bn1", "bn2", "bn3", "bn4", "bn5", "bn6"];
const EXE_ROW: [&str; 6] = ["exe1", "exe2", "exe3", "exe4", "exe5", "exe6"];
const OTHER_ROW: [&str; 6] = ["exe45", "bn5ds", "exe5ds", "exeoss", "bcc", "exebcgp"];

/// Where `family` goes in a picker, to sort by: the numbered games, the
/// Japanese ones first in Japanese, and then the rest. A family this build
/// doesn't know goes last.
pub fn picker_position(lang: &unic_langid::LanguageIdentifier, family: &str) -> usize {
    let rows = match lang.language.as_str() {
        "ja" => [EXE_ROW, BN_ROW, OTHER_ROW],
        _ => [BN_ROW, EXE_ROW, OTHER_ROW],
    };
    rows.iter().flatten().position(|f| *f == family).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pickers_place_every_family_with_the_languages_own_row_first() {
        let sorted = |lang| {
            let mut families: Vec<_> = FAMILIES.iter().map(|f| f.id).collect();
            families.sort_by_key(|f| picker_position(&lang, f));
            families
        };
        let listed = |rows: [[&'static str; 6]; 3]| -> Vec<_> {
            let known = |f: &&str| FAMILIES.iter().any(|family| family.id == *f);
            rows.into_iter().flatten().filter(known).collect()
        };
        // (A family with no place would be over and above these.)
        let (en, ja) = (unic_langid::langid!("en-US"), unic_langid::langid!("ja-JP"));
        assert_eq!(sorted(en), listed([BN_ROW, EXE_ROW, OTHER_ROW]));
        assert_eq!(sorted(ja), listed([EXE_ROW, BN_ROW, OTHER_ROW]));
    }

    #[test]
    fn every_game_round_trips_through_its_family_and_rom_identity() {
        let mut families = std::collections::HashSet::new();
        for family in FAMILIES.iter() {
            assert!(families.insert(family.id), "duplicate family {}", family.id);
            for &game in family.games {
                assert!(std::ptr::eq(game.family, *family));
                assert_eq!(find_by_family_and_variant(family.id, game.variant), Some(game));
                assert_eq!(find_by_rom_info(game.rom_code, game.revision), Some(game));
            }
        }
        assert_eq!(
            GAMES.len(),
            FAMILIES.iter().map(|family| family.games.len()).sum::<usize>()
        );
    }
}
