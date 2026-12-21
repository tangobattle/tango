//! BN5 DS's party: the two navis a file brings along, and the programs each
//! carries. Enter on a slot's navi picks who it fields; a slot's last row
//! takes the programs list's next one, which goes on that slot's navi. The
//! cross the file brings, and which of the cartridge's files is played,
//! are picked where other games pick their navi.

use super::*;
use tango_gamesupport_bn5ds_dataview::build::PartycustViolation;
use tango_gamesupport_bn5ds_dataview::edit::{
    AddPartyProgram, ClearPartySlot, PlayFile, RemovePartyProgram, SetCross, SetPartyNavi,
};
use tango_gamesupport_bn5ds_dataview::rom::PartyProgramKind;
use tango_gamesupport_bn5ds_dataview::save::{Cross, Save, NUM_TEAM_SLOTS};
use tango_gamesupport_bn5ds_dataview::NUM_PARTY_PROGRAMS;

fn game(edit: impl tango_gamesupport_common_dataview::model::edit::GameEdit + 'static) -> Edit {
    Edit::Game(std::sync::Arc::new(edit))
}

pub(super) fn set_cross(cross: Cross) -> Edit {
    game(SetCross(cross))
}

pub(super) fn play_file(slot: u8) -> Edit {
    game(PlayFile(slot))
}

pub(super) fn set_member(slot: usize, navi: Option<usize>) -> Edit {
    game(SetPartyNavi { slot, navi })
}

pub(super) fn add(slot: usize, program: usize) -> Edit {
    game(AddPartyProgram { slot, program })
}

pub(super) fn remove(slot: usize, at: usize) -> Edit {
    game(RemovePartyProgram { slot, at })
}

pub(super) fn clear(slot: usize) -> Edit {
    game(ClearPartySlot(slot))
}

/// The cartridge's file being played, when the save is BN5 DS's.
pub(super) fn file(model: &SaveModel) -> Option<&Save> {
    build_view::bn5ds_of(model).map(|(save, _)| save)
}

/// The crosses a file can bring: plain MegaMan, its team's BassCross, and
/// SolCross. Named the way the cartridge names them.
fn crosses(model: &SaveModel, file: &Save) -> Vec<(Cross, String)> {
    let cart = build_view::bn5ds_of(model).map(|(_, a)| a);
    [Cross::None, Cross::bass_for(file.team()), Cross::Sol]
        .into_iter()
        .map(|cross| {
            let name = cart
                .and_then(|c| c.cross_name(cross))
                .unwrap_or_else(|| format!("Cross #{}", cross.raw()));
            (cross, name)
        })
        .collect()
}

/// Whether `a` is the cross `b` is, the two BassCrosses being one.
fn same(a: Cross, b: Cross) -> bool {
    a == b || (a.is_bass() && b.is_bass())
}

pub(super) fn cross_name(model: &SaveModel, file: &Save) -> String {
    let all = crosses(model, file);
    let now = file.cross();
    all.iter()
        .find(|(c, _)| same(*c, now))
        .or(all.first())
        .map(|(_, name)| name.clone())
        .unwrap_or_default()
}

pub(super) fn cross_choices(model: &SaveModel, file: &Save) -> (Vec<Cross>, Vec<PickRow>, usize) {
    let all = crosses(model, file);
    let now = file.cross();
    let on = all.iter().position(|(c, _)| same(*c, now)).unwrap_or(0);
    let rows = all
        .iter()
        .map(|(c, name)| PickRow {
            text: name.as_str().into(),
            on: same(*c, now),
            enabled: true,
            ..Default::default()
        })
        .collect();
    (all.into_iter().map(|(c, _)| c).collect(), rows, on)
}

/// Who party slot `slot` can field: nobody, or a navi the file recruited
/// that the other slot doesn't.
pub(super) fn member_choices(
    lang: &LanguageIdentifier,
    model: &SaveModel,
    file: &Save,
    slot: usize,
) -> (Vec<Option<usize>>, Vec<PickRow>, usize) {
    let party = file.view_party();
    let now = party.navi(slot);
    let held: Vec<usize> = (0..NUM_TEAM_SLOTS)
        .filter(|&other| other != slot)
        .filter_map(|other| party.navi(other))
        .collect();
    let mut choices = vec![None];
    choices.extend(party.choices().into_iter().filter(|n| !held.contains(n)).map(Some));
    let rows = choices
        .iter()
        .map(|navi| PickRow {
            text: match navi {
                Some(navi) => build_view::navi_name(model, *navi),
                None => t!(lang, "bn5ds-team-none"),
            }
            .into(),
            on: *navi == now,
            enabled: true,
            ..Default::default()
        })
        .collect();
    let on = choices.iter().position(|n| *n == now).unwrap_or(0);
    (choices, rows, on)
}

fn program_name(model: &SaveModel, index: usize) -> String {
    build_view::bn5ds_of(model)
        .and_then(|(_, cart)| cart.party_program(index))
        .and_then(|p| p.name())
        .unwrap_or_else(|| format!("#{index}"))
}

/// What the gauge paints a program's blocks, and its row's mark: one
/// color per family, read off the cart's kind byte. The four are the
/// game's own panel's, sampled from it (the cart keeps them in a palette
/// nothing indexes by kind).
fn program_color(model: &SaveModel, index: usize) -> slint::Color {
    let kind = build_view::bn5ds_of(model)
        .and_then(|(_, cart)| cart.party_program(index))
        .and_then(|p| p.kind());
    let [r, g, b] = match kind {
        Some(PartyProgramKind::MaxHp) => [0xfb, 0x30, 0x20],
        Some(PartyProgramKind::Attack) => [0xfb, 0xfb, 0x20],
        Some(PartyProgramKind::ChipAttack) => [0x49, 0xa2, 0xfb],
        Some(PartyProgramKind::Special) | None => [0xfb, 0xfb, 0xfb],
    };
    slint::Color::from_rgb_u8(r, g, b)
}

fn program_cost(model: &SaveModel, index: usize) -> u8 {
    build_view::bn5ds_of(model)
        .and_then(|(_, cart)| cart.party_program(index))
        .map_or(0, |p| p.cost())
}

pub(super) fn show(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, editing: &mut Editing) {
    let Some((save, cart)) = build_view::bn5ds_of(model) else {
        return;
    };
    let party = save.view_party();
    let bad = tango_gamesupport_bn5ds_dataview::build::partycust_violations(save, cart);
    let mut rows = vec![];
    let mut lefts = vec![];
    for slot in 0..NUM_TEAM_SLOTS {
        let navi = party.navi(slot);
        let (cost, capacity) = (party.cost(slot, cart), party.capacity(slot, cart));
        rows.push(EditRow {
            title: true,
            place: (slot + 1).to_string().into(),
            icon: navi
                .and_then(|n| model.assets.navi(n))
                .map(|n| build_view::picture(&build_view::crop_emblem(n.emblem())))
                .unwrap_or_default(),
            name: match navi {
                Some(navi) => build_view::navi_name(model, navi),
                None => t!(lang, "bn5ds-team-none"),
            }
            .into(),
            side: navi.map(|_| format!("{cost} / {capacity}")).unwrap_or_default().into(),
            bad: cost > capacity,
            picked: navi.is_some() && editing.party_slot == slot,
            ..Default::default()
        });
        lefts.push(Left::Member(slot));
        if navi.is_none() {
            continue;
        }
        for (at, program) in party.programs(slot, cart).into_iter().enumerate() {
            rows.push(EditRow {
                swatch: program_color(model, program),
                name: program_name(model, program).into(),
                side: program_cost(model, program).to_string().into(),
                bad: bad.iter().any(|v| v.slot == slot && v.at == at),
                ..Default::default()
            });
            lefts.push(Left::PartyProgram { slot, at, program });
        }
        // (Where the next one goes.)
        rows.push(EditRow {
            name: format!("+ {}", t!(lang, "bn5ds-partycust-add")).into(),
            off: true,
            ..Default::default()
        });
        lefts.push(Left::PartyEnd(slot));
    }
    editing.lefts = lefts;
    view.set_left(list(rows));
    view.set_left_title(t!(lang, "save-tab-party").into());
    view.set_left_count("".into());
    view.set_left_short(false);
    view.set_counts(list(vec![]));

    // The programs the slot can take.
    let slot = editing.party_slot.min(NUM_TEAM_SLOTS - 1);
    let search = editing.search.to_lowercase();
    let mut programs: Vec<(usize, String)> = (0..NUM_PARTY_PROGRAMS)
        .filter(|&i| cart.party_program(i).is_some())
        .map(|i| (i, program_name(model, i)))
        .filter(|(_, name)| search.is_empty() || name.to_lowercase().contains(&search))
        .collect();
    if editing.sort() == Sort::Name {
        programs.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    }
    let rows = programs.iter().map(|(i, name)| EditRow {
        swatch: program_color(model, *i),
        name: name.as_str().into(),
        side: program_cost(model, *i).to_string().into(),
        off: !party.can_add_party_program(slot, cart, *i),
        ..Default::default()
    });
    view.set_right(list(rows.collect()));
    view.set_right_title(t!(lang, "edit-programs").into());
    editing.entries = programs.into_iter().map(|(i, _)| Entry::PartyProgram(i)).collect();
}

/// What program `index` does, beside the lists.
pub(super) fn program_detail(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, index: usize) {
    let program = build_view::bn5ds_of(model).and_then(|(_, cart)| cart.party_program(index));
    view.set_detail_name(program_name(model, index).into());
    view.set_detail_code("".into());
    view.set_detail_image(Image::default());
    view.set_detail_text(
        program
            .as_ref()
            .and_then(|p| p.description())
            .map(|d| build_view::one_line(&d))
            .unwrap_or_default()
            .into(),
    );
    let cost = program.map_or(0, |p| p.cost());
    view.set_detail_facts(list(vec![fact(t!(lang, "edit-cost"), cost.to_string())]));
    view.set_detail_gauge(list(vec![]));
}

/// Why a program a member carries breaks the party's rules.
fn violation_text(lang: &LanguageIdentifier, cost: u8, violation: &PartycustViolation) -> String {
    crate::violations::party_reason(lang, Some(cost), violation.kind)
}

/// What the left row the focus is on is.
pub(super) fn left_detail(lang: &LanguageIdentifier, view: &EditView, model: &SaveModel, left: Option<&Left>) {
    match left {
        Some(Left::PartyProgram { slot, at, program }) => {
            program_detail(lang, view, model, *program);
            // (What is wrong with it, under what it does.)
            let Some((save, cart)) = build_view::bn5ds_of(model) else {
                return;
            };
            let cost = program_cost(model, *program);
            let mut text = view.get_detail_text().to_string();
            for violation in tango_gamesupport_bn5ds_dataview::build::partycust_violations(save, cart)
                .iter()
                .filter(|v| v.slot == *slot && v.at == *at)
            {
                text.push_str("\n\n");
                text.push_str(&violation_text(lang, cost, violation));
            }
            view.set_detail_text(text.trim_start().into());
        }
        Some(Left::Member(slot) | Left::PartyEnd(slot)) => {
            let navi = file(model).and_then(|f| f.view_party().navi(*slot));
            view.set_detail_name(
                match navi {
                    Some(navi) => build_view::navi_name(model, navi),
                    None => t!(lang, "bn5ds-team-none"),
                }
                .into(),
            );
            view.set_detail_code("".into());
            view.set_detail_text("".into());
            view.set_detail_image(
                navi.and_then(|n| model.assets.navi(n))
                    .map(|n| build_view::picture(&build_view::crop_emblem(n.emblem())))
                    .unwrap_or_default(),
            );
            // The numbers its PARTY STATUS card shows (the record keeps
            // ATTACK from 0, the card from 1), and the gauge its programs
            // fill, as the CUSTOM panel draws it.
            let (facts, gauge) = match (navi, build_view::bn5ds_of(model)) {
                (Some(navi), Some((save, cart))) => {
                    let party = save.view_party();
                    let (cost, capacity) = (party.cost(*slot, cart), party.capacity(*slot, cart));
                    let facts = vec![
                        fact(t!(lang, "navi-base-hp"), save.navi_hp(navi).to_string()),
                        fact(
                            t!(lang, "navi-buster-attack"),
                            (save.partycust_bonus(navi).attack + 1).to_string(),
                        ),
                        fact(
                            t!(lang, "bn5ds-chip-attack"),
                            save.navi_chip_attack(navi, cart).to_string(),
                        ),
                        fact(t!(lang, "edit-cost"), format!("{cost} / {capacity}")),
                    ];
                    let mut gauge: Vec<slint::Color> = party
                        .programs(*slot, cart)
                        .into_iter()
                        .flat_map(|p| std::iter::repeat_n(program_color(model, p), program_cost(model, p) as usize))
                        .collect();
                    // (As the game's panel, it holds what can be carried;
                    // more is the member's row's red.)
                    gauge.resize(capacity as usize, slint::Color::default());
                    (facts, gauge)
                }
                _ => (vec![], vec![]),
            };
            view.set_detail_facts(list(facts));
            view.set_detail_gauge(list(gauge));
        }
        _ => {
            view.set_detail_name("".into());
            view.set_detail_code("".into());
            view.set_detail_text("".into());
            view.set_detail_image(Image::default());
            view.set_detail_facts(list(vec![]));
            view.set_detail_gauge(list(vec![]));
        }
    }
}
