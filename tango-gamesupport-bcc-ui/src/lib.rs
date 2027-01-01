//! Battle Chip Challenge's program deck: its navi, nine programs wired in a
//! run, and the R and L programs that slot in: shown here, and edited on its
//! page ([`edit`]).

mod edit;

use tango_gamesupport_bcc_dataview::build::{self, DeckViolation, DeckViolationKind};
use tango_gamesupport_bcc_dataview::rom::Assets;
use tango_gamesupport_bcc_dataview::save::{Save, DECK_SLOTS, NAVI_SLOT};
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_ui::edit::Page;
use tango_gamesupport_common_ui::rows::{chip_line, chip_name, list};
use tango_gamesupport_common_ui::rules::Problem;
use tango_gamesupport_common_ui::words::{grouped, named, said};
use tango_gamesupport_common_ui::{BuildCount, BuildData, BuildLine, BuildPage, GameUi, OwnTab, Tab};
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
    Some(Box::new(ProgramDeck::of(model)?))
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

/// The slot card `row` is in, as they are listed: the navi's first.
fn slot_on(row: usize) -> Option<usize> {
    match row {
        0 => Some(NAVI_SLOT),
        row if row <= DECK_SLOTS => Some(row - 1),
        _ => None,
    }
}

/// The place of slot `slot`'s card.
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

impl<'a> ProgramDeck<'a> {
    fn of(model: &'a SaveModel) -> Option<ProgramDeck<'a>> {
        let save: &Save = model.save.as_any().downcast_ref()?;
        let assets: &Assets = model.assets.underlying_any().downcast_ref()?;
        let view = model.save.view_chips()?;
        let deck = view.equipped_folder_index();
        let chip = |slot| {
            let chip = view.chip(deck, slot)?;
            Some((chip.id, assets.chip_info(chip.id).map(|i| i.mb()).unwrap_or(0)))
        };
        let navi = chip(NAVI_SLOT);
        Some(ProgramDeck {
            model,
            save,
            assets,
            navi,
            chips: (0..DECK_SLOTS).map(chip).collect(),
            capacity: navi.map(|(_, mb)| mb as u32 + save.mb_capacity_bonus(deck) as u32),
            slot_in: save.slot_in_max(deck),
        })
    }

    /// The navi's slot, then the others, and what is in each.
    fn slots(&self) -> impl Iterator<Item = (usize, Option<(usize, u16)>)> + '_ {
        std::iter::once((NAVI_SLOT, self.navi)).chain(self.chips.iter().copied().enumerate())
    }

    /// What the run's programs cost.
    fn used(&self) -> u32 {
        self.chips[..R_SLOT].iter().flatten().map(|(_, mb)| *mb as u32).sum()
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
        let wrong: Vec<(usize, bool)> = build::violations(self.save, self.assets)
            .into_iter()
            .map(|v| match v {
                DeckViolation::MissingNavi => (NAVI_SLOT, false),
                DeckViolation::Chip { slot, kind, .. } => (slot, kind.blocks()),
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
                let attack = chip.and_then(|(id, _)| Some(self.model.assets.chip(id)?.attack_power()));
                line.fact = attack
                    .filter(|&attack| attack > 0)
                    .map(|a| a.to_string())
                    .unwrap_or_default()
                    .into();
                line.chip.flagged = wrong.contains(&(slot, true));
                line.chip.warned = wrong.contains(&(slot, false));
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

    fn own_page(&self) -> Option<Box<dyn Page>> {
        Some(Box::<edit::DeckPage>::default())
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

    fn problems(&self, lang: &LanguageIdentifier) -> Vec<Problem> {
        let found = build::violations(self.save, self.assets);
        let mut out = vec![];
        if found.iter().any(|v| matches!(v, DeckViolation::MissingNavi)) {
            let line = t!(lang, "build-violation-program-deck-missing-navi");
            out.push(Problem::warning(Tab::Own, line));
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
            out.push(Problem {
                tab: Tab::Own,
                blocks: kind.blocks(),
                line: said(lang, &subject, reason(lang, kind)),
            });
        }
        out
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
