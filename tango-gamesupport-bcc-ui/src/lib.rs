//! Battle Chip Challenge's program deck: its navi, nine programs wired in a
//! run, and the R and L programs that slot in. In the editor, Enter on a
//! slot, then on a program (or, for the navi's slot, a navi) from the list
//! puts it there; what would break the deck's rules can't be chosen.

use std::collections::HashSet;
use tango_gamesupport_bcc_dataview::build::{self, DeckViolation, DeckViolationKind};
use tango_gamesupport_bcc_dataview::rom::Assets;
use tango_gamesupport_bcc_dataview::save::{Save, DECK_SLOTS, NAVI_CHIP_IDS, NAVI_SLOT, PROGRAM_CHIP_IDS};
use tango_gamesupport_common_dataview::model::{ChipEdit, Edit, SaveModel};
use tango_gamesupport_common_dataview::save::{Chip, ChipCode};
use tango_gamesupport_common_ui::rows::{chip_detail, chip_line, chip_name, list};
use tango_gamesupport_common_ui::words::{grouped, named, said};
use tango_gamesupport_common_ui::{BuildCount, BuildData, BuildLine, BuildPage, EditRow};
use tango_gamesupport_common_ui::{Detail, GameUi, Lists, OwnLists, OwnTab, Row, State, Tab, Then};
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

/// The library's Rust (`ui/lib.slint`): the window refers to what it
/// shares through here.
pub mod markup {
    slint::include_modules!();
}

/// The triggers' slots, after the nine of the wired run.
const R_SLOT: usize = 9;

/// Battle Chip Challenge's UI over `model`, if its save is the game's.
pub fn open(model: &SaveModel) -> Option<Box<dyn GameUi + '_>> {
    let save: &Save = model.save.as_any().downcast_ref()?;
    let assets: &Assets = model.assets.underlying_any().downcast_ref()?;
    let view = model.save.view_chips()?;
    let deck = view.equipped_folder_index();
    let chip = |slot| {
        let chip = view.chip(deck, slot)?;
        Some((chip.id, assets.chip_info(chip.id).map(|i| i.mb()).unwrap_or(0)))
    };
    let navi = chip(NAVI_SLOT);
    Some(Box::new(ProgramDeck {
        model,
        save,
        assets,
        navi,
        chips: (0..DECK_SLOTS).map(chip).collect(),
        capacity: navi.map(|(_, mb)| mb as u32 + save.mb_capacity_bonus(deck) as u32),
        slot_in: save.slot_in_max(deck),
    }))
}

struct ProgramDeck<'a> {
    model: &'a SaveModel,
    save: &'a Save,
    assets: &'a Assets,
    navi: Option<(usize, u16)>,
    /// Each slot's chip and what it costs.
    chips: Vec<Option<(usize, u16)>>,
    capacity: Option<u32>,
    slot_in: u32,
}

/// What the programs are sorted by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Id,
    Name,
    Attack,
    Hp,
    Speed,
    Mb,
}

const SORTS: [Sort; 6] = [Sort::Id, Sort::Name, Sort::Attack, Sort::Hp, Sort::Speed, Sort::Mb];

/// The slot on row `row` of the left list: the navi's first.
fn slot_on(row: usize) -> Option<usize> {
    match row {
        0 => Some(NAVI_SLOT),
        row if row <= DECK_SLOTS => Some(row - 1),
        _ => None,
    }
}

/// The row slot `slot` is on.
fn row_of(slot: usize) -> usize {
    if slot == NAVI_SLOT {
        0
    } else {
        slot + 1
    }
}

fn label(slot: usize) -> String {
    match slot {
        R_SLOT => "R".to_string(),
        slot if slot > R_SLOT => "L".to_string(),
        slot => (slot + 1).to_string(),
    }
}

/// Why a program can't sit in the deck.
fn reason(lang: &LanguageIdentifier, kind: DeckViolationKind) -> String {
    match kind {
        DeckViolationKind::ChipIllegalForProgramDeck => t!(lang, "build-violation-chip-illegal-for-program-deck"),
        DeckViolationKind::ProgramDeckExceedsMemory { used, limit } => t!(
            lang,
            "build-violation-program-deck-exceeds-memory",
            used = used as i64,
            limit = limit as i64
        ),
        DeckViolationKind::SlotInChipExceedsMemory { used, limit } => t!(
            lang,
            "build-violation-slot-in-chip-exceeds-memory",
            used = used as i64,
            limit = limit as i64
        ),
    }
}

impl ProgramDeck<'_> {
    /// The navi's slot, then the others, and what is in each.
    fn slots(&self) -> impl Iterator<Item = (usize, Option<(usize, u16)>)> + '_ {
        std::iter::once((NAVI_SLOT, self.navi)).chain(self.chips.iter().copied().enumerate())
    }

    /// What the run's programs cost.
    fn used(&self) -> u32 {
        self.chips[..R_SLOT].iter().flatten().map(|(_, mb)| *mb as u32).sum()
    }

    /// The slot the list's next program goes in: the one chosen, or the
    /// first with nothing in it.
    fn target(&self, state: &State) -> Option<usize> {
        state.slot.or_else(|| self.chips.iter().position(Option::is_none))
    }

    /// The deck's MB: what the run uses of what the navi allows, and what R
    /// and L may each cost.
    fn counts(&self, lang: &LanguageIdentifier) -> Vec<BuildCount> {
        let used = self.used();
        vec![
            BuildCount {
                text: match self.capacity {
                    Some(capacity) => t!(lang, "deck-mb", used = used as i64, capacity = capacity as i64),
                    None => t!(lang, "deck-mb-uncapped", used = used as i64),
                }
                .into(),
                over: self.capacity.is_some_and(|capacity| used > capacity),
            },
            BuildCount {
                text: t!(lang, "deck-slot-in", max = self.slot_in as i64).into(),
                over: false,
            },
        ]
    }

    /// What is wrong with the chip in a slot.
    fn wrong(&self, slot: usize) -> Vec<DeckViolationKind> {
        build::violations(self.save, self.assets)
            .into_iter()
            .filter_map(|v| match v {
                DeckViolation::Chip { slot: at, kind, .. } if at == slot => Some(kind),
                _ => None,
            })
            .collect()
    }

    /// The deck's cards, as `deck.slint` lays them out: the navi's, then
    /// those of the run's nine slots, R's and L's.
    fn cards(&self, lang: &LanguageIdentifier) -> Vec<BuildLine> {
        let bad: HashSet<usize> = build::violations(self.save, self.assets)
            .into_iter()
            .map(|v| match v {
                DeckViolation::MissingNavi => NAVI_SLOT,
                DeckViolation::Chip { slot, .. } => slot,
            })
            .collect();
        self.slots()
            .map(|(slot, chip)| {
                let mut line = chip_line(lang, self.model, chip.map(|(id, _)| id));
                // (The navi's is marked, not numbered: `deck.slint` draws the mark in the number's place.)
                line.place = match slot {
                    NAVI_SLOT => " ".into(),
                    slot => label(slot).into(),
                };
                line.note = chip.map(|(_, mb)| format!("{mb} MB")).unwrap_or_default().into();
                line.chip.flagged = bad.contains(&slot);
                line
            })
            .collect()
    }
}

impl GameUi for ProgramDeck<'_> {
    fn key(&self) -> &'static str {
        env!("CARGO_PKG_NAME")
    }

    /// Only the program deck.
    fn tabs(&self) -> Vec<Tab> {
        vec![Tab::Own]
    }

    fn own(&self) -> Option<&dyn OwnTab> {
        Some(self)
    }

    fn own_lists(&self) -> Option<&dyn OwnLists> {
        Some(self)
    }
}

impl OwnTab for ProgramDeck<'_> {
    fn title(&self, lang: &LanguageIdentifier) -> String {
        t!(lang, "save-tab-program-deck")
    }

    fn show(&self, lang: &LanguageIdentifier, data: &mut BuildData) {
        data.counts = list(self.counts(lang));
        data.left = list(self.cards(lang));
        data.page = BuildPage::Own;
    }

    fn text(&self, lang: &LanguageIdentifier) -> String {
        let mut out = String::new();
        if let Some((id, _)) = self.navi {
            out.push_str(&format!("Navi\t{}\n", chip_name(lang, self.model, id)));
        }
        for (slot, chip) in self.chips.iter().enumerate() {
            if let Some((id, mb)) = chip {
                let name = chip_name(lang, self.model, *id);
                out.push_str(&format!("{}\t{name}\t{mb}MB\n", label(slot)));
            }
        }
        match self.capacity {
            Some(capacity) => out.push_str(&format!("\t\t{}/{capacity}MB\n", self.used())),
            None => out.push_str(&format!("\t\t{}MB\n", self.used())),
        }
        out.push_str(&format!("Slot-in\t\t{}MB\n", self.slot_in));
        out
    }

    fn broken(&self) -> bool {
        !build::violations(self.save, self.assets).is_empty()
    }

    fn problems(&self, lang: &LanguageIdentifier) -> Vec<String> {
        let found = build::violations(self.save, self.assets);
        let mut out = vec![];
        if found.iter().any(|v| matches!(v, DeckViolation::MissingNavi)) {
            out.push(t!(lang, "build-violation-program-deck-missing-navi"));
        }
        let mut chips: Vec<_> = found
            .iter()
            .filter_map(|v| match v {
                DeckViolation::Chip { slot, id, kind } => Some((*id, *slot, *kind)),
                DeckViolation::MissingNavi => None,
            })
            .collect();
        chips.sort_by_key(|(id, slot, _)| (*id, *slot));
        for (kind, ids) in grouped(chips.into_iter().map(|(id, _, kind)| (kind, id))) {
            let subject = named(ids.into_iter().map(|id| chip_name(lang, self.model, id)));
            out.push(said(lang, &subject, reason(lang, kind)));
        }
        out
    }
}

impl OwnLists for ProgramDeck<'_> {
    fn drawn(&self) -> bool {
        true
    }

    fn sorts(&self, lang: &LanguageIdentifier) -> Vec<String> {
        SORTS
            .iter()
            .map(|sort| match sort {
                Sort::Id => t!(lang, "folder-sort-id"),
                Sort::Name => t!(lang, "folder-sort-name"),
                Sort::Attack => t!(lang, "folder-sort-ap"),
                Sort::Hp => t!(lang, "folder-sort-hp"),
                Sort::Speed => t!(lang, "folder-sort-sp"),
                Sort::Mb => t!(lang, "folder-sort-mb"),
            })
            .collect()
    }

    fn lists(&self, lang: &LanguageIdentifier, sort: usize, search: &str, state: &mut State) -> Lists {
        // The programs (or the navis) for the slot chosen.
        let target = self.target(state);
        let navis = target == Some(NAVI_SLOT);
        let ids = if navis { NAVI_CHIP_IDS } else { PROGRAM_CHIP_IDS };
        let search = search.to_lowercase();
        let mut chips: Vec<_> = ids
            .filter_map(|id| {
                let info = self.assets.chip_info(id)?;
                Some((id, info.name()?, info))
            })
            .filter(|(_, name, _)| search.is_empty() || name.to_lowercase().contains(&search))
            .collect();
        // (By number to begin with, and where they are alike.)
        match SORTS.get(sort).copied().unwrap_or(Sort::Id) {
            Sort::Id => {}
            Sort::Name => chips.sort_by(|a, b| a.1.cmp(&b.1)),
            Sort::Attack => chips.sort_by_key(|(.., info)| std::cmp::Reverse(info.attack_power())),
            Sort::Hp => chips.sort_by_key(|(.., info)| std::cmp::Reverse(info.hp())),
            Sort::Speed => chips.sort_by_key(|(.., info)| std::cmp::Reverse(info.speed())),
            Sort::Mb => chips.sort_by_key(|(.., info)| info.mb()),
        }
        let rows = chips.iter().map(|(id, _, info)| {
            let line = chip_line(lang, self.model, Some(*id));
            let fits = |slot| build::candidate_violations(self.save, self.assets, slot, *id).is_empty();
            EditRow {
                icon: line.chip.icon,
                name: line.chip.name,
                kind: line.chip.kind,
                side: format!("{}  {}MB", info.attack_power(), info.mb()).into(),
                off: !target.is_some_and(fits),
                ..Default::default()
            }
        });
        let right = rows.collect();
        let cards = self.slots().zip(self.cards(lang));
        let left = cards.map(|((slot, _), card)| EditRow {
            icon: card.chip.icon,
            name: card.chip.name,
            kind: card.chip.kind,
            side: card.note,
            off: card.dim,
            bad: card.chip.flagged,
            picked: state.slot == Some(slot),
            ..Default::default()
        });
        state.offered = chips.iter().map(|(id, ..)| *id).collect();
        Lists {
            left_title: self.title(lang),
            left_short: self.navi.is_none(),
            left: left.collect(),
            counts: self.counts(lang),
            right,
            right_title: if navis {
                t!(lang, "edit-navis")
            } else {
                t!(lang, "edit-programs")
            },
            ..Default::default()
        }
    }

    fn detail(&self, lang: &LanguageIdentifier, row: Row, state: &State) -> Detail {
        let (id, wrong) = match row {
            Row::Left(at) => {
                let Some((slot, chip)) = self.slots().nth(at) else {
                    return Detail::default();
                };
                (chip.map(|(id, _)| id), self.wrong(slot))
            }
            Row::Right(at) => {
                let id = state.offered.get(at).copied();
                let put = self.target(state).zip(id);
                let wrong = put.map(|(slot, id)| build::candidate_violations(self.save, self.assets, slot, id));
                (id, wrong.unwrap_or_default())
            }
        };
        id.map(|id| Detail {
            wrong: wrong.into_iter().map(|kind| reason(lang, kind)).collect(),
            ..chip_detail(lang, self.model, id)
        })
        .unwrap_or_default()
    }

    fn enter(&self, lang: &LanguageIdentifier, row: Row, state: &mut State) -> Then {
        let id = match row {
            Row::Left(at) => {
                state.slot = slot_on(at);
                return Then::Right(0);
            }
            Row::Right(at) => state.offered.get(at).copied(),
        };
        let Some(id) = id else { return Then::Nothing };
        let Some(slot) = self.target(state) else {
            return Then::Say(t!(lang, "edit-folder-full"));
        };
        let why_not: Vec<String> = build::candidate_violations(self.save, self.assets, slot, id)
            .into_iter()
            .map(|kind| reason(lang, kind))
            .collect();
        if !why_not.is_empty() {
            return Then::Say(why_not.join(" "));
        }
        state.slot = None;
        let chip = Chip {
            id,
            code: ChipCode::Star,
        };
        let put = ChipEdit::SetChip { slot, chip: Some(chip) };
        Then::Edit(vec![Edit::Chips(put)], Some(row_of(slot)))
    }

    /// A navi goes in the navi's slot, a program in any other; and programs
    /// trade places.
    fn lands(&self, from: Row, onto: usize, state: &State) -> Option<usize> {
        let slot = slot_on(onto)?;
        let goes = match from {
            Row::Right(at) => NAVI_CHIP_IDS.contains(state.offered.get(at)?) == (slot == NAVI_SLOT),
            Row::Left(at) => at != onto && slot_on(at)? != NAVI_SLOT && slot != NAVI_SLOT,
        };
        goes.then_some(onto)
    }

    fn dropped(&self, lang: &LanguageIdentifier, from: Row, onto: usize, state: &mut State) -> Then {
        let Some(slot) = slot_on(onto) else {
            return Then::Nothing;
        };
        let from = match from {
            Row::Left(at) => slot_on(at),
            Row::Right(_) => {
                let was = state.slot.replace(slot);
                let then = self.enter(lang, from, state);
                if matches!(then, Then::Say(_)) {
                    state.slot = was;
                }
                return then;
            }
        };
        let held = |slot: usize| self.chips.get(slot).copied().flatten().map(|(id, _)| id);
        let Some((from, id)) = from.and_then(|from| Some((from, held(from)?))) else {
            return Then::Nothing;
        };
        let other = held(slot);
        // (Between the run and R or L, each has to fit where it goes.
        // Within either, what the deck costs stays the same.)
        if (from < R_SLOT) != (slot < R_SLOT) {
            let why_not = |slot, id| build::candidate_violations(self.save, self.assets, slot, id);
            let mut why = why_not(slot, id);
            why.extend(other.into_iter().flat_map(|other| why_not(from, other)));
            if !why.is_empty() {
                let why: Vec<String> = why.into_iter().map(|kind| reason(lang, kind)).collect();
                return Then::Say(why.join(" "));
            }
        }
        state.slot = None;
        let set = |slot, id: Option<usize>| {
            let code = ChipCode::Star;
            let chip = id.map(|id| Chip { id, code });
            Edit::Chips(ChipEdit::SetChip { slot, chip })
        };
        // (Out first: each goes back in as the copy it was.)
        let mut edits = vec![set(from, None), set(slot, None), set(slot, Some(id))];
        edits.extend(other.map(|other| set(from, Some(other))));
        Then::Edit(edits, Some(onto))
    }

    fn remove(&self, at: usize) -> Option<Edit> {
        self.slots().nth(at)?.1?;
        // (A deck always has its navi.)
        let slot = slot_on(at).filter(|&slot| slot != NAVI_SLOT)?;
        Some(Edit::Chips(ChipEdit::SetChip { slot, chip: None }))
    }

    fn clear(&self, state: &mut State) -> Edit {
        state.slot = None;
        Edit::Chips(ChipEdit::ClearFolder)
    }

    fn back(&self, state: &mut State) -> usize {
        state.slot.take().map_or(0, row_of)
    }

    fn enter_hint(&self, lang: &LanguageIdentifier, row: Row, state: &State) -> String {
        match row {
            Row::Left(_) => t!(lang, "hint-replace"),
            Row::Right(_) if state.slot.is_some() => t!(lang, "hint-put-in"),
            Row::Right(_) => t!(lang, "hint-choose"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_and_slots_go_both_ways() {
        for row in 0..=DECK_SLOTS {
            assert_eq!(row_of(slot_on(row).unwrap()), row);
        }
        assert_eq!(slot_on(DECK_SLOTS + 1), None);
    }
}
