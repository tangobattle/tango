//! The patch cards, edited, on the page Tango shares with Nettai
//! (`@tayne-battlenetwork/patch-cards.slint`): those in, and every card the
//! game has beside them. A card chosen there goes in, or comes out if it is
//! in; one the save has no MB for doesn't go in, and why is said.
//!
//! What the cards are is the game's ([`Cards`]): BN5's and BN6's are a list
//! ([`List`]); a game whose cards are its own has its own ([`GameUi::cards`]).

use super::name;
use crate::edit::{acts_of, matches, no_acts, refresh, Do, EditKey, Editor, Hints, Landing, Page};
use crate::folder::edit::moving_hints;
use crate::rows::list;
use crate::{rules, Detail, EditView, EditorTab, RowActs, Tab};
use crate::{EffectKind, EffectLine, PatchCardCounts, PatchCardDetail, PatchCardLine, PatchCardRow};
use slint::ModelRc;
use tango_gamesupport_common_dataview::build;
use tango_gamesupport_common_dataview::model::{Edit, PatchCard56Edit, SaveModel};
use tango_i18n::t;
use tango_ui::{Control, Direction, Key, Part};
use unic_langid::LanguageIdentifier;

/// The lines a panel of what the cards add up to has room for, under its
/// title; and each of the strip's groups.
const LINES: usize = 10;
const GROUP_LINES: usize = 4;

/// A game's patch cards, and what a save has of them.
pub trait Cards {
    /// The slots' names, for a game where each card goes in its own; none,
    /// for one whose cards are a list, in order.
    fn slots(&self) -> &'static [&'static str] {
        &[]
    }

    /// The cards in, in their order; or what each slot has.
    fn held(&self) -> Vec<Option<Held>>;

    /// Every card there is, by its number.
    fn all(&self) -> Vec<usize>;

    fn card(&self, lang: &LanguageIdentifier, id: usize) -> Card;

    /// The MB the cards take, and the most they may.
    fn budget(&self) -> Option<(u32, u32)> {
        None
    }

    /// Why card `id` can't go in.
    fn refusal(&self, _lang: &LanguageIdentifier, _id: usize) -> Option<String> {
        None
    }

    /// What the game's rules have against the card at `at`.
    fn wrong(&self, lang: &LanguageIdentifier, at: usize) -> Vec<String>;

    /// Card `id` put in: at the end of the list, or in its slot.
    fn put(&self, id: usize) -> Edit;

    fn remove(&self, at: usize) -> Edit;

    /// The card at `from` moved to `to`, in a list.
    fn shift(&self, _from: usize, _to: usize) -> Option<Edit> {
        None
    }

    /// The card at `at` turned off, or on again, if one that is in can be.
    fn switch(&self, _at: usize) -> Option<Edit> {
        None
    }

    fn clear(&self) -> Edit;
}

/// A card that is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub id: usize,
    pub enabled: bool,
}

/// What a card is.
#[derive(Default)]
pub struct Card {
    /// Its number, as the page says it.
    pub number: String,
    pub name: String,
    pub mb: Option<u32>,
    /// The slot it goes in.
    pub slot: Option<usize>,
    pub effects: Vec<Effect>,
}

/// One thing a card does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effect {
    pub text: String,
    pub bug: bool,
}

/// BN5's and BN6's: a list, in order, that takes so many MB.
struct List<'a>(&'a SaveModel);

impl Cards for List<'_> {
    fn held(&self) -> Vec<Option<Held>> {
        let Some(cards) = self.0.save.view_patch_card56s() else {
            return vec![];
        };
        let held = (0..cards.count()).filter_map(|slot| cards.patch_card(slot));
        held.map(|c| {
            Some(Held {
                id: c.id,
                enabled: c.enabled,
            })
        })
        .collect()
    }

    fn all(&self) -> Vec<usize> {
        let assets = &self.0.assets;
        let named = |id: &usize| {
            let name = assets.patch_card56(*id).and_then(|c| c.name());
            name.is_some_and(|name| !name.trim().is_empty())
        };
        (0..assets.num_patch_card56s()).filter(named).collect()
    }

    fn card(&self, lang: &LanguageIdentifier, id: usize) -> Card {
        let info = self.0.assets.patch_card56(id);
        let effects = info.as_ref().map(|c| c.effects()).unwrap_or_default();
        Card {
            number: format!("{id:03}"),
            name: name(lang, self.0, id),
            mb: info.map(|c| c.mb().into()),
            slot: None,
            effects: effects
                .into_iter()
                .filter_map(|e| {
                    Some(Effect {
                        text: e.name?,
                        bug: e.is_debuff,
                    })
                })
                .collect(),
        }
    }

    fn budget(&self) -> Option<(u32, u32)> {
        let used = build::patch_card56_total_mb(self.0.save.as_ref(), self.0.assets.as_ref())?;
        Some((used, build::MAX_PATCH_CARD56_MB))
    }

    fn refusal(&self, lang: &LanguageIdentifier, id: usize) -> Option<String> {
        let (used, limit) = self.budget()?;
        let mb = u32::from(self.0.assets.patch_card56(id)?.mb());
        (used + mb > limit).then(|| t!(lang, "edit-card-needs", mb = mb as i64))
    }

    fn wrong(&self, lang: &LanguageIdentifier, at: usize) -> Vec<String> {
        rules::on_slot(lang, self.0, Tab::PatchCards, at)
    }

    fn put(&self, id: usize) -> Edit {
        Edit::PatchCard56s(PatchCard56Edit::AddCard { id })
    }

    fn remove(&self, slot: usize) -> Edit {
        Edit::PatchCard56s(PatchCard56Edit::RemoveCard { slot })
    }

    fn shift(&self, from: usize, to: usize) -> Option<Edit> {
        Some(Edit::PatchCard56s(PatchCard56Edit::MoveCard { from, to }))
    }

    fn clear(&self) -> Edit {
        Edit::PatchCard56s(PatchCard56Edit::ClearAll)
    }
}

/// What the library sorts by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Id,
    Name,
    /// The MB; or the slot, where the cards have one.
    Cost,
}

/// (By their places in the page's own: `Words.patch-card-sorts`, and
/// `Words.patch-card-slot-sorts`.)
const SORTS: [Sort; 3] = [Sort::Id, Sort::Name, Sort::Cost];

pub struct CardsPage {
    /// Which of the save's tabs it is.
    tab: Tab,
    /// The place the cursor was last on.
    at: usize,
    /// The row being moved.
    moving: Option<usize>,
    /// What each row of the library is.
    entries: Vec<usize>,
    /// The library's row the focus was last on.
    row: usize,
    /// Why the last card wasn't put in.
    notice: String,
    /// What the page moves by: cards refused, and put in or moved, counted.
    refused: i32,
    landed: i32,
}

/// The save's cards: the game's own, or the list games share.
fn with<T>(ed: &Editor, ask: impl FnOnce(&dyn Cards) -> T) -> T {
    match ed.game.cards() {
        Some(cards) => ask(cards),
        None => ask(&List(ed.model)),
    }
}

/// How many places have a card.
fn count(held: &[Option<Held>]) -> usize {
    held.iter().flatten().count()
}

/// Where card `id` is, if it is in.
fn place_of(held: &[Option<Held>], id: usize) -> Option<usize> {
    held.iter().position(|card| card.is_some_and(|card| card.id == id))
}

impl CardsPage {
    pub fn new(tab: Tab) -> CardsPage {
        CardsPage {
            tab,
            at: 0,
            moving: None,
            entries: vec![],
            row: 0,
            notice: String::new(),
            refused: 0,
            landed: 0,
        }
    }

    /// A card came to a place, which flashes.
    fn land(&mut self, ed: &Editor, at: usize) {
        self.at = at;
        self.landed += 1;
        ed.patch_cards.set_landed(at as i32);
        ed.patch_cards.set_landed_seq(self.landed);
    }

    /// The card of the library's row `row` put in, at `to` in a list (at
    /// the end, if nowhere); one that is in goes there from where it is, or
    /// with nowhere to go comes out. One that can't go in shakes, and why
    /// is said.
    fn put(&mut self, ed: &Editor, cards: &dyn Cards, row: usize, to: Option<usize>) -> Vec<Do> {
        let Some(&id) = self.entries.get(row) else {
            return vec![];
        };
        self.notice.clear();
        self.moving = None;
        let held = cards.held();
        let slotted = !cards.slots().is_empty();
        match (place_of(&held, id), to) {
            (Some(at), None) => return vec![Do::Edit(cards.remove(at))],
            // (Its slot is its own: it is there already.)
            (Some(_), Some(_)) if slotted => return vec![],
            (Some(at), Some(to)) => {
                let to = if to > at { to - 1 } else { to };
                return self.shift(ed, cards, at, to);
            }
            (None, _) => {}
        }
        if let Some(why_not) = cards.refusal(ed.lang, id) {
            self.refused += 1;
            ed.patch_cards.set_refused(row as i32);
            ed.patch_cards.set_refused_seq(self.refused);
            self.notice = why_not;
            return vec![];
        }
        // (In a list it goes in at the end, and from there to its place.)
        let end = held.len();
        let at = match slotted {
            true => cards.card(ed.lang, id).slot.unwrap_or(0),
            false => to.unwrap_or(end).min(end),
        };
        let moved = (!slotted && at < end).then(|| cards.shift(end, at)).flatten();
        self.land(ed, at);
        [cards.put(id)].into_iter().chain(moved).map(Do::Edit).collect()
    }

    /// The card at a place moved to another, and the focus with it.
    fn shift(&mut self, ed: &Editor, cards: &dyn Cards, from: usize, to: usize) -> Vec<Do> {
        let held = cards.held();
        if from >= held.len() || to >= held.len() {
            return vec![];
        }
        let edit = (from != to).then(|| cards.shift(from, to)).flatten();
        self.moving = None;
        self.notice.clear();
        self.at = to;
        if edit.is_some() {
            self.land(ed, to);
        }
        // (Not from under a phone's sheet, which has the buttons for it.)
        let focus = (ed.sheet.get_open() == EditorTab::None).then(|| Do::Focus(Key::new(Control::Card, to as i32)));
        edit.map(Do::Edit).into_iter().chain(focus).collect()
    }

    fn take_out(&mut self, cards: &dyn Cards, at: usize) -> Vec<Do> {
        self.moving = None;
        match cards.held().get(at) {
            Some(Some(_)) => vec![Do::Edit(cards.remove(at))],
            _ => vec![],
        }
    }

    fn switch(cards: &dyn Cards, at: usize) -> Vec<Do> {
        cards.switch(at).map(Do::Edit).into_iter().collect()
    }

    /// The focus, on the card it was last on (the library's sheet shut).
    fn back(&self) -> [Do; 2] {
        [Do::Library(None), Do::Focus(Key::new(Control::Card, self.at as i32))]
    }

    /// Whether the library's row `row` is a card that is in.
    fn is_in(&self, held: &[Option<Held>], row: usize) -> bool {
        self.entries.get(row).is_some_and(|&id| place_of(held, id).is_some())
    }

    /// The cards in, what they take, and what they add up to.
    fn show_held(&mut self, ed: &Editor, cards: &dyn Cards) {
        let (lang, view) = (ed.lang, &ed.patch_cards);
        let slots = cards.slots();
        let held = cards.held();
        let rows = held.iter().enumerate().map(|(at, card)| {
            let slot = slots.get(at).copied().unwrap_or_default().into();
            match card {
                Some(card) => PatchCardRow {
                    slot,
                    bad: !cards.wrong(lang, at).is_empty(),
                    off: !card.enabled,
                    ..row(slots, &cards.card(lang, card.id))
                },
                None => PatchCardRow {
                    slot,
                    ..Default::default()
                },
            }
        });
        let mut rows: Vec<PatchCardRow> = rows.collect();
        // (And an empty row after a list's, for the next.)
        if slots.is_empty() {
            rows.push(PatchCardRow::default());
        }
        self.at = self.at.min(rows.len() - 1);
        view.set_switches(held.iter().enumerate().any(|(at, _)| cards.switch(at).is_some()));
        if let Some(rows) = refresh(view.get_installed(), rows) {
            view.set_installed(rows);
        }
        view.set_slot(self.moving.unwrap_or(self.at) as i32);
        let budget = cards.budget();
        let (used, limit) = budget.unwrap_or_default();
        let filled = count(&held) as i32;
        view.set_counts(PatchCardCounts {
            cards: filled,
            megabytes: used as i32,
            limit: limit as i32,
            budget: budget.is_some(),
            slotted: !slots.is_empty(),
            filled,
            slots: slots.len() as i32,
        });
        view.set_problems(rules::on_tab(lang, ed.model, ed.game, self.tab).join(" · ").into());

        // (What the cards that are off do doesn't count.)
        let on = held.iter().flatten().filter(|card| card.enabled);
        let does: Vec<Effect> = on.flat_map(|card| cards.card(lang, card.id).effects).collect();
        let (bugs, effects) = does.into_iter().partition::<Vec<_>, _>(|effect| effect.bug);
        let (effects, bugs) = (added(effects), added(bugs));
        view.set_effects(panel(lang, EffectKind::Effects, EffectKind::Effect, &effects));
        view.set_bugs(panel(lang, EffectKind::Bugs, EffectKind::Bug, &bugs));
        view.set_effect_items(list(effects.into_iter().map(Into::into).collect()));
        view.set_bug_items(list(bugs.into_iter().map(Into::into).collect()));
    }

    /// Every card, one in marked, and one that can't go in greyed.
    fn show_library(&mut self, ed: &Editor, cards: &dyn Cards) {
        let (lang, view) = (ed.lang, &ed.patch_cards);
        let slots = cards.slots();
        let held = cards.held();
        let found = matches(ed.search);
        let all = cards.all().into_iter().map(|id| (id, cards.card(lang, id)));
        let mut all: Vec<(usize, Card)> = all.filter(|(_, card)| found(&card.name)).collect();
        match SORTS.get(ed.sort).copied().unwrap_or(Sort::Id) {
            Sort::Id => {}
            Sort::Name => all.sort_by(|a, b| a.1.name.cmp(&b.1.name)),
            Sort::Cost => all.sort_by_key(|(_, card)| (card.slot, card.mb)),
        }
        if ed.descending {
            all.reverse();
        }
        let rows = all.iter().map(|(id, card)| {
            let is_in = place_of(&held, *id).is_some();
            let why_not = (!is_in).then(|| cards.refusal(lang, *id)).flatten();
            let refused = why_not.is_some();
            PatchCardRow {
                note: match is_in {
                    true => t!(lang, "edit-card-installed"),
                    false => why_not.unwrap_or_default(),
                }
                .into(),
                refused,
                bad: refused,
                ..row(slots, card)
            }
        });
        if let Some(rows) = refresh(view.get_rows(), rows.collect()) {
            view.set_rows(rows);
        }
        self.entries = all.into_iter().map(|(id, _)| id).collect();
        view.set_search(ed.search.into());
        view.set_sort(ed.sort as i32);
        view.set_descending(ed.descending);
        let on = ed.focus.filter(|at| at.id == Control::LibRows);
        view.set_on_installed(on.is_some_and(|at| self.is_in(&held, at.row())));
    }
}

/// A card, as its row has it.
fn row(slots: &[&str], card: &Card) -> PatchCardRow {
    let slot = card.slot.and_then(|slot| slots.get(slot));
    PatchCardRow {
        there: true,
        number: card.number.as_str().into(),
        name: card.name.as_str().into(),
        megabytes: card.mb.map(|mb| format!("{mb} MB")).unwrap_or_default().into(),
        slot: slot.copied().unwrap_or_default().into(),
        ..Default::default()
    }
}

/// `effects` said, each once, with how many cards have it.
fn added(effects: Vec<Effect>) -> Vec<String> {
    let mut out: Vec<(String, usize)> = vec![];
    for effect in effects {
        match out.iter_mut().find(|(text, _)| *text == effect.text) {
            Some((_, times)) => *times += 1,
            None => out.push((effect.text, 1)),
        }
    }
    out.into_iter()
        .map(|(text, times)| if times > 1 { format!("{text} ×{times}") } else { text })
        .collect()
}

/// How many of `count` lines are shown where there is room for `room`, the
/// last line then saying how many more there are.
fn fits(count: usize, room: usize) -> usize {
    if count > room {
        room - 1
    } else {
        count
    }
}

/// A panel's lines, under its title.
fn panel(lang: &LanguageIdentifier, title: EffectKind, kind: EffectKind, items: &[String]) -> ModelRc<EffectLine> {
    let line = |kind, text: &str| EffectLine {
        kind,
        text: text.into(),
        ..Default::default()
    };
    let shown = fits(items.len(), LINES);
    let mut out = vec![line(title, "")];
    out.extend(items[..shown].iter().map(|item| line(kind, item)));
    if items.is_empty() {
        out.push(line(EffectKind::Nothing, ""));
    } else if shown < items.len() {
        let more = t!(lang, "edit-more", count = (items.len() - shown) as i64);
        out.push(line(EffectKind::More, &more));
    }
    list(out)
}

/// A group of the strip's: a card's effects, or its bugs.
fn group(lang: &LanguageIdentifier, effects: &[Effect], bug: bool) -> ModelRc<PatchCardLine> {
    let of: Vec<&Effect> = effects.iter().filter(|effect| effect.bug == bug).collect();
    let shown = fits(of.len(), GROUP_LINES);
    let mut out: Vec<PatchCardLine> = of[..shown]
        .iter()
        .map(|effect| PatchCardLine {
            text: effect.text.as_str().into(),
            bug,
        })
        .collect();
    if shown < of.len() {
        out.push(PatchCardLine {
            text: t!(lang, "edit-more", count = (of.len() - shown) as i64).into(),
            bug: false,
        });
    }
    list(out)
}

impl Page for CardsPage {
    fn tab(&self) -> Tab {
        self.tab
    }

    fn sorts(&self, ed: &Editor) -> Vec<String> {
        let lang = ed.lang;
        let slotted = with(ed, |cards| !cards.slots().is_empty());
        let name = |sort| match sort {
            Sort::Id => t!(lang, "patch-card-sort-id"),
            Sort::Name => t!(lang, "patch-card-sort-name"),
            Sort::Cost if slotted => t!(lang, "edit-slot"),
            Sort::Cost => t!(lang, "patch-card-sort-mb"),
        };
        SORTS.into_iter().map(name).collect()
    }

    fn main(&self, _upright: bool) -> Control {
        Control::Card
    }

    fn show(&mut self, ed: &Editor, view: &EditView) {
        view.set_page(EditorTab::PatchCards);
        with(ed, |cards| {
            self.show_held(ed, cards);
            self.show_library(ed, cards);
        });
    }

    /// (The mark follows the cursor; why a card didn't go in is said until
    /// the focus moves.)
    fn focused(&mut self, ed: &Editor, at: Key) -> bool {
        let view = &ed.patch_cards;
        view.set_in_library(at.id.part() == Some(Part::Library));
        let on_row = at.id == Control::LibRows;
        if on_row {
            self.row = at.row();
        }
        view.set_on_installed(on_row && with(ed, |cards| self.is_in(&cards.held(), at.row())));
        let moved = at.id == Control::Card && self.at != at.row();
        if moved {
            self.at = at.row();
        }
        let said = !std::mem::take(&mut self.notice).is_empty();
        moved || said
    }

    fn detail(&self, _ed: &Editor, _at: Key) -> Option<Detail> {
        None
    }

    fn aside(&self, ed: &Editor, shown: Option<Key>, _view: &EditView) {
        let lang = ed.lang;
        let detail = with(ed, |cards| {
            let row = shown.filter(|at| at.id == Control::LibRows).map(Key::row);
            let (id, fault) = match row.and_then(|row| self.entries.get(row)) {
                Some(&id) => {
                    let is_in = place_of(&cards.held(), id).is_some();
                    let why_not = (!is_in).then(|| cards.refusal(lang, id)).flatten();
                    (Some(id), why_not.unwrap_or_default())
                }
                None => {
                    let at = shown.filter(|at| at.id == Control::Card).map_or(self.at, Key::row);
                    let id = cards.held().get(at).copied().flatten().map(|card| card.id);
                    (id, id.map(|_| cards.wrong(lang, at).join(" · ")).unwrap_or_default())
                }
            };
            let said = PatchCardDetail {
                problem: self.notice.as_str().into(),
                fault: fault.into(),
                ..Default::default()
            };
            let Some(id) = id else { return said };
            let card = cards.card(lang, id);
            let mb = card.mb.map(|mb| format!("{mb} MB"));
            let slot = card.slot.and_then(|slot| cards.slots().get(slot));
            let slot = slot.map(|slot| format!("{} {slot}", t!(lang, "edit-slot")));
            PatchCardDetail {
                there: true,
                number: card.number.into(),
                name: card.name.into(),
                facts: mb.into_iter().chain(slot).collect::<Vec<_>>().join(" · ").into(),
                first_title: t!(lang, "edit-effects").into(),
                first: group(lang, &card.effects, false),
                second_title: t!(lang, "edit-bugs").into(),
                second: group(lang, &card.effects, true),
                ..said
            }
        });
        ed.patch_cards.set_detail(detail);
    }

    fn acts(&self, ed: &Editor, at: Key) -> RowActs {
        if at.id != Control::Card {
            return no_acts();
        }
        with(ed, |cards| match cards.held().get(at.row()).copied().flatten() {
            Some(card) => RowActs {
                switch: cards.switch(at.row()).is_some(),
                is_on: card.enabled,
                remove: true,
                ..acts_of(at)
            },
            None => no_acts(),
        })
    }

    fn does(&self, ed: &Editor, at: Key) -> Option<String> {
        let held = with(ed, |cards| cards.held());
        Some(match at.id {
            Control::LibRows if self.is_in(&held, at.row()) => t!(ed.lang, "hint-remove"),
            Control::LibRows => t!(ed.lang, "hint-add"),
            Control::Card => t!(ed.lang, "edit-library"),
            _ => return None,
        })
    }

    fn hints(&self, ed: &Editor) -> Hints {
        match self.moving {
            Some(_) => moving_hints(ed.lang),
            None => Hints::Row(crate::edit::row_hints(self, ed)),
        }
    }

    /// (A slot's card can be in no other.)
    fn reorders(&self) -> bool {
        self.tab == Tab::PatchCards
    }

    fn activate(&mut self, ed: &Editor, at: Key) -> Vec<Do> {
        let library = match self.entries.len() {
            0 => Key::new(Control::LibSearch, 0),
            rows => Key::new(Control::LibRows, self.row.min(rows - 1) as i32),
        };
        with(ed, |cards| match at.id {
            Control::Card if self.moving.is_some() => {
                self.moving = None;
                vec![]
            }
            // The keys go on to the library, and a phone's opens. The
            // pointer goes there by itself.
            Control::Card => {
                self.at = at.row();
                // (To the first of the slot's own, if it isn't on one.)
                let goes_in = |id: &usize| cards.card(ed.lang, *id).slot == Some(self.at);
                let library = match self.entries.get(library.row()).is_some_and(goes_in) {
                    true => library,
                    false => self
                        .entries
                        .iter()
                        .position(goes_in)
                        .map_or(library, |row| Key::new(Control::LibRows, row as i32)),
                };
                match (ed.upright, ed.keys) {
                    (true, _) => vec![Do::Library(Some(library))],
                    (false, true) => vec![Do::Focus(library)],
                    (false, false) => vec![],
                }
            }
            Control::LibRows => self.put(ed, cards, at.row(), None),
            Control::LibRemove => {
                let out = self.take_out(cards, self.at);
                out.into_iter().chain(self.back()).collect()
            }
            Control::LibUp => match self.at.checked_sub(1) {
                Some(to) => self.shift(ed, cards, self.at, to),
                None => vec![],
            },
            Control::LibDown => self.shift(ed, cards, self.at, self.at + 1),
            Control::Clear => {
                self.start_over();
                [Do::Edit(cards.clear())].into_iter().chain(self.back()).collect()
            }
            _ => vec![],
        })
    }

    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        let at = ed.focus?;
        with(ed, |cards| {
            let held = cards.held();
            // (In the library, a card that is in is taken out, as Enter
            // does.)
            if at.id == Control::LibRows && key == EditKey::Remove && self.is_in(&held, at.row()) {
                return Some(self.put(ed, cards, at.row(), None));
            }
            if at.id != Control::Card {
                return None;
            }
            let at = at.row();
            Some(match key {
                EditKey::Regular => CardsPage::switch(cards, at),
                EditKey::Remove => self.take_out(cards, at),
                EditKey::Move if self.reorders() => {
                    self.moving = match self.moving {
                        None if at < held.len() => Some(at),
                        _ => None,
                    };
                    vec![]
                }
                _ => return None,
            })
        })
    }

    /// (A row being moved goes with the focus.)
    fn go(&mut self, ed: &Editor, dir: Direction) -> Option<Vec<Do>> {
        let from = self.moving?;
        with(ed, |cards| {
            let to = match dir {
                Direction::Up => from.checked_sub(1),
                Direction::Down => Some(from + 1).filter(|&to| to < cards.held().len()),
                Direction::Left | Direction::Right => None,
            };
            let Some(to) = to else { return Some(vec![]) };
            let done = self.shift(ed, cards, from, to);
            self.moving = Some(to);
            Some(done)
        })
    }

    fn escape(&mut self, _ed: &Editor) -> Option<Vec<Do>> {
        self.moving.take().map(|_| vec![])
    }

    fn home(&mut self, ed: &Editor) -> Option<Key> {
        (!ed.on(Control::Card)).then(|| Key::new(Control::Card, self.at as i32))
    }

    /// (A card in at the place, past the last at the end; one with a slot
    /// in it, wherever it is let go.)
    fn lands(&self, ed: &Editor, from: Key, onto: usize) -> Option<Landing> {
        with(ed, |cards| {
            let count = cards.held().len();
            match (from.id, cards.slots().is_empty()) {
                (Control::LibRows, false) => {
                    let id = *self.entries.get(from.row())?;
                    cards.card(ed.lang, id).slot.map(Landing::On)
                }
                (Control::LibRows, true) => Some(Landing::Between(onto.min(count))),
                (_, false) => None,
                (_, true) => Some(Landing::Between(onto.min(count.checked_sub(1)?))),
            }
        })
    }

    fn dropped(&mut self, ed: &Editor, from: Key, to: Landing) -> Vec<Do> {
        let (Landing::On(to) | Landing::Between(to)) = to;
        with(ed, |cards| match from.id {
            Control::LibRows => self.put(ed, cards, from.row(), Some(to)),
            _ => self.shift(ed, cards, from.row(), to),
        })
    }

    fn clear(&mut self, ed: &Editor) -> Option<Edit> {
        self.start_over();
        Some(with(ed, |cards| cards.clear()))
    }

    fn leave(&mut self) -> Vec<Edit> {
        self.start_over();
        self.row = 0;
        vec![]
    }

    /// (The box of a card, which turns it on and off.)
    fn chose(&mut self, ed: &Editor, id: Control, row: usize, _what: i32) -> Vec<Do> {
        match id {
            Control::Card => with(ed, |cards| CardsPage::switch(cards, row)),
            _ => vec![],
        }
    }
}

impl CardsPage {
    fn start_over(&mut self) {
        self.at = 0;
        self.moving = None;
        self.notice.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn effect(text: &str) -> Effect {
        Effect {
            text: text.into(),
            bug: false,
        }
    }

    #[test]
    fn an_effect_several_cards_have_is_said_once() {
        let does = ["HP+50", "SuperArmor", "HP+50"].map(effect);
        assert_eq!(added(does.into()), ["HP+50 ×2", "SuperArmor"]);
    }

    #[test]
    fn the_last_line_of_too_many_says_how_many_more() {
        assert_eq!(fits(0, 4), 0);
        assert_eq!(fits(4, 4), 4);
        assert_eq!(fits(5, 4), 3);
    }
}
