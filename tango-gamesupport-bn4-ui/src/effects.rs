//! What a mod card does, said.

use tango_gamesupport_bn4_dataview::rom::{
    PatchCard4Aura as A, PatchCard4Bug as B, PatchCard4Color as C, PatchCard4Effect as E, PatchCard4Panel as P,
    PatchCard4PetColor as PT, PatchCard4Shot, PatchCard4Soul as S,
};
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

/// A card's effect. `chip` names a battle chip, for the shots that are one.
pub fn effect(lang: &LanguageIdentifier, effect: E, chip: impl Fn(usize) -> String) -> String {
    let shot = |s: PatchCard4Shot| s.chip().map_or_else(|| shot(lang, s), &chip);
    match effect {
        E::None => "—".to_string(),
        E::MaxHp(n) => t!(lang, "mod-card-max-hp", amount = n as i64),
        E::BusterAttack(n) => t!(lang, "mod-card-buster-attack", level = n as i64 + 1),
        E::BButton(s) => t!(lang, "mod-card-b-button", shot = shot(s)),
        E::BCharge(s) => t!(lang, "mod-card-b-charge", shot = shot(s)),
        E::BLeft(s) => t!(lang, "mod-card-b-left", shot = shot(s)),
        E::CustomSlots(n) => t!(lang, "mod-card-custom", amount = n as i64),
        E::MegaFolder(n) => t!(lang, "mod-card-mega-folder", amount = n as i64),
        E::GigaFolder(n) => t!(lang, "mod-card-giga-folder", amount = n as i64),
        E::TripleSupporter => t!(lang, "mod-card-triple-supporter"),
        E::FullSynchro => t!(lang, "mod-card-full-synchro"),
        E::AllGuard => t!(lang, "mod-card-all-guard"),
        E::PanelStep(p) => {
            let panel = match p {
                P::Broken => "broken",
                P::Cracked => "cracked",
                P::Metal => "metal",
                P::Holy => "holy",
            };
            t!(lang, "mod-card-panel-step", panel = panel)
        }
        E::Aura(a) => {
            let aura = match a {
                A::Barrier100 => "barrier-100",
                A::Barrier200 => "barrier-200",
                A::LifeAura => "life-aura",
            };
            t!(lang, "mod-card-aura", aura = aura)
        }
        E::Soul(s) => {
            let soul = match s {
                S::Roll => "roll",
                S::Guts => "guts",
                S::Wind => "wind",
                S::Search => "search",
                S::Fire => "fire",
                S::Thunder => "thunder",
                S::Proto => "proto",
                S::Number => "number",
                S::Metal => "metal",
                S::Junk => "junk",
                S::Aqua => "aqua",
                S::Wood => "wood",
            };
            t!(lang, "mod-card-soul", soul = soul)
        }
        E::Color(c) => {
            let color = match c {
                C::Red => "red",
                C::Yellow => "yellow",
                C::White => "white",
                C::Green => "green",
            };
            t!(lang, "mod-card-color", color = color)
        }
        E::PetMenu(c) => {
            let color = match c {
                PT::Blue => "blue",
                PT::Pink => "pink",
                PT::Green => "green",
                PT::Black => "black",
            };
            t!(lang, "mod-card-pet-menu", color = color)
        }
    }
}

/// A shot that is no chip's.
fn shot(lang: &LanguageIdentifier, shot: PatchCard4Shot) -> String {
    let shot = match shot {
        PatchCard4Shot::ZapRing => "zap-ring",
        PatchCard4Shot::WaterGun => "water-gun",
        PatchCard4Shot::Flower => "flower",
        PatchCard4Shot::Reflect => "reflect",
        PatchCard4Shot::GutsMachineGun => "guts-machine-gun",
        PatchCard4Shot::RandomTrapChip => "trap",
        PatchCard4Shot::CrackedPanel => "cracked-panel",
        PatchCard4Shot::PoisonPanel => "poison-panel",
        PatchCard4Shot::GrassPanel => "grass-panel",
        PatchCard4Shot::IcePanel => "ice-panel",
        // (The rest are chips.)
        other => return format!("{other:?}"),
    };
    t!(lang, "mod-card-shot", shot = shot)
}

/// One of a card's bugs.
pub fn bug(lang: &LanguageIdentifier, bug: B) -> String {
    // (Only some languages say how strong an HP bug is.)
    let amount = if let B::Hp(n) = bug { n as i64 } else { 1 };
    let bug = match bug {
        B::Confused => "confused",
        B::AutoMove => "auto-move",
        B::Hp(_) => "hp",
        B::CustomHP => "custom-hp",
        B::CustomMinus1 => "custom-less",
        B::PoisonPanelStep => "poison-step",
    };
    t!(lang, "mod-card-bug", bug = bug, amount = amount)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Each has words of its own in every language: one no file has would be
    /// said as the last of its kind.
    #[test]
    fn every_effect_has_its_own_words() {
        use PatchCard4Shot as Shot;
        let panels = [P::Broken, P::Cracked, P::Metal, P::Holy];
        let auras = [A::Barrier100, A::Barrier200, A::LifeAura];
        let souls = [
            S::Roll,
            S::Guts,
            S::Wind,
            S::Search,
            S::Fire,
            S::Thunder,
            S::Proto,
            S::Number,
            S::Metal,
            S::Junk,
            S::Aqua,
            S::Wood,
        ];
        let colors = [C::Red, C::Yellow, C::White, C::Green];
        let menus = [PT::Blue, PT::Pink, PT::Green, PT::Black];
        let shots = [
            Shot::ZapRing,
            Shot::WaterGun,
            Shot::Flower,
            Shot::Reflect,
            Shot::GutsMachineGun,
            Shot::RandomTrapChip,
            Shot::CrackedPanel,
            Shot::PoisonPanel,
            Shot::GrassPanel,
            Shot::IcePanel,
            Shot::Cannon,
        ];
        let effects: Vec<E> = std::iter::empty()
            .chain(panels.map(E::PanelStep))
            .chain(auras.map(E::Aura))
            .chain(souls.map(E::Soul))
            .chain(colors.map(E::Color))
            .chain(menus.map(E::PetMenu))
            .chain(shots.map(E::BButton))
            .chain([E::BCharge(Shot::Cannon), E::BLeft(Shot::Cannon)])
            .chain([E::MaxHp(1000), E::BusterAttack(9), E::CustomSlots(2)])
            .chain([E::MegaFolder(2), E::GigaFolder(2)])
            .chain([E::TripleSupporter, E::FullSynchro, E::AllGuard])
            .collect();
        let bugs = [
            B::Confused,
            B::AutoMove,
            B::Hp(1),
            B::CustomHP,
            B::CustomMinus1,
            B::PoisonPanelStep,
        ];
        for lang in tango_library::lang::SUPPORTED_LANGS {
            let said = effects.iter().map(|e| effect(lang, *e, |id| format!("chip {id}")));
            let said: Vec<String> = said.chain(bugs.iter().map(|b| bug(lang, *b))).collect();
            assert!(!said.iter().any(|words| words.contains('⟦')), "{lang}: {said:?}");
            let own: HashSet<&String> = said.iter().collect();
            assert_eq!(own.len(), said.len(), "{lang}: {said:?}");
        }
    }

    #[test]
    fn amounts_are_put_in() {
        let lang = tango_library::lang::FALLBACK_LANG;
        let said = |e| effect(&lang, e, |id| format!("chip {id}"));
        assert_eq!(said(E::MaxHp(1000)), "Max HP +1000");
        assert_eq!(said(E::BusterAttack(9)), "Buster Attack 10");
        assert_eq!(said(E::BCharge(PatchCard4Shot::Cannon)), "B Charge chip 1");
        assert_eq!(bug(&unic_langid::langid!("ja-JP"), B::Hp(3)), "バトルHPバグ+3");
    }
}
