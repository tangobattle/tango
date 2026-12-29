//! The program deck, edited as the folder is: its cards, and the programs
//! (for the navi's card, the navis) there are. A card is marked, the one the
//! cursor was last on: the next program chosen goes in it, in place of the
//! one there, and the mark goes on to the next empty one. In a wide window the
//! deck is on its board (`deck.slint`); a phone has the folder's own page.

use crate::{label, reason, row_of, slot_on, ProgramDeck, R_SLOT};
use std::cmp::Ordering;
use tango_gamesupport_bcc_dataview::build::{self, DeckViolationKind};
use tango_gamesupport_bcc_dataview::save::{DECK_SLOTS, NAVI_CHIP_IDS, NAVI_SLOT, PROGRAM_CHIP_IDS};
use tango_gamesupport_common_dataview::model::{ChipEdit, Edit};
use tango_gamesupport_common_dataview::save::{Chip, ChipCode};
use tango_gamesupport_common_ui::edit::{matches, refresh, Do, EditKey, Editor, Landing, Page, RowActs};
use tango_gamesupport_common_ui::folder::cards::ChipCards;
use tango_gamesupport_common_ui::folder::edit::copies;
use tango_gamesupport_common_ui::rows::{list, one_line};
use tango_gamesupport_common_ui::{EditView, EditorTab, OwnTab, Tab};
use tango_gamesupport_common_ui::{FolderCard, FolderCount, FolderCountKind, FolderDetail, FolderGroup, FolderNames};
use tango_i18n::t;
use tango_ui::{Control, Key, Part};
use unic_langid::LanguageIdentifier;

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

/// How many cards there are: the navi's, then the others.
const CARDS: usize = DECK_SLOTS + 1;

#[derive(Default)]
pub struct DeckPage {
    /// The card marked: the library's next program goes in it.
    filling: usize,
    /// What each row of the library is.
    entries: Vec<usize>,
    /// The library's row the focus was last on.
    row: usize,
    /// Why the last thing asked for wasn't done.
    notice: String,
    /// What the page moves by: programs refused, and put in or moved,
    /// counted.
    refused: i32,
    landed: i32,
    made: ChipCards,
}

/// Why, on one line.
fn reasons(lang: &LanguageIdentifier, why: impl IntoIterator<Item = DeckViolationKind>) -> String {
    let why: Vec<String> = why.into_iter().map(|kind| reason(lang, kind)).collect();
    why.join(" · ")
}

/// The edit that puts chip `id` in `slot`, or empties it.
fn set(slot: usize, id: Option<usize>) -> Edit {
    let code = ChipCode::Star;
    let chip = id.map(|id| Chip { id, code });
    Edit::Chips(ChipEdit::SetChip { slot, chip })
}

/// The focus, on card `to` (the library's sheet shut).
fn back_to(to: usize) -> [Do; 2] {
    [Do::Library(None), Do::Focus(Key::new(Control::Slot, to as i32))]
}

impl ProgramDeck<'_> {
    /// What card `at` holds.
    fn held(&self, at: usize) -> Option<usize> {
        let (id, _) = self.slots().nth(at)?.1?;
        Some(id)
    }

    /// The deck's rules that chip `id` in card `at` would break.
    fn breaks(&self, at: usize, id: usize) -> Vec<DeckViolationKind> {
        let slot = slot_on(at);
        slot.map_or_else(Vec::new, |slot| {
            build::candidate_violations(self.save, self.assets, slot, id)
        })
    }

    /// The next card with nothing in it after card `at`, if there is one.
    fn next_empty(&self, at: usize) -> Option<usize> {
        let mut after = (at + 1..CARDS).chain(0..at);
        after.find(|&at| self.held(at).is_none())
    }

    /// The deck's MB, and what the larger of R and L costs, each of its limit.
    fn limits(&self) -> Vec<FolderCount> {
        let count = |kind, used: u32, limit: Option<u32>| FolderCount {
            kind,
            value: used as i32,
            limit: limit.map_or(-1, |limit| limit as i32),
            over: limit.is_some_and(|limit| used > limit),
        };
        let slotted = self.chips[R_SLOT..].iter().flatten();
        let largest = slotted.map(|(_, mb)| *mb as u32).max().unwrap_or(0);
        vec![
            count(FolderCountKind::Run, self.used(), self.capacity),
            count(FolderCountKind::SlotIn, largest, Some(self.slot_in)),
        ]
    }

    /// What the strip says of chip `id`: its card has its attack.
    fn describe(&self, lang: &LanguageIdentifier, card: FolderCard, id: usize) -> FolderDetail {
        let mut detail = FolderDetail {
            there: true,
            card,
            ..Default::default()
        };
        let Some(info) = self.assets.chip_info(id) else {
            return detail;
        };
        let stats = [
            (t!(lang, "folder-sort-hp"), info.hp()),
            (t!(lang, "folder-sort-sp"), info.speed()),
        ];
        let stats = stats.into_iter().filter(|(_, value)| *value > 0);
        let facts = stats.map(|(name, value)| format!("{name} {value}").into());
        detail.facts = list(facts.collect());
        detail.megabytes = info.mb().to_string().into();
        if let Some(chip) = self.model.assets.chip(id) {
            detail.description = chip.description().map(|d| one_line(&d)).unwrap_or_default().into();
        }
        detail
    }
}

impl DeckPage {
    /// Something came to card `at`, which flashes.
    fn land(&mut self, ed: &Editor, at: usize) {
        self.landed += 1;
        ed.folder.set_landed(at as i32);
        ed.folder.set_landed_seq(self.landed);
    }

    /// The library's row `row` put in card `to`; or, if it can't be, its row
    /// shaken and why said.
    fn put(&mut self, ed: &Editor, row: usize, to: usize) -> Option<Do> {
        let deck = ProgramDeck::of(ed.model)?;
        let &id = self.entries.get(row)?;
        let slot = slot_on(to)?;
        let why = deck.breaks(to, id);
        if !why.is_empty() {
            self.refused += 1;
            ed.folder.set_refused(row as i32);
            ed.folder.set_refused_seq(self.refused);
            self.notice = reasons(ed.lang, why);
            return None;
        }
        self.notice.clear();
        self.land(ed, to);
        Some(Do::Edit(set(slot, Some(id))))
    }

    /// Card `from`'s program and card `to`'s, in each other's place.
    fn trade(&mut self, ed: &Editor, from: usize, to: usize) -> Vec<Do> {
        let Some(deck) = ProgramDeck::of(ed.model) else {
            return vec![];
        };
        let (Some(id), Some(from_slot), Some(to_slot)) = (deck.held(from), slot_on(from), slot_on(to)) else {
            return vec![];
        };
        let other = deck.held(to);
        // (Between the run and R or L, each has to fit where it goes.
        // Within either, what the deck costs stays the same.)
        if (from_slot < R_SLOT) != (to_slot < R_SLOT) {
            let mut why = deck.breaks(to, id);
            why.extend(other.into_iter().flat_map(|other| deck.breaks(from, other)));
            if !why.is_empty() {
                self.notice = reasons(ed.lang, why);
                return vec![];
            }
        }
        self.notice.clear();
        self.filling = to;
        self.land(ed, to);
        // (Out first: each goes back in as the copy it was.)
        let mut edits = vec![set(from_slot, None), set(to_slot, None), set(to_slot, Some(id))];
        edits.extend(other.map(|other| set(from_slot, Some(other))));
        edits.into_iter().map(Do::Edit).chain(back_to(to)).collect()
    }

    /// The program in card `at` taken out. (A deck always has its navi.)
    fn take_out(&mut self, ed: &Editor, at: usize) -> Vec<Do> {
        let held = ProgramDeck::of(ed.model).and_then(|deck| deck.held(at));
        let slot = slot_on(at).filter(|&slot| slot != NAVI_SLOT && held.is_some());
        let Some(slot) = slot else { return vec![] };
        self.notice.clear();
        self.filling = at;
        vec![Do::Edit(set(slot, None))]
    }

    fn show_deck(&mut self, ed: &Editor, deck: &ProgramDeck) {
        let (lang, view) = (ed.lang, &ed.folder);
        let shown = deck.cards(lang).into_iter().zip(deck.slots().collect::<Vec<_>>());
        let entries = shown.map(|(line, (slot, chip))| FolderCard {
            place: match slot {
                NAVI_SLOT => "N".into(),
                slot => label(slot).into(),
            },
            empty: chip.is_none(),
            stays: slot == NAVI_SLOT,
            flagged: line.chip.flagged,
            cost: line.note,
            ..chip
                .map(|(id, _)| self.made.card(lang, ed.model, id))
                .unwrap_or_default()
        });
        if let Some(entries) = refresh(view.get_entries(), entries.collect()) {
            view.set_entries(entries);
        }
        view.set_names(FolderNames {
            title: deck.title(lang).into(),
            sorts: list(self.sorts(ed).into_iter().map(Into::into).collect()),
        });
        view.set_entry(self.filling as i32);
        view.set_has_regular(false);
        view.set_has_tags(false);
        view.set_chips(deck.chips.iter().flatten().count() as i32);
        view.set_size(DECK_SLOTS as i32);
        view.set_counts(list(deck.limits()));
    }

    /// The library: the navis there are for the navi's card, and for any
    /// other the programs.
    fn show_library(&mut self, ed: &Editor, deck: &ProgramDeck) {
        let (lang, model, view) = (ed.lang, ed.model, &ed.folder);
        let ids = match slot_on(self.filling) {
            Some(NAVI_SLOT) => NAVI_CHIP_IDS,
            _ => PROGRAM_CHIP_IDS,
        };
        let found = matches(ed.search);
        let mut chips: Vec<_> = ids
            .filter_map(|id| {
                let info = deck.assets.chip_info(id)?;
                Some((id, info.name()?, info))
            })
            .filter(|(_, name, _)| found(name))
            .collect();
        let sort = SORTS.get(ed.sort).copied().unwrap_or(Sort::Id);
        // (By number where they are alike.)
        chips.sort_by(|(a, a_name, a_info), (b, b_name, b_info)| {
            let by: Ordering = match sort {
                Sort::Id => a.cmp(b),
                Sort::Name => a_name.cmp(b_name),
                Sort::Attack => a_info.attack_power().cmp(&b_info.attack_power()),
                Sort::Hp => a_info.hp().cmp(&b_info.hp()),
                Sort::Speed => a_info.speed().cmp(&b_info.speed()),
                Sort::Mb => a_info.mb().cmp(&b_info.mb()),
            };
            let by = if ed.descending { by.reverse() } else { by };
            by.then(a.cmp(b))
        });
        let held = copies(model);
        let mut in_deck = held.clone();
        in_deck.extend(deck.navi.map(|(id, _)| (id, 1)));
        let cards = chips.iter().map(|(id, _, info)| FolderCard {
            held: in_deck.get(id).map_or(0, |&held| held as i32),
            refused: !deck.breaks(self.filling, *id).is_empty(),
            // (What they are sorted by; else what it costs.)
            fact: match sort {
                Sort::Attack => info.attack_power().to_string(),
                Sort::Hp => info.hp().to_string(),
                Sort::Speed => info.speed().to_string(),
                Sort::Id | Sort::Name | Sort::Mb => format!("{} MB", info.mb()),
            }
            .into(),
            ..self.made.card(lang, model, *id)
        });
        if let Some(cards) = refresh(view.get_cards(), cards.collect()) {
            view.set_cards(cards);
        }
        // (They are all one group, with no heading.)
        view.set_headed(false);
        view.set_jumps(false);
        view.set_starts(list(vec![0]));
        view.set_groups(list(vec![FolderGroup::default()]));
        view.set_classes(list(vec![]));
        self.entries = chips.into_iter().map(|(id, ..)| id).collect();
        view.set_search(ed.search.into());
        view.set_sort(ed.sort as i32);
        view.set_descending(ed.descending);
    }
}

impl Page for DeckPage {
    fn tab(&self) -> Tab {
        Tab::Own
    }

    fn main(&self, _upright: bool) -> Control {
        Control::Slot
    }

    fn sorts(&self, ed: &Editor) -> Vec<String> {
        let lang = ed.lang;
        let name = |sort| match sort {
            Sort::Id => t!(lang, "folder-sort-id"),
            Sort::Name => t!(lang, "folder-sort-name"),
            Sort::Attack => t!(lang, "folder-sort-ap"),
            Sort::Hp => t!(lang, "folder-sort-hp"),
            Sort::Speed => t!(lang, "folder-sort-sp"),
            Sort::Mb => t!(lang, "folder-sort-mb"),
        };
        SORTS.into_iter().map(name).collect()
    }

    /// (The strongest first.)
    fn descends(&self, sort: usize) -> bool {
        matches!(SORTS.get(sort), Some(Sort::Attack | Sort::Hp | Sort::Speed))
    }

    fn show(&mut self, ed: &Editor, view: &EditView) {
        view.set_page(EditorTab::None);
        let Some(deck) = ProgramDeck::of(ed.model) else { return };
        self.show_deck(ed, &deck);
        self.show_library(ed, &deck);
        self.made.connect(&ed.folder);
    }

    /// (The mark follows the cursor; why something wasn't done is said until
    /// the focus moves.)
    fn focused(&mut self, ed: &Editor, at: Key) -> bool {
        ed.folder.set_in_library(at.id.part() == Some(Part::Library));
        if at.id == Control::LibRows {
            self.row = at.row();
        }
        let moved = at.id == Control::Slot && self.filling != at.row();
        if moved {
            self.filling = at.row();
        }
        let said = !std::mem::take(&mut self.notice).is_empty();
        moved || said
    }

    fn aside(&self, ed: &Editor, shown: Option<Key>) {
        let Some(deck) = ProgramDeck::of(ed.model) else { return };
        let row = shown.filter(|at| at.id == Control::LibRows).map(Key::row);
        let (id, fault) = match row.and_then(|row| self.entries.get(row)) {
            Some(&id) => (Some(id), deck.breaks(self.filling, id)),
            None => {
                let at = shown.filter(|at| at.id == Control::Slot).map_or(self.filling, Key::row);
                let fault = slot_on(at).map(|slot| deck.wrong(slot)).unwrap_or_default();
                (deck.held(at), fault)
            }
        };
        let problem = match self.notice.is_empty() {
            true => reasons(ed.lang, fault),
            false => self.notice.clone(),
        };
        ed.folder.set_detail(FolderDetail {
            problem: problem.into(),
            ..id.map(|id| deck.describe(ed.lang, self.made.made(id), id))
                .unwrap_or_default()
        });
    }

    fn acts(&self, ed: &Editor, at: Key) -> RowActs {
        let deck = ProgramDeck::of(ed.model).filter(|_| at.id == Control::Slot && at.row() > 0);
        RowActs {
            remove: deck.is_some_and(|deck| deck.held(at.row()).is_some()),
            ..Default::default()
        }
    }

    fn does(&self, ed: &Editor, at: Key) -> Option<String> {
        let lang = ed.lang;
        let held = || ProgramDeck::of(ed.model).and_then(|deck| deck.held(at.row()));
        Some(match at.id {
            Control::Slot if held().is_some() => t!(lang, "hint-replace"),
            Control::Slot => t!(lang, "hint-add"),
            Control::LibRows => t!(lang, "hint-put-in"),
            _ => return None,
        })
    }

    fn activate(&mut self, ed: &Editor, at: Key) -> Vec<Do> {
        match at.id {
            // The keys go on to the library, for what to put there. The
            // pointer goes there by itself: the card clicked is marked. A
            // phone's library opens for an empty one, and by its button.
            Control::Slot | Control::FolderAdd => {
                let add = at.id == Control::FolderAdd;
                let at = if add { self.filling } else { at.row() };
                let empty = ProgramDeck::of(ed.model).is_some_and(|deck| deck.held(at).is_none());
                // (The navis are one list, and the programs another.)
                let other = (self.filling == 0) != (at == 0);
                self.filling = at;
                let row = if other { 0 } else { self.row };
                let library = match self.entries.len() {
                    0 => Key::new(Control::LibSearch, 0),
                    rows => Key::new(Control::LibRows, row.min(rows - 1) as i32),
                };
                match (ed.upright, ed.keys) {
                    (true, _) if add || empty => vec![Do::Library(Some(library))],
                    (true, _) => vec![],
                    (false, true) => vec![Do::Focus(library)],
                    (false, false) => vec![],
                }
            }
            Control::LibRows => {
                let filled = self.filling;
                let Some(put) = self.put(ed, at.row(), filled) else {
                    return vec![];
                };
                let next = ProgramDeck::of(ed.model).and_then(|deck| deck.next_empty(filled));
                self.filling = next.unwrap_or(filled);
                [put].into_iter().chain(back_to(self.filling)).collect()
            }
            // (What a card's key does, for one with no keys.)
            Control::LibRemove => {
                let out = self.take_out(ed, self.filling);
                out.into_iter().chain(back_to(self.filling)).collect()
            }
            Control::Clear => {
                let clear = self.clear(ed).map(Do::Edit);
                clear.into_iter().chain(back_to(0)).collect()
            }
            _ => vec![],
        }
    }

    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        let at = ed.focus.filter(|at| at.id == Control::Slot)?.row();
        (key == EditKey::Remove).then(|| self.take_out(ed, at))
    }

    fn home(&mut self, ed: &Editor) -> Option<Key> {
        (!ed.on(Control::Slot)).then(|| Key::new(Control::Slot, self.filling as i32))
    }

    /// A navi goes in the navi's card, a program in any other; and programs
    /// trade places.
    fn lands(&self, ed: &Editor, from: Key, onto: usize) -> Option<Landing> {
        let deck = ProgramDeck::of(ed.model)?;
        let to_navi = slot_on(onto)? == NAVI_SLOT;
        let goes = match from.id {
            Control::LibRows => {
                let &id = self.entries.get(from.row())?;
                ed.folder.set_ghost(self.made.made(id));
                NAVI_CHIP_IDS.contains(&id) == to_navi
            }
            _ => from.row() != onto && from.row() != row_of(NAVI_SLOT) && !to_navi && deck.held(from.row()).is_some(),
        };
        goes.then_some(Landing::On(onto))
    }

    fn dropped(&mut self, ed: &Editor, from: Key, to: Landing) -> Vec<Do> {
        let (Landing::On(to) | Landing::Between(to)) = to;
        if from.id != Control::LibRows {
            return self.trade(ed, from.row(), to);
        }
        let Some(put) = self.put(ed, from.row(), to) else {
            return vec![];
        };
        self.filling = to;
        [put].into_iter().chain(back_to(to)).collect()
    }

    fn clear(&mut self, _ed: &Editor) -> Option<Edit> {
        self.filling = 0;
        self.notice.clear();
        Some(Edit::Chips(ChipEdit::ClearFolder))
    }

    fn leave(&mut self) -> Vec<Edit> {
        self.filling = 0;
        self.row = 0;
        self.notice.clear();
        vec![]
    }
}
