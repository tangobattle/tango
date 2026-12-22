//! The patch cards, edited: those in on the left, in order, and every card
//! on the right. A card chosen there goes in at the end, or comes out if it
//! is in; one that would take the cards past their MB doesn't go in.

use super::name;
use crate::edit::{acts_of, matches, no_acts, set_left, Do, EditKey, Editor, Hints, Landing, Page};
use crate::folder::edit::moving_hints;
use crate::rows::list;
use crate::{rules, BuildCount, Detail, EditPage, EditRow, EditView, RowActs, Tab};
use tango_gamesupport_common_dataview::build;
use tango_gamesupport_common_dataview::model::{Edit, PatchCard56Edit, SaveModel};
use tango_i18n::t;
use tango_ui::{Control, Direction, Key};
use unic_langid::LanguageIdentifier;

/// What the list of cards sorts by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Id,
    Name,
    Mb,
}

const SORTS: [Sort; 3] = [Sort::Id, Sort::Name, Sort::Mb];

#[derive(Default)]
pub struct CardsPage {
    /// The row being moved.
    moving: Option<usize>,
    /// What each row of the list of cards is.
    entries: Vec<usize>,
}

impl CardsPage {
    /// A card of the list put in at the end; one that is in taken out
    /// again. One that would take the cards past their MB isn't put in:
    /// why is said.
    fn toggle(&self, ed: &Editor, id: usize) -> Vec<Do> {
        if let Some(slot) = card_in(ed.model, id) {
            return vec![Do::Edit(Edit::PatchCard56s(PatchCard56Edit::RemoveCard { slot }))];
        }
        if let Some(mb) = card_too_big(ed.model, id) {
            return vec![Do::Say(t!(ed.lang, "edit-card-needs", mb = mb as i64))];
        }
        vec![Do::Edit(Edit::PatchCard56s(PatchCard56Edit::AddCard { id }))]
    }

    /// A card of the list put in before the one at `to` (past the last, at
    /// the end), or moved there if it is in.
    fn put_at(&mut self, ed: &Editor, row: usize, to: usize) -> Vec<Do> {
        let Some(&id) = self.entries.get(row) else {
            return vec![];
        };
        let count = count(ed.model);
        if let Some(at) = card_in(ed.model, id) {
            return self.move_row(ed.model, at, to.min(count.saturating_sub(1)));
        }
        let mut done = self.toggle(ed, id);
        // (It goes in at the end, and from there to its place.)
        if matches!(done[..], [Do::Edit(_)]) && to < count {
            self.moving = None;
            done.push(Do::Edit(Edit::PatchCard56s(PatchCard56Edit::MoveCard {
                from: count,
                to,
            })));
            done.push(Do::Focus(Key::new(Control::EditLeft, to as i32)));
        }
        done
    }

    /// The card at a place moved to another, and the focus with it.
    fn move_row(&mut self, model: &SaveModel, from: usize, to: usize) -> Vec<Do> {
        let count = count(model);
        if from >= count || to >= count {
            return vec![];
        }
        self.moving = None;
        let edit = (from != to).then_some(Do::Edit(Edit::PatchCard56s(PatchCard56Edit::MoveCard { from, to })));
        edit.into_iter()
            .chain([Do::Focus(Key::new(Control::EditLeft, to as i32))])
            .collect()
    }
}

/// How many cards are in.
fn count(model: &SaveModel) -> usize {
    model.save.view_patch_card56s().map(|v| v.count()).unwrap_or(0)
}

/// Where card `id` is in the list, if it is.
fn card_in(model: &SaveModel, id: usize) -> Option<usize> {
    let cards = model.save.view_patch_card56s()?;
    (0..cards.count()).position(|slot| cards.patch_card(slot).is_some_and(|c| c.id == id))
}

/// The MB card `id` has, if it would take the cards past theirs.
fn card_too_big(model: &SaveModel, id: usize) -> Option<u32> {
    let used = build::patch_card56_total_mb(model.save.as_ref(), model.assets.as_ref()).unwrap_or(0);
    let mb = model.assets.patch_card56(id)?.mb() as u32;
    (used + mb > build::MAX_PATCH_CARD56_MB).then_some(mb)
}

fn card_detail(lang: &LanguageIdentifier, model: &SaveModel, id: usize) -> Detail {
    let info = model.assets.patch_card56(id);
    let effects = info.as_ref().map(|c| c.effects()).unwrap_or_default();
    let effects: Vec<String> = effects.iter().filter_map(|e| e.name.clone()).collect();
    let mb = info.map(|c| (t!(lang, "folder-sort-mb"), format!("{} MB", c.mb())));
    Detail {
        name: name(lang, model, id),
        text: effects.join("\n"),
        facts: mb.into_iter().collect(),
        ..Default::default()
    }
}

impl Page for CardsPage {
    fn tab(&self) -> Tab {
        Tab::PatchCards
    }

    fn sorts(&self, ed: &Editor) -> Vec<String> {
        let name = |sort| match sort {
            Sort::Id => t!(ed.lang, "patch-card-sort-id"),
            Sort::Name => t!(ed.lang, "patch-card-sort-name"),
            Sort::Mb => t!(ed.lang, "patch-card-sort-mb"),
        };
        SORTS.into_iter().map(name).collect()
    }

    fn show(&mut self, ed: &Editor, view: &EditView) {
        let (lang, model) = (ed.lang, ed.model);
        view.set_page(EditPage::Lists);
        view.set_drags(true);
        let Some(cards) = model.save.view_patch_card56s() else {
            return;
        };
        let used = build::patch_card56_total_mb(model.save.as_ref(), model.assets.as_ref()).unwrap_or(0);
        let over = build::patch_card56_overflow_slots(model.save.as_ref(), model.assets.as_ref());
        let rows = (0..cards.count()).filter_map(|slot| {
            let card = cards.patch_card(slot)?;
            let info = model.assets.patch_card56(card.id);
            Some(EditRow {
                place: (slot + 1).to_string().into(),
                name: name(lang, model, card.id).into(),
                side: info.map(|c| format!("{}MB", c.mb())).unwrap_or_default().into(),
                off: !card.enabled,
                bad: over.contains(&slot),
                picked: self.moving == Some(slot),
                ..Default::default()
            })
        });
        // (And an empty row after them, where one dragged in goes at the end.)
        let gap = EditRow {
            place: (cards.count() + 1).to_string().into(),
            name: "—".into(),
            off: true,
            ..Default::default()
        };
        let registered: Vec<usize> = (0..cards.count())
            .filter_map(|s| cards.patch_card(s))
            .map(|c| c.id)
            .collect();
        set_left(view, rows.chain([gap]).collect());
        view.set_left_title(t!(lang, "save-tab-patch-cards").into());
        view.set_left_count(t!(lang, "patch-card-edit-count", count = registered.len() as i64).into());
        let limit = build::MAX_PATCH_CARD56_MB;
        view.set_left_short(used > limit);
        let mb = BuildCount {
            text: t!(lang, "patch-card-edit-mb", mb = used as i64, limit = limit as i64).into(),
            over: used > limit,
        };
        view.set_counts(list(vec![mb]));

        let found = matches(ed.search);
        let mut ids: Vec<(usize, String, u8)> = vec![];
        for id in 0..model.assets.num_patch_card56s() {
            let Some(info) = model.assets.patch_card56(id) else {
                continue;
            };
            let Some(name) = info.name().filter(|n| !n.trim().is_empty()) else {
                continue;
            };
            if found(&name) {
                ids.push((id, name, info.mb()));
            }
        }
        match SORTS.get(ed.sort).copied().unwrap_or(Sort::Id) {
            Sort::Name => ids.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0))),
            Sort::Mb => ids.sort_by(|a, b| a.2.cmp(&b.2).then(a.0.cmp(&b.0))),
            Sort::Id => {}
        }
        // (One in says so: Enter takes it out again. One that wouldn't fit is
        // greyed, and says why.)
        let rows = ids.iter().map(|(id, name, mb)| {
            let is_in = registered.contains(id);
            let too_big = !is_in && card_too_big(model, *id).is_some();
            EditRow {
                name: name.as_str().into(),
                side: format!("{mb}MB").into(),
                note: match (is_in, too_big) {
                    (true, _) => t!(lang, "edit-card-installed"),
                    (false, true) => t!(lang, "edit-card-needs", mb = *mb as i64),
                    (false, false) => String::new(),
                }
                .into(),
                off: too_big,
                bad: too_big,
                ..Default::default()
            }
        });
        view.set_right(list(rows.collect()));
        view.set_right_title(t!(lang, "edit-cards").into());
        self.entries = ids.into_iter().map(|(id, _, _)| id).collect();
    }

    fn detail(&self, ed: &Editor, at: Key) -> Option<Detail> {
        let (lang, model) = (ed.lang, ed.model);
        match at.id {
            Control::EditLeft => {
                let card = model.save.view_patch_card56s()?.patch_card(at.row())?;
                Some(Detail {
                    wrong: rules::on_slot(lang, model, Tab::PatchCards, at.row()),
                    ..card_detail(lang, model, card.id)
                })
            }
            Control::EditRight => Some(card_detail(lang, model, *self.entries.get(at.row())?)),
            _ => None,
        }
    }

    fn acts(&self, ed: &Editor, at: Key) -> RowActs {
        match at.id == Control::EditLeft && at.row() < count(ed.model) {
            true => RowActs {
                remove: true,
                ..acts_of(at)
            },
            false => no_acts(),
        }
    }

    fn does(&self, ed: &Editor, at: Key) -> Option<String> {
        if at.id != Control::EditRight {
            return None;
        }
        Some(match self.entries.get(at.row()) {
            Some(&id) if card_in(ed.model, id).is_some() => t!(ed.lang, "hint-remove"),
            _ => t!(ed.lang, "hint-add"),
        })
    }

    fn hints(&self, ed: &Editor) -> Hints {
        match self.moving {
            Some(_) => moving_hints(ed.lang),
            None => Hints::Row(crate::edit::row_hints(self, ed)),
        }
    }

    fn reorders(&self) -> bool {
        true
    }

    fn activate(&mut self, ed: &Editor, at: Key) -> Vec<Do> {
        match at.id {
            Control::EditLeft => {
                self.moving = None;
                vec![]
            }
            Control::EditRight => match self.entries.get(at.row()) {
                Some(&id) => self.toggle(ed, id),
                None => vec![],
            },
            _ => vec![],
        }
    }

    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        let at = ed.focus.filter(|at| at.id == Control::EditLeft)?.row();
        let holds = at < count(ed.model);
        Some(match key {
            EditKey::Move => {
                self.moving = match self.moving {
                    None if holds => Some(at),
                    _ => None,
                };
                vec![]
            }
            EditKey::Remove if holds => {
                self.moving = None;
                vec![Do::Edit(Edit::PatchCard56s(PatchCard56Edit::RemoveCard { slot: at }))]
            }
            EditKey::Remove => vec![],
            _ => return None,
        })
    }

    /// (A row being moved goes with the focus.)
    fn go(&mut self, ed: &Editor, dir: Direction) -> Option<Vec<Do>> {
        let from = self.moving?;
        let to = match dir {
            Direction::Up => from.checked_sub(1),
            Direction::Down => Some(from + 1).filter(|&to| to < count(ed.model)),
            Direction::Left | Direction::Right => None,
        };
        let Some(to) = to else { return Some(vec![]) };
        let done = self.move_row(ed.model, from, to);
        self.moving = Some(to);
        Some(done)
    }

    fn escape(&mut self, _ed: &Editor) -> Option<Vec<Do>> {
        self.moving.take().map(|_| vec![])
    }

    fn drags(&self) -> bool {
        true
    }

    /// (A card in at the place, past the last at the end.)
    fn lands(&self, ed: &Editor, from: Key, onto: usize) -> Option<Landing> {
        let count = count(ed.model);
        Some(Landing::Between(match from.id {
            Control::EditRight => onto.min(count),
            _ => onto.min(count.checked_sub(1)?),
        }))
    }

    fn dropped(&mut self, ed: &Editor, from: Key, to: Landing) -> Vec<Do> {
        let (Landing::On(to) | Landing::Between(to)) = to;
        match from.id {
            Control::EditRight => self.put_at(ed, from.row(), to),
            _ => self.move_row(ed.model, from.row(), to),
        }
    }

    fn clear(&mut self, _ed: &Editor) -> Option<Edit> {
        self.moving = None;
        Some(Edit::PatchCard56s(PatchCard56Edit::ClearAll))
    }

    fn leave(&mut self) -> Vec<Edit> {
        self.moving = None;
        vec![]
    }
}
