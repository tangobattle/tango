//! BN4's mod cards: six slots, 0A to 0F, each taking only the cards made
//! for it. In the editor a card goes into its own slot (taking out what was
//! there), and a card in can be turned off without being taken out.

use std::collections::HashSet;
use tango_gamesupport_bn4_dataview::build::{patch_card4_violations, PatchCard4ViolationKind};
use tango_gamesupport_bn4_dataview::edit::PatchCard4Edit;
use tango_gamesupport_bn4_dataview::rom::{Assets, PatchCard4Info};
use tango_gamesupport_bn4_dataview::save::Save;
use tango_gamesupport_common_dataview::model::{Edit, SaveModel};
use tango_gamesupport_common_ui::{rows, shared_tabs, words, Detail, GameUi, Lists, OwnTab, Row, State, Tab, Then};
use tango_gamesupport_common_ui::{BuildData, CardRow, EditRow};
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
            CardRow {
                place: (*label).into(),
                name: match &card {
                    Some(card) => self.name(card.id),
                    None => t!(lang, "patch-card4-none"),
                }
                .into(),
                off: !card.is_some_and(|c| c.enabled),
                over: bad.contains(&slot),
                ..Default::default()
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

    fn sorts(&self, lang: &LanguageIdentifier) -> Vec<String> {
        vec![t!(lang, "folder-sort-id"), t!(lang, "folder-sort-name")]
    }

    fn lists(&self, lang: &LanguageIdentifier, sort: usize, search: &str, state: &mut State) -> Lists {
        let bad = self.bad();
        let view = self.save.view_patch_card4s();
        let cards: Vec<_> = (0..SLOTS.len()).map(|slot| view.patch_card(slot)).collect();
        let left = SLOTS.iter().zip(&cards).enumerate().map(|(slot, (label, card))| {
            let info = card.as_ref().and_then(|c| self.assets.patch_card4(c.id));
            EditRow {
                place: (*label).into(),
                name: match card {
                    Some(card) => self.name(card.id),
                    None => t!(lang, "patch-card4-none"),
                }
                .into(),
                side: info.map(|i| self.effect(lang, &i)).unwrap_or_default().into(),
                note: match card {
                    Some(c) if !c.enabled => t!(lang, "edit-off"),
                    _ => String::new(),
                }
                .into(),
                off: !card.as_ref().is_some_and(|c| c.enabled),
                bad: bad.contains(&slot),
                ..Default::default()
            }
        });

        // Every card, by the slot it goes in.
        let search = search.to_lowercase();
        let mut all: Vec<(usize, PatchCard4Info)> = (0..self.assets.num_patch_card4s())
            .filter_map(|id| Some((id, self.assets.patch_card4(id)?)))
            .filter(|(_, info)| (info.slot as usize) < SLOTS.len())
            .filter(|(id, info)| search.is_empty() || name_of(info, *id).to_lowercase().contains(&search))
            .collect();
        match sort {
            1 => all.sort_by_key(|(id, info)| (name_of(info, *id), *id)),
            _ => all.sort_by_key(|(id, info)| (info.slot, *id)),
        }
        let right = all.iter().map(|(id, info)| {
            let slot = info.slot as usize;
            EditRow {
                place: SLOTS[slot].into(),
                name: format!("{id:03} {}", name_of(info, *id)).into(),
                side: self.effect(lang, info).into(),
                // (The one in now.)
                picked: cards[slot].as_ref().is_some_and(|c| c.id == *id),
                ..Default::default()
            }
        });
        state.offered = all.iter().map(|(id, _)| *id).collect();
        let filled = cards.iter().flatten().count();
        Lists {
            left: left.collect(),
            left_title: self.title(lang),
            left_count: t!(lang, "patch-card-edit-count", count = filled as i64),
            right: right.collect(),
            right_title: t!(lang, "edit-cards"),
            ..Default::default()
        }
    }

    fn detail(&self, lang: &LanguageIdentifier, row: Row, state: &State) -> Detail {
        let id = match row {
            Row::Left(slot) => match self.save.view_patch_card4s().patch_card(slot) {
                Some(card) => card.id,
                None => {
                    return Detail {
                        name: t!(lang, "patch-card4-none"),
                        ..Default::default()
                    }
                }
            },
            Row::Right(at) => match state.offered.get(at) {
                Some(id) => *id,
                None => return Detail::default(),
            },
        };
        let mut detail = Detail {
            name: self.name(id),
            ..Default::default()
        };
        if let Some(info) = self.assets.patch_card4(id) {
            let bugs = info.bugs.iter().map(|b| effects::bug(lang, *b));
            let lines: Vec<String> = std::iter::once(self.effect(lang, &info)).chain(bugs).collect();
            detail.text = lines.join("\n");
            let slot = SLOTS.get(info.slot as usize).copied().unwrap_or("?");
            detail.facts = vec![(t!(lang, "edit-slot"), slot.to_string())];
        }
        if let Row::Left(slot) = row {
            let bad = patch_card4_violations(self.save, self.assets).into_iter();
            let bad = bad.filter(|v| v.slot == slot);
            detail.wrong = bad.map(|v| reason(lang, slot, v.kind)).collect();
        }
        detail
    }

    fn enter(&self, _lang: &LanguageIdentifier, row: Row, state: &mut State) -> Then {
        match row {
            // (To the cards that go in this slot.)
            Row::Left(slot) => {
                let goes_in = |id: &usize| self.assets.patch_card4(*id).is_some_and(|c| c.slot as usize == slot);
                Then::Right(state.offered.iter().position(goes_in).unwrap_or(0))
            }
            Row::Right(at) => match state.offered.get(at) {
                Some(id) => Then::Edit(vec![edit(PatchCard4Edit::AddCard { id: *id })], None),
                None => Then::Nothing,
            },
        }
    }

    /// A card goes in its own slot, wherever it is let go.
    fn lands(&self, from: Row, _onto: usize, state: &State) -> Option<usize> {
        match from {
            Row::Right(at) => Some(self.assets.patch_card4(*state.offered.get(at)?)?.slot as usize),
            Row::Left(_) => None,
        }
    }

    fn dropped(&self, lang: &LanguageIdentifier, from: Row, _onto: usize, state: &mut State) -> Then {
        self.enter(lang, from, state)
    }

    fn remove(&self, slot: usize) -> Option<Edit> {
        self.save.view_patch_card4s().patch_card(slot)?;
        Some(edit(PatchCard4Edit::RemoveCard { slot }))
    }

    fn switch(&self, slot: usize) -> Option<(bool, Edit)> {
        let card = self.save.view_patch_card4s().patch_card(slot)?;
        Some((card.enabled, edit(PatchCard4Edit::ToggleCard { slot })))
    }

    fn clear(&self, _state: &mut State) -> Edit {
        edit(PatchCard4Edit::ClearAll)
    }

    fn enter_hint(&self, lang: &LanguageIdentifier, row: Row, _state: &State) -> String {
        match row {
            Row::Left(_) => t!(lang, "hint-replace"),
            Row::Right(_) => t!(lang, "hint-put-in"),
        }
    }
}
