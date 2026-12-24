//! BN4's mod cards: six slots, 0A to 0F, each taking only the cards made
//! for it. In the editor a card goes into its own slot (taking out what was
//! there), and a card in can be turned off without being taken out.

use std::collections::HashSet;
use tango_gamesupport_bn4_dataview::build::{patch_card4_violations, PatchCard4ViolationKind};
use tango_gamesupport_bn4_dataview::edit::PatchCard4Edit;
use tango_gamesupport_bn4_dataview::rom::{Assets, PatchCard4Info};
use tango_gamesupport_bn4_dataview::save::Save;
use tango_gamesupport_common_dataview::model::{Edit, SaveModel};
use tango_gamesupport_common_ui::cards::edit::{Card, Cards, Effect, Held};
use tango_gamesupport_common_ui::{rows, shared_tabs, words, GameUi, OwnTab, Tab};
use tango_gamesupport_common_ui::{BuildData, PatchCardLine, PatchCardRow, ShownPatchCard};
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

mod effects;

/// The library's Rust (`ui/lib.slint`): the window refers to what it
/// shares through here.
pub mod markup {
    slint::include_modules!();
}

const SLOTS: [&str; 6] = ["0A", "0B", "0C", "0D", "0E", "0F"];

/// BN4's UI over `model`, if its save is BN4's.
pub fn open(model: &SaveModel) -> Option<Box<dyn GameUi + '_>> {
    Some(Box::new(ModCards {
        model,
        save: model.save.as_any().downcast_ref()?,
        assets: model.assets.underlying_any().downcast_ref()?,
    }))
}

struct ModCards<'a> {
    model: &'a SaveModel,
    save: &'a Save,
    assets: &'a Assets,
}

fn edit(edit: PatchCard4Edit) -> Edit {
    Edit::Game(std::sync::Arc::new(edit))
}

fn name_of(info: &PatchCard4Info, id: usize) -> String {
    match info.name {
        "" => format!("#{id}"),
        name => name.to_string(),
    }
}

/// Why the card in slot `slot` breaks the rules.
fn reason(lang: &LanguageIdentifier, slot: usize, kind: PatchCard4ViolationKind) -> String {
    let label = |slot: usize| {
        SLOTS
            .get(slot)
            .map_or_else(|| format!("#{}", slot + 1), |label| label.to_string())
    };
    match kind {
        PatchCard4ViolationKind::WrongSlot { expected_slot } => t!(
            lang,
            "build-violation-patch-card4-wrong-slot-reason",
            actual_slot = label(slot),
            expected_slot = label(expected_slot)
        ),
        PatchCard4ViolationKind::NotInCatalog => t!(
            lang,
            "build-violation-patch-card4-not-in-catalog-reason",
            actual_slot = label(slot)
        ),
    }
}

impl ModCards<'_> {
    fn name(&self, id: usize) -> String {
        let info = self.assets.patch_card4(id);
        info.map_or_else(|| format!("#{id}"), |info| name_of(&info, id))
    }

    fn effect(&self, lang: &LanguageIdentifier, info: &PatchCard4Info) -> String {
        effects::effect(lang, info.effect, |chip| rows::chip_name(lang, self.model, chip))
    }

    /// The slots with a card in them that breaks the game's rules.
    fn bad(&self) -> HashSet<usize> {
        let found = patch_card4_violations(self.save, self.assets);
        found.into_iter().map(|v| v.slot).collect()
    }
}

impl GameUi for ModCards<'_> {
    fn key(&self) -> &'static str {
        env!("CARGO_PKG_NAME")
    }

    /// Those that games share, with the mod cards where the patch cards
    /// would be.
    fn tabs(&self) -> Vec<Tab> {
        shared_tabs(self.model, true)
    }

    fn own(&self) -> Option<&dyn OwnTab> {
        Some(self)
    }

    fn cards(&self) -> Option<&dyn Cards> {
        Some(self)
    }
}

impl OwnTab for ModCards<'_> {
    /// (Where the other games' patch cards are, and named alike.)
    fn title(&self, lang: &LanguageIdentifier) -> String {
        t!(lang, "save-tab-patch-cards")
    }

    fn show(&self, lang: &LanguageIdentifier, data: &mut BuildData) {
        let bad = self.bad();
        let cards = self.save.view_patch_card4s();
        let rows = SLOTS.iter().enumerate().map(|(slot, label)| {
            let card = cards.patch_card(slot);
            let shown = card.as_ref().map(|card| Cards::card(self, lang, card.id));
            let effects = shown.map(|card| card.effects).unwrap_or_default();
            let of = |bug: bool| {
                let lines = effects.iter().filter(|e| e.bug == bug).map(|e| PatchCardLine {
                    text: e.text.as_str().into(),
                    bug: e.bug,
                });
                rows::list(lines.collect())
            };
            ShownPatchCard {
                card: PatchCardRow {
                    there: card.is_some(),
                    slot: (*label).into(),
                    name: card.as_ref().map(|card| self.name(card.id)).unwrap_or_default().into(),
                    off: !card.as_ref().is_some_and(|c| c.enabled),
                    bad: bad.contains(&slot),
                    ..Default::default()
                },
                first: of(false),
                second: of(true),
            }
        });
        rows::cards(lang, data, vec![], rows.collect());
    }

    fn text(&self, _lang: &LanguageIdentifier) -> String {
        let cards = self.save.view_patch_card4s();
        let mut out = String::new();
        for (slot, label) in SLOTS.iter().enumerate() {
            if let Some(card) = cards.patch_card(slot).filter(|c| c.enabled) {
                out.push_str(&format!("{label}\t{}\n", self.name(card.id)));
            }
        }
        out
    }

    fn broken(&self) -> bool {
        !patch_card4_violations(self.save, self.assets).is_empty()
    }

    fn problems(&self, lang: &LanguageIdentifier) -> Vec<String> {
        patch_card4_violations(self.save, self.assets)
            .into_iter()
            .map(|v| words::said(lang, &self.name(v.id), reason(lang, v.slot, v.kind)))
            .collect()
    }
}

impl Cards for ModCards<'_> {
    fn slots(&self) -> &'static [&'static str] {
        &SLOTS
    }

    fn held(&self) -> Vec<Option<Held>> {
        let cards = self.save.view_patch_card4s();
        let held = |slot| {
            let card = cards.patch_card(slot)?;
            Some(Held {
                id: card.id,
                enabled: card.enabled,
            })
        };
        (0..SLOTS.len()).map(held).collect()
    }

    /// (By the slot they go in, and in each by their numbers.)
    fn all(&self) -> Vec<usize> {
        let slot = |id: usize| Some(self.assets.patch_card4(id)?.slot as usize).filter(|&slot| slot < SLOTS.len());
        let mut all: Vec<(usize, usize)> = (0..self.assets.num_patch_card4s())
            .filter_map(|id| Some((slot(id)?, id)))
            .collect();
        all.sort_unstable();
        all.into_iter().map(|(_, id)| id).collect()
    }

    fn card(&self, lang: &LanguageIdentifier, id: usize) -> Card {
        let info = self.assets.patch_card4(id);
        let does = info.as_ref().map(|info| Effect {
            text: self.effect(lang, info),
            bug: false,
        });
        let bugs = info.as_ref().map(|info| info.bugs.iter()).into_iter().flatten();
        let bugs = bugs.map(|bug| Effect {
            text: effects::bug(lang, *bug),
            bug: true,
        });
        Card {
            number: format!("{id:03}"),
            name: self.name(id),
            mb: None,
            slot: info.as_ref().map(|info| info.slot as usize),
            effects: does.into_iter().chain(bugs).collect(),
        }
    }

    fn wrong(&self, lang: &LanguageIdentifier, slot: usize) -> Vec<String> {
        let found = patch_card4_violations(self.save, self.assets).into_iter();
        found
            .filter(|v| v.slot == slot)
            .map(|v| reason(lang, slot, v.kind))
            .collect()
    }

    fn put(&self, id: usize) -> Edit {
        edit(PatchCard4Edit::AddCard { id })
    }

    fn remove(&self, slot: usize) -> Edit {
        edit(PatchCard4Edit::RemoveCard { slot })
    }

    fn switch(&self, slot: usize) -> Option<Edit> {
        self.save.view_patch_card4s().patch_card(slot)?;
        Some(edit(PatchCard4Edit::ToggleCard { slot }))
    }

    fn clear(&self) -> Edit {
        edit(PatchCard4Edit::ClearAll)
    }
}
