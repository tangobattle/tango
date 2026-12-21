//! BN4's mod cards: six slots, 0A to 0F, each taking only the cards made
//! for it. A card goes into its own slot (taking out what was there), and
//! a card in can be turned off without being taken out.

use super::*;
use tango_gamesupport_bn4_dataview::edit::PatchCard4Edit;
use tango_gamesupport_bn4_dataview::rom::{
    PatchCard4Aura as A, PatchCard4Bug as B, PatchCard4Color as C, PatchCard4Effect as E, PatchCard4Info,
    PatchCard4Panel as P, PatchCard4PetColor as PT, PatchCard4Soul as S,
};

fn game(edit: PatchCard4Edit) -> Edit {
    Edit::Game(std::sync::Arc::new(edit))
}

pub(super) fn clear() -> Edit {
    game(PatchCard4Edit::ClearAll)
}

pub(super) fn add(id: usize) -> Edit {
    game(PatchCard4Edit::AddCard { id })
}

pub(super) fn remove(slot: usize) -> Edit {
    game(PatchCard4Edit::RemoveCard { slot })
}

pub(super) fn toggle(slot: usize) -> Edit {
    game(PatchCard4Edit::ToggleCard { slot })
}

/// The slot card `id` goes in.
pub(super) fn slot_of(model: Option<&SaveModel>, id: usize) -> Option<usize> {
    let (_, assets) = build_view::bn4_of(model?)?;
    assets.patch_card4(id).map(|c| c.slot as usize)
}

pub(super) fn show(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, editing: &mut Editing) {
    let Some((save, assets)) = build_view::bn4_of(model) else {
        return;
    };
    let bad: std::collections::HashSet<usize> =
        tango_gamesupport_bn4_dataview::build::patch_card4_violations(save, assets)
            .into_iter()
            .map(|v| v.slot)
            .collect();
    let cards = save.view_patch_card4s();
    let mut filled = 0;
    let rows = build_view::CARD4_SLOTS.iter().enumerate().map(|(slot, label)| {
        let card = cards.patch_card(slot);
        filled += card.is_some() as i64;
        EditRow {
            place: (*label).into(),
            name: match &card {
                Some(card) => build_view::card4_name(assets, card.id),
                None => t!(lang, "patch-card4-none"),
            }
            .into(),
            side: card
                .as_ref()
                .and_then(|c| assets.patch_card4(c.id))
                .map(|i| effect_label(i.effect))
                .unwrap_or_default()
                .into(),
            note: match &card {
                Some(c) if !c.enabled => t!(lang, "edit-off"),
                _ => String::new(),
            }
            .into(),
            off: !card.is_some_and(|c| c.enabled),
            bad: bad.contains(&slot),
            ..Default::default()
        }
    });
    let rows: Vec<EditRow> = rows.collect();
    view.set_left(list(rows));
    view.set_left_title(t!(lang, "save-tab-patch-cards").into());
    view.set_left_count(t!(lang, "patch-card-edit-count", count = filled).into());
    view.set_left_short(false);
    view.set_counts(list(vec![]));

    // Every card, by the slot it goes in.
    let search = editing.search.to_lowercase();
    let mut ids: Vec<(usize, PatchCard4Info)> = (0..assets.num_patch_card4s())
        .filter_map(|id| Some((id, assets.patch_card4(id)?)))
        .filter(|(_, info)| (info.slot as usize) < build_view::CARD4_SLOTS.len())
        .filter(|(id, info)| search.is_empty() || card_name(info, *id).to_lowercase().contains(&search))
        .collect();
    match editing.sort() {
        Sort::Name => ids.sort_by(|a, b| card_name(&a.1, a.0).cmp(&card_name(&b.1, b.0)).then(a.0.cmp(&b.0))),
        _ => ids.sort_by_key(|(id, info)| (info.slot, *id)),
    }
    let installed: Vec<Option<usize>> = (0..build_view::CARD4_SLOTS.len())
        .map(|slot| cards.patch_card(slot).map(|c| c.id))
        .collect();
    let rows = ids.iter().map(|(id, info)| EditRow {
        place: build_view::CARD4_SLOTS[info.slot as usize].into(),
        name: format!("{id:03} {}", card_name(info, *id)).into(),
        side: effect_label(info.effect).into(),
        // (The one in now.)
        picked: installed.get(info.slot as usize).copied().flatten() == Some(*id),
        ..Default::default()
    });
    view.set_right(list(rows.collect()));
    view.set_right_title(t!(lang, "edit-cards").into());
    editing.entries = ids.into_iter().map(|(id, _)| Entry::Card4(id)).collect();
}

fn card_name(info: &PatchCard4Info, id: usize) -> String {
    match info.name {
        "" => format!("#{id}"),
        name => name.to_string(),
    }
}

/// What card `id` is, beside the lists.
pub(super) fn detail(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, id: usize) {
    let Some((_, assets)) = build_view::bn4_of(model) else {
        return;
    };
    let info = assets.patch_card4(id);
    view.set_detail_name(
        info.as_ref()
            .map_or_else(|| format!("#{id}"), |i| card_name(i, id))
            .into(),
    );
    view.set_detail_code("".into());
    view.set_detail_image(Image::default());
    let mut text = info.as_ref().map(|i| effect_label(i.effect)).unwrap_or_default();
    if let Some(bugs) = info.as_ref().and_then(|i| bugs_label(i.bugs)) {
        text = format!("{text}\n{bugs}");
    }
    view.set_detail_text(text.into());
    let slot = info.map(|i| build_view::CARD4_SLOTS.get(i.slot as usize).copied().unwrap_or("?"));
    view.set_detail_facts(list(
        slot.map(|s| vec![fact(t!(lang, "edit-slot"), s.to_string())])
            .unwrap_or_default(),
    ));
}

/// What slot `slot` holds, beside the lists.
pub(super) fn slot_detail(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, slot: usize) {
    let card = build_view::bn4_of(model).and_then(|(save, _)| save.view_patch_card4s().patch_card(slot));
    match card {
        Some(card) => detail(lang, view, model, card.id),
        None => {
            view.set_detail_name(t!(lang, "patch-card4-none").into());
            view.set_detail_code("".into());
            view.set_detail_text("".into());
            view.set_detail_image(Image::default());
            view.set_detail_facts(list(vec![]));
        }
    }
}

/// A card's effect, said (in English only: the game's own terms).
fn effect_label(effect: E) -> String {
    match effect {
        E::None => "—".to_string(),
        E::PetMenu(c) => format!(
            "{} PET menu",
            match c {
                PT::Blue => "Blue",
                PT::Pink => "Pink",
                PT::Green => "Green",
                PT::Black => "Black",
            }
        ),
        E::MaxHp(n) => format!("Max HP +{n}"),
        E::BusterAttack(n) => format!("Buster Attack {}", n as u16 + 1),
        E::BButton(s) => format!("B Button {s:?}"),
        E::BCharge(s) => format!("B Charge {s:?}"),
        E::BLeft(s) => format!("B + ← {s:?}"),
        E::CustomSlots(n) => format!("Custom +{n}"),
        E::MegaFolder(n) => format!("Mega Chip +{n}"),
        E::GigaFolder(n) => format!("Giga Chip +{n}"),
        E::TripleSupporter => "Triple Supporter".to_string(),
        E::PanelStep(p) => format!(
            "{} Panel Step",
            match p {
                P::Broken => "Broken",
                P::Cracked => "Cracked",
                P::Metal => "Metal",
                P::Holy => "Holy",
            }
        ),
        E::FullSynchro => "Full Synchro".to_string(),
        E::Aura(a) => match a {
            A::Barrier100 => "Barrier 100",
            A::Barrier200 => "Barrier 200",
            A::LifeAura => "LifeAura",
        }
        .to_string(),
        E::Soul(s) => format!(
            "{} Soul",
            match s {
                S::Roll => "Roll",
                S::Guts => "Guts",
                S::Wind => "Wind",
                S::Search => "Search",
                S::Fire => "Fire",
                S::Thunder => "Thunder",
                S::Proto => "Proto",
                S::Number => "Number",
                S::Metal => "Metal",
                S::Junk => "Junk",
                S::Aqua => "Aqua",
                S::Wood => "Wood",
            }
        ),
        E::Color(c) => format!(
            "{} MegaMan",
            match c {
                C::Red => "Red",
                C::Yellow => "Yellow",
                C::White => "White",
                C::Green => "Green",
            }
        ),
        E::AllGuard => "All Guard".to_string(),
    }
}

/// A card's bugs, said, if it has any.
fn bugs_label(bugs: &[B]) -> Option<String> {
    if bugs.is_empty() {
        return None;
    }
    let said: Vec<&str> = bugs
        .iter()
        .map(|b| match b {
            B::Confused => "Start battle Confused",
            B::AutoMove => "Auto-move forward",
            B::Hp(_) => "HP Bug",
            B::CustomHP => "Custom HP Bug",
            B::CustomMinus1 => "Custom −1",
            B::PoisonPanelStep => "Poison Panel Step",
        })
        .collect();
    Some(said.join(" & "))
}
