//! A party, edited, on the page Tango shares with Nettai
//! (`@tayne-battlenetwork/party.slint`): the navis a save brings along, each
//! with the programs filling its gauge, and beside them the navis there are,
//! and the programs for the one chosen.
//!
//! Who can be in the party, and what the programs are, is the game's
//! ([`Party`], [`GameUi::party`](crate::GameUi::party)).

use crate::edit::{matches, refresh, Do, EditKey, Editor, Landing, Page, RowActs};
use crate::groups::{said, show_groups, Groups};
use crate::rows::list;
use crate::{rules, EditView, EditorTab, Tab};
use crate::{FolderGroup, PartnerCard, PartyFace, PartyPlace, PartyRow, PartySlot, PartySlotKind, StatLine};
use slint::{Color, Image};
use tango_gamesupport_common_dataview::model::Edit;
use tango_i18n::t;
use tango_ui::{Control, Key, Part};
use tayne_battlenetwork::folder::Group;
use unic_langid::LanguageIdentifier;

/// A game's party, and what a save has of it.
pub trait Party {
    /// The most navis it has.
    fn room(&self) -> usize;

    /// The most programs a navi carries.
    fn program_room(&self) -> usize;

    /// Who is in it, in their order.
    fn members(&self) -> Vec<Member>;

    /// The navis that can be in it.
    fn navis(&self) -> Vec<usize>;

    /// Every program there is.
    fn programs(&self) -> Vec<usize>;

    fn navi(&self, lang: &LanguageIdentifier, id: usize) -> Navi;

    fn program(&self, id: usize) -> Program;

    /// The slots navi `id`'s gauge has.
    fn gauge(&self, id: usize) -> usize;

    /// What the game's rules have against program `at` of member `member`,
    /// or against any of that member's.
    fn wrong(&self, lang: &LanguageIdentifier, member: usize, at: Option<usize>) -> Vec<String>;

    /// The party made `members`.
    fn set(&self, members: Vec<Member>) -> Edit;
}

/// A navi in the party, and the programs it carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Member {
    pub navi: usize,
    pub programs: Vec<usize>,
}

/// What a navi is.
#[derive(Default)]
pub struct Navi {
    pub name: String,
    pub face: Image,
    /// Its numbers, as the save has them, with what its programs add.
    pub stats: Vec<StatLine>,
}

/// What a program is.
#[derive(Default)]
pub struct Program {
    pub name: String,
    /// The slots of a gauge it fills.
    pub cost: usize,
    pub color: Color,
    pub text: String,
}

/// A row of the party's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    /// A member.
    Head(usize),
    /// A member's program.
    Program(usize, usize),
    /// Under a member's programs, while there is room for another.
    End(usize),
    /// A place nobody is in.
    Open,
}

impl Slot {
    /// Whether it is a card's own row.
    fn is_head(self) -> bool {
        matches!(self, Slot::Head(_) | Slot::Open)
    }

    /// Where a program goes while it is the one chosen: with a navi, after
    /// that navi's last.
    fn for_program(self) -> Slot {
        match self {
            Slot::Head(i) => Slot::End(i),
            slot => slot,
        }
    }

    fn member(self) -> Option<usize> {
        match self {
            Slot::Head(i) | Slot::Program(i, _) | Slot::End(i) => Some(i),
            Slot::Open => None,
        }
    }
}

/// The party's rows: each member, their programs under them, and room for
/// another; and the places nobody is in. `counts`: how many programs each
/// member carries.
fn slots_of(counts: &[usize], room: usize, program_room: usize) -> Vec<Slot> {
    let mut out = vec![];
    for (i, &count) in counts.iter().enumerate() {
        out.push(Slot::Head(i));
        out.extend((0..count).map(|k| Slot::Program(i, k)));
        if count < program_room {
            out.push(Slot::End(i));
        }
    }
    out.extend((counts.len()..room).map(|_| Slot::Open));
    out
}

/// The row a program let go on row `onto` goes before: under a member, that
/// member's first.
fn gap_at(slots: &[Slot], onto: usize) -> Option<usize> {
    match *slots.get(onto)? {
        Slot::Head(_) => Some(onto + 1),
        Slot::Program(..) | Slot::End(_) => Some(onto),
        Slot::Open => None,
    }
}

/// Where a program that goes before row `gap` goes: whose, and where among
/// that member's.
fn place_at(slots: &[Slot], gap: usize) -> Option<(usize, usize)> {
    let end = |i| {
        slots
            .iter()
            .filter(|s| matches!(s, Slot::Program(of, _) if *of == i))
            .count()
    };
    match slots.get(gap) {
        Some(&Slot::Program(i, k)) => Some((i, k)),
        Some(&Slot::End(i)) => Some((i, end(i))),
        // (Past the last program of a member with no room for another.)
        _ => {
            let i = slots.get(gap.checked_sub(1)?)?.member()?;
            Some((i, end(i)))
        }
    }
}

/// The row that names who row `onto` is of; or a place nobody is in, itself.
fn head_at(slots: &[Slot], onto: usize) -> Option<usize> {
    match slots.get(onto)?.member() {
        Some(i) => slots.iter().position(|&slot| slot == Slot::Head(i)),
        None => Some(onto),
    }
}

#[derive(Default)]
pub struct PartyPage {
    /// The row the cursor was last on: the programs are for its navi.
    at: usize,
    /// The navis there are, and what each row of the programs is.
    navis: Vec<usize>,
    entries: Vec<usize>,
    /// The library's row the focus was last on.
    row: usize,
    groups: Groups,
    /// Why the last one wasn't put in.
    notice: String,
    /// Those refused, counted: the row shakes.
    refused: i32,
}

/// The save's party as it is, and its rows.
struct Now<'a> {
    party: &'a dyn Party,
    members: Vec<Member>,
    slots: Vec<Slot>,
}

impl Now<'_> {
    fn of<'a>(ed: &Editor<'a>) -> Option<Now<'a>> {
        let party = ed.game.party()?;
        let members = party.members();
        let counts: Vec<usize> = members.iter().map(|m| m.programs.len()).collect();
        let slots = slots_of(&counts, party.room(), party.program_room());
        Some(Now { party, members, slots })
    }

    fn slot(&self, at: usize) -> Slot {
        self.slots.get(at).copied().unwrap_or(Slot::Open)
    }

    fn row_of(&self, slot: Slot) -> Option<usize> {
        self.slots.iter().position(|&s| s == slot)
    }

    fn cost(&self, program: usize) -> usize {
        self.party.program(program).cost
    }

    fn used(&self, member: usize) -> usize {
        let member = self.members.get(member);
        member.map_or(0, |m| m.programs.iter().map(|&p| self.cost(p)).sum())
    }

    /// The slots of a member's gauge that are free.
    fn free(&self, member: usize) -> usize {
        let gauge = self.members.get(member).map_or(0, |m| self.party.gauge(m.navi));
        gauge.saturating_sub(self.used(member))
    }

    /// Why navi `id` can't go in the party.
    fn navi_refusal(&self, lang: &LanguageIdentifier, id: usize) -> Option<String> {
        let is_in = self.members.iter().any(|m| m.navi == id);
        is_in.then(|| t!(lang, "party-in-party"))
    }

    /// Why program `id` can't go in `slot`: in a program's place, or after
    /// a member's last. (With no room in the list there is no row for it,
    /// and nothing to say.)
    fn program_refusal(&self, lang: &LanguageIdentifier, slot: Slot, id: usize) -> Option<String> {
        let member = slot.member()?;
        let programs = &self.members.get(member)?.programs;
        let freed = match slot {
            Slot::Program(_, k) => programs.get(k).map_or(0, |&old| self.cost(old)),
            _ if programs.len() >= self.party.program_room() => return Some(String::new()),
            _ => 0,
        };
        let cost = self.cost(id);
        (cost > self.free(member) + freed).then(|| t!(lang, "party-needs-slots", count = cost as i64))
    }

    /// The party changed, and the focus on `to`, if it is on the party's
    /// rows.
    fn change(&self, ed: &Editor, change: impl FnOnce(&mut Vec<Member>), to: impl Fn(&Now) -> Slot) -> Changed {
        let mut members = self.members.clone();
        change(&mut members);
        let counts: Vec<usize> = members.iter().map(|m| m.programs.len()).collect();
        let then = Now {
            party: self.party,
            slots: slots_of(&counts, self.party.room(), self.party.program_room()),
            members,
        };
        let at = then.row_of(to(&then)).unwrap_or(0);
        let mut done = vec![Do::Edit(self.party.set(then.members))];
        if ed.focus.is_none_or(|key| key.id.part() != Some(Part::Library)) {
            done.push(Do::Focus(Key::new(Control::Slots, at as i32)));
        }
        Changed { at, done }
    }
}

/// What a change does, and the row of the party's it leaves chosen.
struct Changed {
    at: usize,
    done: Vec<Do>,
}

impl PartyPage {
    fn changed(&mut self, changed: Changed) -> Vec<Do> {
        self.at = changed.at;
        self.notice.clear();
        changed.done
    }

    /// The library's row `row` can't go in: it shakes, and why is said.
    fn refuse(&mut self, ed: &Editor, row: usize, why_not: String) -> Vec<Do> {
        self.refused += 1;
        ed.party.set_refused(row as i32);
        ed.party.set_refused_seq(self.refused);
        self.notice = why_not;
        vec![]
    }

    /// The library's navi `row` put in the row `at` of the party's: in the
    /// place of who is there, or where there is nobody. (Its programs are
    /// next.)
    fn put_navi(&mut self, ed: &Editor, now: &Now, row: usize, at: usize) -> Vec<Do> {
        let Some(&navi) = self.navis.get(row) else {
            return vec![];
        };
        if let Some(why_not) = now.navi_refusal(ed.lang, navi) {
            self.notice = why_not;
            return vec![];
        }
        let member = Member { navi, programs: vec![] };
        let place = now.slot(at).member().unwrap_or(now.members.len());
        let set = |members: &mut Vec<Member>| match members.get_mut(place) {
            Some(old) => *old = member,
            None => members.push(member),
        };
        let changed = now.change(ed, set, |_| Slot::End(place));
        self.changed(changed)
    }

    /// The library's program `row` put in the row chosen: in the place of
    /// the one there, or after the navi's last.
    fn put(&mut self, ed: &Editor, now: &Now, row: usize) -> Vec<Do> {
        let Some(&id) = self.entries.get(row) else {
            return vec![];
        };
        let slot = now.slot(self.at).for_program();
        if let Some(why_not) = now.program_refusal(ed.lang, slot, id) {
            return self.refuse(ed, row, why_not);
        }
        let changed = match slot {
            Slot::Program(i, k) => now.change(ed, |m| m[i].programs[k] = id, |_| slot),
            // (The next goes after it.)
            Slot::End(i) => now.change(
                ed,
                |m| m[i].programs.push(id),
                |then| match then.row_of(Slot::End(i)) {
                    Some(_) => Slot::End(i),
                    None => Slot::Program(i, then.members[i].programs.len() - 1),
                },
            ),
            Slot::Head(_) | Slot::Open => return vec![],
        };
        self.changed(changed)
    }

    /// What row `at` holds, taken out: a navi with its programs.
    fn take_out(&mut self, ed: &Editor, now: &Now, at: usize) -> Vec<Do> {
        let changed = match now.slot(at) {
            Slot::Head(i) => now.change(
                ed,
                |m| {
                    m.remove(i);
                },
                |then| match i < then.members.len() {
                    true => Slot::Head(i),
                    false => Slot::Open,
                },
            ),
            Slot::Program(i, k) => now.change(
                ed,
                |m| {
                    m[i].programs.remove(k);
                },
                |then| match k < then.members[i].programs.len() {
                    true => Slot::Program(i, k),
                    false => Slot::End(i),
                },
            ),
            Slot::End(_) | Slot::Open => return vec![],
        };
        self.changed(changed)
    }

    /// The party's rows.
    fn show_slots(&mut self, ed: &Editor, now: &Now) {
        let (lang, view) = (ed.lang, &ed.party);
        let rows = now.slots.iter().map(|&slot| match slot {
            Slot::Head(i) => {
                let member = &now.members[i];
                let navi = now.party.navi(lang, member.navi);
                let gauge = now.party.gauge(member.navi);
                let (mut tones, mut runs) = (vec![], vec![]);
                for (k, &program) in member.programs.iter().enumerate() {
                    let program = now.party.program(program);
                    tones.extend(std::iter::repeat_n(program.color, program.cost));
                    runs.extend(std::iter::repeat_n(k as i32, program.cost));
                }
                // (The free ones are a run of their own.)
                runs.resize(runs.len().max(gauge), member.programs.len() as i32);
                PartySlot {
                    kind: PartySlotKind::Head,
                    face: navi.face,
                    name: navi.name.into(),
                    bad: !now.party.wrong(lang, i, None).is_empty(),
                    gauge: gauge as i32,
                    used: now.used(i) as i32,
                    tones: list(tones),
                    runs: list(runs),
                    ..Default::default()
                }
            }
            Slot::Program(i, k) => PartySlot {
                kind: PartySlotKind::Program,
                row: PartyRow {
                    bad: !now.party.wrong(lang, i, Some(k)).is_empty(),
                    ..program_row(&now.party.program(now.members[i].programs[k]))
                },
                ..Default::default()
            },
            Slot::End(_) => PartySlot {
                kind: PartySlotKind::End,
                ..Default::default()
            },
            Slot::Open => PartySlot {
                kind: PartySlotKind::Open,
                ..Default::default()
            },
        });
        let rows = rows.collect();
        self.at = self.at.min(now.slots.len().saturating_sub(1));
        if let Some(rows) = refresh(view.get_slots(), rows) {
            view.set_slots(rows);
        }
        view.set_slot(self.at as i32);
        view.set_partners(now.members.len() as i32);
        view.set_room(now.party.room() as i32);
        view.set_free(now.slot(self.at).member().map_or(0, |i| now.free(i)) as i32);
        view.set_problems(rules::on_tab(lang, ed.model, ed.game, Tab::Own).join(" · ").into());
    }

    /// The party's cards, and which each row is on. (A card has room for
    /// three programs at least; one nobody is in, for none.)
    fn show_cards(&self, ed: &Editor, now: &Now) {
        const LEAST: usize = 3;
        let (mut cards, mut places) = (vec![], vec![]);
        let (mut over, mut line) = (0, -1);
        for (row, &slot) in now.slots.iter().enumerate() {
            line = if slot.is_head() { -1 } else { line + 1 };
            if slot.is_head() {
                let member = slot.member().and_then(|i| now.members.get(i));
                let of = |s: &&Slot| s.member().is_some() && s.member() == slot.member();
                let lines = match member {
                    Some(_) => (now.slots.iter().filter(of).count() - 1).max(LEAST),
                    None => 0,
                };
                let stats = member.map(|m| now.party.navi(ed.lang, m.navi).stats);
                cards.push(PartnerCard {
                    slot: row as i32,
                    there: member.is_some(),
                    stats: list(stats.unwrap_or_default()),
                    over: over as i32,
                    lines: lines as i32,
                    ..Default::default()
                });
                over += lines;
            }
            places.push(PartyPlace {
                card: cards.len() as i32 - 1,
                line,
            });
        }
        ed.party.set_cards(list(cards));
        ed.party.set_places(list(places));
    }

    /// The navis there are, and the programs for the one chosen; and why
    /// each that can't go in, can't.
    fn show_library(&mut self, ed: &Editor, now: &Now) {
        let (lang, view) = (ed.lang, &ed.party);
        let slot = now.slot(self.at);
        let chosen = slot.member().map(|i| now.members[i].navi);
        self.navis = now.party.navis();
        let faces = self.navis.iter().map(|&id| {
            let navi = now.party.navi(lang, id);
            let why = now.navi_refusal(lang, id).filter(|_| chosen != Some(id));
            PartyFace {
                name: navi.name.into(),
                face: navi.face,
                chosen: chosen == Some(id),
                why: why.unwrap_or_default().into(),
                ..Default::default()
            }
        });
        if let Some(faces) = refresh(view.get_navis(), faces.collect()) {
            view.set_navis(faces);
        }
        let found = matches(ed.search);
        let programs = now.party.programs().into_iter();
        let mut offered: Vec<(usize, Program)> = programs.map(|id| (id, now.party.program(id))).collect();
        offered.retain(|(_, program)| found(&program.name));
        match ed.sort {
            1 => offered.sort_by(|a, b| a.1.name.cmp(&b.1.name)),
            2 => offered.sort_by_key(|(_, program)| program.cost),
            _ => {}
        }
        if ed.descending {
            offered.reverse();
        }
        self.groups.set(offered.iter().map(|(_, program)| match ed.sort {
            1 => said(Group::of_name(&program.name)),
            2 => said(Group {
                key: program.cost as i32,
                title: program.cost.to_string(),
                short: program.cost.to_string(),
            }),
            _ => (0, FolderGroup::default()),
        }));
        show_groups!(ed, view, self.groups, false);
        self.entries = offered.iter().map(|&(id, _)| id).collect();
        let rows = offered.iter().map(|(id, program)| PartyRow {
            why: now
                .program_refusal(lang, slot.for_program(), *id)
                .unwrap_or_default()
                .into(),
            ..program_row(program)
        });
        if let Some(rows) = refresh(view.get_rows(), rows.collect()) {
            view.set_rows(rows);
        }
        let whose = chosen.map(|id| now.party.navi(lang, id).name);
        view.set_whose(whose.unwrap_or_default().into());
        view.set_search(ed.search.into());
        view.set_sort(ed.sort as i32);
        view.set_descending(ed.descending);
    }

    fn start_over(&mut self) {
        self.at = 0;
        self.notice.clear();
    }
}

fn program_row(program: &Program) -> PartyRow {
    PartyRow {
        name: program.name.as_str().into(),
        blocks: program.cost as i32,
        tone: program.color,
        effects: list(vec![program.text.as_str().into()]),
        ..Default::default()
    }
}

impl Page for PartyPage {
    fn tab(&self) -> Tab {
        Tab::Own
    }

    fn main(&self, _upright: bool) -> Control {
        Control::Slots
    }

    /// (The programs', by their places in the page's own:
    /// `Words.party-program-sorts`.)
    fn sorts(&self, ed: &Editor) -> Vec<String> {
        let lang = ed.lang;
        vec![
            t!(lang, "folder-sort-id"),
            t!(lang, "folder-sort-name"),
            t!(lang, "edit-cost"),
        ]
    }

    fn show(&mut self, ed: &Editor, view: &EditView) {
        view.set_page(EditorTab::Party);
        let Some(now) = Now::of(ed) else { return };
        self.show_slots(ed, &now);
        self.show_cards(ed, &now);
        self.show_library(ed, &now);
    }

    /// (The programs are for the row the focus is on; why something didn't
    /// go in is said until the focus moves.)
    fn focused(&mut self, ed: &Editor, at: Key) -> bool {
        ed.party.set_in_library(at.id.part() == Some(Part::Library));
        if at.id == Control::LibRows {
            self.row = at.row();
        }
        let moved = at.id == Control::Slots && self.at != at.row();
        if moved {
            self.at = at.row();
            self.row = 0;
        }
        let said = !std::mem::take(&mut self.notice).is_empty();
        moved || said
    }

    fn aside(&self, ed: &Editor, shown: Option<Key>) {
        let Some(now) = Now::of(ed) else { return };
        let (lang, view) = (ed.lang, &ed.party);
        let row = |id| shown.filter(|at| at.id == id).map(Key::row);
        // (The navi it is on; else the one chosen.)
        let chosen = now.slot(self.at).member().map(|i| now.members[i].navi);
        let on = row(Control::LibNavis).or_else(|| self.navis.iter().position(|&id| Some(id) == chosen));
        view.set_on(on.map_or(-1, |on| on as i32));
        let wrong = match now.slot(row(Control::Slots).unwrap_or(self.at)) {
            Slot::Head(i) => now.party.wrong(lang, i, None),
            Slot::Program(i, k) => now.party.wrong(lang, i, Some(k)),
            Slot::End(_) | Slot::Open => vec![],
        };
        view.set_fault(match self.notice.is_empty() {
            true => wrong.join(" · ").into(),
            false => self.notice.as_str().into(),
        });
    }

    fn acts(&self, ed: &Editor, at: Key) -> RowActs {
        let held = |now: Now| matches!(now.slot(at.row()), Slot::Head(_) | Slot::Program(..));
        match at.id == Control::Slots && Now::of(ed).is_some_and(held) {
            true => RowActs {
                remove: true,
                ..Default::default()
            },
            false => RowActs::default(),
        }
    }

    fn does(&self, ed: &Editor, at: Key) -> Option<String> {
        Some(match at.id {
            Control::Slots => t!(ed.lang, "edit-library"),
            Control::LibRows | Control::LibNavis => t!(ed.lang, "hint-add"),
            _ => return None,
        })
    }

    fn activate(&mut self, ed: &Editor, at: Key) -> Vec<Do> {
        // (From a navi, or a place nobody is in, to the navis; from its
        // programs, to those.)
        let from = Now::of(ed).map_or(Slot::Open, |now| now.slot(self.at));
        let library = match self.entries.len() {
            _ if from.is_head() => Key::new(Control::LibNavis, ed.party.get_on().max(0)),
            0 => Key::new(Control::LibSearch, 0),
            rows => Key::new(Control::LibRows, self.row.min(rows - 1) as i32),
        };
        match at.id {
            // The keys go on to the library, and a phone's opens. The
            // pointer goes there by itself.
            Control::Slots => match (ed.upright, ed.keys) {
                (true, _) => vec![Do::Library(Some(library))],
                (false, true) => vec![Do::Focus(library)],
                (false, false) => vec![],
            },
            Control::Library => vec![Do::Library(Some(library))],
            Control::LibRows => match Now::of(ed) {
                Some(now) => self.put(ed, &now, at.row()),
                None => vec![],
            },
            Control::LibNavis => match Now::of(ed) {
                Some(now) => self.put_navi(ed, &now, at.row(), self.at),
                None => vec![],
            },
            Control::Clear => {
                let focus = Do::Focus(Key::new(Control::Slots, 0));
                self.clear(ed).map(Do::Edit).into_iter().chain([focus]).collect()
            }
            _ => vec![],
        }
    }

    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        let at = ed
            .focus
            .filter(|at| at.id == Control::Slots && key == EditKey::Remove)?;
        Some(self.take_out(ed, &Now::of(ed)?, at.row()))
    }

    fn home(&mut self, ed: &Editor) -> Option<Key> {
        (!ed.on(Control::Slots)).then(|| Key::new(Control::Slots, self.at as i32))
    }

    /// (A navi onto one that is in, or a place nobody is in; a program
    /// among a member's. Why one can't go in is said on the row dragged.)
    fn lands(&self, ed: &Editor, from: Key, onto: usize) -> Option<Landing> {
        let now = Now::of(ed)?;
        let slots = &now.slots;
        let say = |why_not: Option<String>| ed.party.set_drag_why(why_not.unwrap_or_default().into());
        if from.id == Control::LibNavis {
            say(now.navi_refusal(ed.lang, *self.navis.get(from.row())?));
            return head_at(slots, onto).map(Landing::On);
        }
        if from.id == Control::LibRows {
            let id = *self.entries.get(from.row())?;
            let gap = gap_at(slots, onto)?;
            let (member, _) = place_at(slots, gap)?;
            say(now.program_refusal(ed.lang, Slot::End(member), id));
            return Some(Landing::Between(gap));
        }
        match now.slot(from.row()) {
            Slot::Head(i) => {
                let head = head_at(slots, onto)?;
                matches!(now.slot(head), Slot::Head(j) if j != i).then_some(Landing::On(head))
            }
            Slot::Program(i, k) => {
                let from = from.row();
                // (Down its own member's, it goes after the row it is on.)
                let own = now.slot(onto).member() == Some(i);
                let after = own && onto > from && matches!(now.slot(onto), Slot::Program(..));
                let gap = if after { onto + 1 } else { gap_at(slots, onto)? };
                let (member, _) = place_at(slots, gap)?;
                let id = now.members[i].programs[k];
                say((member != i)
                    .then(|| now.program_refusal(ed.lang, Slot::End(member), id))
                    .flatten());
                // (The rows under it are up one, while it is held.)
                Some(Landing::Between(if gap > from { gap - 1 } else { gap }))
            }
            Slot::End(_) | Slot::Open => None,
        }
    }

    fn dropped(&mut self, ed: &Editor, from: Key, to: Landing) -> Vec<Do> {
        let (Landing::On(to) | Landing::Between(to)) = to;
        let Some(now) = Now::of(ed) else { return vec![] };
        if from.id == Control::LibNavis {
            return self.put_navi(ed, &now, from.row(), to);
        }
        if from.id == Control::LibRows {
            let (Some(&id), Some((i, at))) = (self.entries.get(from.row()), place_at(&now.slots, to)) else {
                return vec![];
            };
            if let Some(why_not) = now.program_refusal(ed.lang, Slot::End(i), id) {
                return self.refuse(ed, from.row(), why_not);
            }
            let changed = now.change(ed, |m| m[i].programs.insert(at, id), |_| Slot::Program(i, at));
            return self.changed(changed);
        }
        let from = from.row();
        let changed = match (now.slot(from), now.slot(to)) {
            (Slot::Head(i), Slot::Head(j)) => now.change(ed, |m| m.swap(i, j), |_| Slot::Head(j)),
            (Slot::Program(i, k), _) => {
                // (`to` is where its row would be; the rows from its own on
                // were up one.)
                let gap = if to >= from { to + 1 } else { to };
                let Some((j, place)) = place_at(&now.slots, gap) else {
                    return vec![];
                };
                let id = now.members[i].programs[k];
                let why_not = (j != i)
                    .then(|| now.program_refusal(ed.lang, Slot::End(j), id))
                    .flatten();
                if let Some(why_not) = why_not {
                    self.notice = why_not;
                    return vec![];
                }
                let place = if j == i && place > k { place - 1 } else { place };
                let shift = |m: &mut Vec<Member>| {
                    m[i].programs.remove(k);
                    m[j].programs.insert(place, id);
                };
                now.change(ed, shift, |_| Slot::Program(j, place))
            }
            _ => return vec![],
        };
        self.changed(changed)
    }

    fn clear(&mut self, ed: &Editor) -> Option<Edit> {
        self.start_over();
        Some(ed.game.party()?.set(vec![]))
    }

    /// (The rail's group.)
    fn chose(&mut self, _ed: &Editor, id: Control, row: usize, _what: i32) -> Vec<Do> {
        match id {
            Control::LibJump => self.groups.jump(Control::LibRows, row),
            _ => vec![],
        }
    }

    fn leave(&mut self) -> Vec<Edit> {
        self.start_over();
        self.row = 0;
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two members: one with two programs, one whose list is full with
    /// three; and a place nobody is in.
    fn slots() -> Vec<Slot> {
        slots_of(&[2, 3], 3, 3)
    }

    #[test]
    fn a_member_has_its_programs_and_room_for_another() {
        use Slot::*;
        let first = [Head(0), Program(0, 0), Program(0, 1), End(0)];
        let second = [Head(1), Program(1, 0), Program(1, 1), Program(1, 2)];
        assert_eq!(slots(), [&first[..], &second[..], &[Open]].concat());
    }

    #[test]
    fn a_program_goes_before_the_row_it_is_let_go_on() {
        let slots = slots();
        let place = |onto| place_at(&slots, gap_at(&slots, onto)?);
        // (On a member, before that member's first.)
        assert_eq!(place(0), Some((0, 0)));
        assert_eq!(place(2), Some((0, 1)));
        assert_eq!(place(3), Some((0, 2)));
        assert_eq!(place(4), Some((1, 0)));
        assert_eq!(place(8), None);
        // (After the last of a list with no room.)
        assert_eq!(place_at(&slots, 8), Some((1, 3)));
    }

    #[test]
    fn a_navi_goes_to_a_member_from_any_of_its_rows() {
        let slots = slots();
        assert_eq!(head_at(&slots, 2), Some(0));
        assert_eq!(head_at(&slots, 7), Some(4));
        assert_eq!(head_at(&slots, 8), Some(8));
        assert_eq!(head_at(&slots, 9), None);
    }
}
