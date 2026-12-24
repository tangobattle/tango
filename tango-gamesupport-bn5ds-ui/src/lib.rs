//! BN5 DS's party: the two navis a file brings along, and the programs each
//! carries. In the editor, Enter on a slot's navi picks who it fields; a
//! slot's last row takes the programs list's next one, which goes on that
//! slot's navi. The cross the file brings, and which of the cartridge's
//! files is played, are picked where other games pick their navi.

use tango_gamesupport_bn5ds_dataview::build::{partycust_violations, PartycustViolationKind};
use tango_gamesupport_bn5ds_dataview::edit::{
    AddPartyProgram, ClearPartySlot, PlayFile, RemovePartyProgram, SetCross, SetPartyNavi,
};
use tango_gamesupport_bn5ds_dataview::rom::{Assets, PartyProgramKind};
use tango_gamesupport_bn5ds_dataview::save::{Cross, Save, NUM_TEAM_SLOTS};
use tango_gamesupport_bn5ds_dataview::NUM_PARTY_PROGRAMS;
use tango_gamesupport_common_dataview::model::edit::GameEdit;
use tango_gamesupport_common_dataview::model::{Edit, SaveModel};
use tango_gamesupport_common_ui::rows::{self, navi_name};
use tango_gamesupport_common_ui::{
    shared_tabs, words, Choices, Detail, GameUi, Identity, Lists, OwnLists, OwnTab, Row, State, Tab, Then,
};
use tango_gamesupport_common_ui::{BuildData, BuildLine, ChipCell, EditRow};
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

/// The library's Rust (`ui/lib.slint`): the window refers to what it
/// shares through here.
pub mod markup {
    slint::include_modules!();
}

/// BN5 DS's UI over `model`, if its save is BN5 DS's.
pub fn open(model: &SaveModel) -> Option<Box<dyn GameUi + '_>> {
    Some(Box::new(Party {
        model,
        save: model.save.as_any().downcast_ref()?,
        cart: model.assets.underlying_any().downcast_ref()?,
    }))
}

struct Party<'a> {
    model: &'a SaveModel,
    save: &'a Save,
    cart: &'a Assets,
}

/// A row of the editor's left list.
#[derive(Clone, Copy)]
enum Left {
    /// A slot's navi.
    Member(usize),
    /// A slot's program, by where it is in the slot's own list.
    Program { slot: usize, at: usize, program: usize },
    /// Under a slot's programs: where another goes.
    End(usize),
}

impl Left {
    fn slot(self) -> usize {
        match self {
            Left::Member(slot) | Left::Program { slot, .. } | Left::End(slot) => slot,
        }
    }
}

fn edit(edit: impl GameEdit + 'static) -> Edit {
    Edit::Game(std::sync::Arc::new(edit))
}

/// Whether `a` is the cross `b` is, the two BassCrosses being one.
fn same(a: Cross, b: Cross) -> bool {
    a == b || (a.is_bass() && b.is_bass())
}

/// Why a program breaks the party's rules; `cost` is what it takes, when
/// the cart says.
fn reason(lang: &LanguageIdentifier, cost: Option<u8>, kind: PartycustViolationKind) -> String {
    match (cost, kind) {
        (Some(cost), PartycustViolationKind::GaugeExceeded { used, limit }) => t!(
            lang,
            "build-violation-partycust-gauge-with-program",
            cost = cost as i64,
            used = used as i64,
            limit = limit as i64
        ),
        (None, PartycustViolationKind::GaugeExceeded { used, limit }) => t!(
            lang,
            "build-violation-partycust-gauge",
            used = used as i64,
            limit = limit as i64
        ),
        (_, PartycustViolationKind::TooManyCopies { used, limit }) => t!(
            lang,
            "build-violation-partycust-copies",
            used = used as i64,
            limit = limit as i64
        ),
    }
}

impl Party<'_> {
    fn program_name(&self, program: usize) -> String {
        let name = self.cart.party_program(program).and_then(|p| p.name());
        name.unwrap_or_else(|| format!("#{program}"))
    }

    fn cost(&self, program: usize) -> Option<u8> {
        self.cart.party_program(program).map(|p| p.cost())
    }

    /// What the gauge paints a program's blocks, and its row's mark: one
    /// color per family, read off the cart's kind byte. The four are the
    /// game's own panel's, sampled from it (the cart keeps them in a palette
    /// nothing indexes by kind).
    fn color(&self, program: usize) -> slint::Color {
        let [r, g, b] = match self.cart.party_program(program).and_then(|p| p.kind()) {
            Some(PartyProgramKind::MaxHp) => [0xfb, 0x30, 0x20],
            Some(PartyProgramKind::Attack) => [0xfb, 0xfb, 0x20],
            Some(PartyProgramKind::ChipAttack) => [0x49, 0xa2, 0xfb],
            Some(PartyProgramKind::Special) | None => [0xfb, 0xfb, 0xfb],
        };
        slint::Color::from_rgb_u8(r, g, b)
    }

    /// A slot's navi, or that there's none.
    fn member(&self, lang: &LanguageIdentifier, slot: usize) -> String {
        match self.save.view_party().navi(slot) {
            Some(navi) => navi_name(self.model, navi),
            None => t!(lang, "bn5ds-team-none"),
        }
    }

    /// The numbers a navi's PARTY STATUS card shows (the record keeps
    /// ATTACK from 0, the card from 1).
    fn stats(&self, lang: &LanguageIdentifier, navi: usize) -> Vec<(String, String)> {
        let chip_attack = self.save.navi_chip_attack(navi, self.cart);
        vec![
            (t!(lang, "navi-base-hp"), self.save.navi_hp(navi).to_string()),
            (t!(lang, "navi-buster-attack"), self.attack(navi).to_string()),
            (t!(lang, "bn5ds-chip-attack"), chip_attack.to_string()),
        ]
    }

    fn attack(&self, navi: usize) -> u32 {
        self.save.partycust_bonus(navi).attack as u32 + 1
    }

    /// What a slot's programs cost, of what its gauge holds.
    fn gauge(&self, slot: usize) -> (u32, u32) {
        let party = self.save.view_party();
        (
            party.cost(slot, self.cart) as u32,
            party.capacity(slot, self.cart) as u32,
        )
    }

    /// One slot, to look at: who it fields, and what they carry.
    fn lines(&self, lang: &LanguageIdentifier, slot: usize) -> Vec<BuildLine> {
        let named = |name: String| ChipCell {
            there: true,
            name: name.into(),
            ..Default::default()
        };
        let party = self.save.view_party();
        let Some(navi) = party.navi(slot) else {
            return vec![rows::heading(t!(lang, "bn5ds-team-none"))];
        };
        let stats = self.stats(lang, navi).into_iter();
        let stats: Vec<String> = stats.map(|(label, value)| format!("{label} {value}")).collect();
        let (cost, capacity) = self.gauge(slot);
        let mut gauge = rows::heading(format!("{cost} / {capacity}"));
        gauge.chip.flagged = cost > capacity;
        let mut lines = vec![
            BuildLine {
                chip: ChipCell {
                    there: true,
                    icon: rows::emblem(self.model, navi).unwrap_or_default(),
                    name: navi_name(self.model, navi).into(),
                    ..Default::default()
                },
                note: stats.join("   ").into(),
                ..Default::default()
            },
            gauge,
        ];
        let programs = party.programs(slot, self.cart);
        if programs.is_empty() {
            lines.push(BuildLine {
                chip: named(t!(lang, "bn5ds-partycust-empty")),
                dim: true,
                ..Default::default()
            });
        }
        lines.extend(programs.iter().enumerate().map(|(i, program)| BuildLine {
            place: (i + 1).to_string().into(),
            chip: named(self.program_name(*program)),
            note: self.cost(*program).map(|c| c.to_string()).unwrap_or_default().into(),
            ..Default::default()
        }));
        lines
    }

    /// What each row of the editor's left list is.
    fn left(&self) -> Vec<Left> {
        let party = self.save.view_party();
        let mut out = vec![];
        for slot in 0..NUM_TEAM_SLOTS {
            out.push(Left::Member(slot));
            if party.navi(slot).is_some() {
                let programs = party.programs(slot, self.cart).into_iter().enumerate();
                out.extend(programs.map(|(at, program)| Left::Program { slot, at, program }));
                out.push(Left::End(slot));
            }
        }
        out
    }

    /// What a row dragged onto row `onto` of the left list would put on that
    /// row's navi, if it has room: the slot, the program, and the row under
    /// the slot's programs. The other slot's program goes over to it.
    fn taken(&self, from: Row, onto: usize, state: &State) -> Option<(usize, usize, usize)> {
        let left = self.left();
        let slot = left.get(onto).or(left.last())?.slot();
        let program = match from {
            Row::Right(at) => *state.offered.get(at)?,
            Row::Left(at) => match *left.get(at)? {
                Left::Program {
                    slot: from, program, ..
                } if from != slot => program,
                _ => return None,
            },
        };
        let end = left.iter().position(|row| matches!(row, Left::End(s) if *s == slot))?;
        let fits = self.save.view_party().can_add_party_program(slot, self.cart, program);
        fits.then_some((slot, program, end))
    }

    /// Who a slot can field: nobody, or a navi the file recruited that the
    /// other slot doesn't.
    fn members(&self, lang: &LanguageIdentifier, slot: usize) -> Choices {
        let party = self.save.view_party();
        let now = party.navi(slot);
        let held: Vec<usize> = (0..NUM_TEAM_SLOTS)
            .filter(|&other| other != slot)
            .filter_map(|other| party.navi(other))
            .collect();
        let free = party.choices().into_iter().filter(|navi| !held.contains(navi));
        let members: Vec<Option<usize>> = std::iter::once(None).chain(free.map(Some)).collect();
        let emblems = members.iter().map(|navi| rows::emblem(self.model, (*navi)?));
        Choices::new(members.iter().map(|&navi| {
            let name = match navi {
                Some(navi) => navi_name(self.model, navi),
                None => t!(lang, "bn5ds-team-none"),
            };
            (name, navi == now, edit(SetPartyNavi { slot, navi }))
        }))
        .pictured(emblems)
    }

    fn program_detail(&self, lang: &LanguageIdentifier, program: usize) -> Detail {
        let text = self.cart.party_program(program).and_then(|p| p.description());
        Detail {
            name: self.program_name(program),
            text: text.map(|d| rows::one_line(&d)).unwrap_or_default(),
            facts: vec![(
                t!(lang, "edit-cost"),
                self.cost(program).unwrap_or_default().to_string(),
            )],
            ..Default::default()
        }
    }

    fn member_detail(&self, lang: &LanguageIdentifier, slot: usize) -> Detail {
        let party = self.save.view_party();
        let mut detail = Detail {
            name: self.member(lang, slot),
            ..Default::default()
        };
        if let Some(navi) = party.navi(slot) {
            let (cost, capacity) = self.gauge(slot);
            detail.image = rows::emblem(self.model, navi).unwrap_or_default();
            detail.facts = self.stats(lang, navi);
            detail
                .facts
                .push((t!(lang, "edit-cost"), format!("{cost} / {capacity}")));
            // The gauge its programs fill, as the CUSTOM panel draws it.
            for program in party.programs(slot, self.cart) {
                let blocks = self.cost(program).unwrap_or_default() as usize;
                detail.gauge.extend(std::iter::repeat_n(self.color(program), blocks));
            }
            // (As the game's panel, it holds what can be carried; more is
            // the member's row's red.)
            detail.gauge.resize(capacity as usize, slint::Color::default());
        }
        detail
    }
}

impl GameUi for Party<'_> {
    fn key(&self) -> &'static str {
        env!("CARGO_PKG_NAME")
    }

    /// Those that games share, with the party where the patch cards would be.
    fn tabs(&self) -> Vec<Tab> {
        shared_tabs(self.model, true)
    }

    fn own(&self) -> Option<&dyn OwnTab> {
        Some(self)
    }

    fn own_lists(&self) -> Option<&dyn OwnLists> {
        Some(self)
    }

    /// Always MegaMan: what is said is who he is crossed with, and whose
    /// team he leads.
    fn identity(&self, lang: &LanguageIdentifier) -> Option<Identity> {
        let megaman = self.model.assets.navi(0).and_then(|n| n.name());
        let leader = self.cart.leader_name(self.save.team());
        Some(Identity {
            name: self.cart.cross_name(self.save.cross()).or(megaman).unwrap_or_default(),
            emblem: rows::emblem(self.model, 0).unwrap_or_default(),
            stats: leader
                .map(|name| (t!(lang, "bn5ds-leader"), name))
                .into_iter()
                .collect(),
        })
    }

    /// The crosses the file can bring: plain MegaMan, its team's BassCross,
    /// and SolCross. Named the way the cartridge names them.
    fn navis(&self) -> Option<Choices> {
        let now = self.save.cross();
        let crosses = [Cross::None, Cross::bass_for(self.save.team()), Cross::Sol];
        Some(Choices::new(crosses.into_iter().map(|cross| {
            let name = self.cart.cross_name(cross);
            let name = name.unwrap_or_else(|| format!("Cross #{}", cross.raw()));
            (name, same(cross, now), edit(SetCross(cross)))
        })))
    }

    fn files(&self, lang: &LanguageIdentifier) -> Option<Choices> {
        Some(Choices::new(self.save.slots().iter().map(|&slot| {
            let name = t!(lang, "save-file", num = slot as usize + 1);
            (name, slot == self.save.slot(), edit(PlayFile(slot)))
        })))
    }
}

impl OwnTab for Party<'_> {
    fn title(&self, lang: &LanguageIdentifier) -> String {
        t!(lang, "save-tab-party")
    }

    fn show(&self, lang: &LanguageIdentifier, data: &mut BuildData) {
        rows::lines(data, vec![], self.lines(lang, 0), self.lines(lang, 1));
    }

    fn text(&self, _lang: &LanguageIdentifier) -> String {
        let party = self.save.view_party();
        let lines = (0..NUM_TEAM_SLOTS).filter_map(|slot| {
            let navi = party.navi(slot)?;
            let programs = party.programs(slot, self.cart).into_iter();
            let programs: Vec<String> = programs.map(|p| self.program_name(p)).collect();
            Some(format!(
                "{}\t{}\t{}\t{}",
                navi_name(self.model, navi),
                self.save.navi_hp(navi),
                self.attack(navi),
                programs.join(", ")
            ))
        });
        lines.collect::<Vec<_>>().join("\n")
    }

    fn broken(&self) -> bool {
        !partycust_violations(self.save, self.cart).is_empty()
    }

    fn problems(&self, lang: &LanguageIdentifier) -> Vec<String> {
        let party = self.save.view_party();
        partycust_violations(self.save, self.cart)
            .into_iter()
            .map(|v| {
                let navi = party.navi(v.slot);
                let navi = navi.map_or_else(|| format!("#{}", v.slot + 1), |navi| navi_name(self.model, navi));
                let subject = format!("{navi}, {}", self.program_name(v.program));
                words::said(lang, &subject, reason(lang, self.cost(v.program), v.kind))
            })
            .collect()
    }
}

impl OwnLists for Party<'_> {
    fn drawn(&self) -> bool {
        true
    }

    fn sorts(&self, lang: &LanguageIdentifier) -> Vec<String> {
        vec![t!(lang, "folder-sort-id"), t!(lang, "folder-sort-name")]
    }

    fn lists(&self, lang: &LanguageIdentifier, sort: usize, search: &str, state: &mut State) -> Lists {
        let party = self.save.view_party();
        let chosen = state.slot.unwrap_or(0).min(NUM_TEAM_SLOTS - 1);
        let bad = partycust_violations(self.save, self.cart);
        let program_row = |program: usize| EditRow {
            swatch: self.color(program),
            name: self.program_name(program).into(),
            side: self.cost(program).unwrap_or_default().to_string().into(),
            ..Default::default()
        };
        let left = self.left().into_iter().map(|row| match row {
            Left::Member(slot) => {
                let navi = party.navi(slot);
                let (cost, capacity) = self.gauge(slot);
                EditRow {
                    title: true,
                    place: (slot + 1).to_string().into(),
                    icon: navi.and_then(|n| rows::emblem(self.model, n)).unwrap_or_default(),
                    name: self.member(lang, slot).into(),
                    side: navi.map(|_| format!("{cost} / {capacity}")).unwrap_or_default().into(),
                    bad: cost > capacity,
                    picked: navi.is_some() && chosen == slot,
                    ..Default::default()
                }
            }
            Left::Program { slot, at, program } => EditRow {
                bad: bad.iter().any(|v| v.slot == slot && v.at == at),
                ..program_row(program)
            },
            Left::End(_) => EditRow {
                name: format!("+ {}", t!(lang, "bn5ds-partycust-add")).into(),
                off: true,
                ..Default::default()
            },
        });

        // The programs the slot chosen can take.
        let search = search.to_lowercase();
        let mut programs: Vec<(usize, String)> = (0..NUM_PARTY_PROGRAMS)
            .filter(|&program| self.cart.party_program(program).is_some())
            .map(|program| (program, self.program_name(program)))
            .filter(|(_, name)| search.is_empty() || name.to_lowercase().contains(&search))
            .collect();
        if sort == 1 {
            programs.sort_by(|a, b| a.1.cmp(&b.1));
        }
        let right = programs.iter().map(|(program, _)| EditRow {
            off: !party.can_add_party_program(chosen, self.cart, *program),
            ..program_row(*program)
        });
        state.offered = programs.iter().map(|(program, _)| *program).collect();
        Lists {
            left: left.collect(),
            left_title: self.title(lang),
            right: right.collect(),
            right_title: t!(lang, "edit-programs"),
            ..Default::default()
        }
    }

    fn detail(&self, lang: &LanguageIdentifier, row: Row, state: &State) -> Detail {
        let left = match row {
            Row::Left(at) => self.left().get(at).copied(),
            Row::Right(at) => {
                let program = state.offered.get(at);
                return program.map(|p| self.program_detail(lang, *p)).unwrap_or_default();
            }
        };
        match left {
            Some(Left::Program { slot, at, program }) => {
                let mut detail = self.program_detail(lang, program);
                let bad = partycust_violations(self.save, self.cart).into_iter();
                let bad = bad.filter(|v| v.slot == slot && v.at == at);
                let cost = self.cost(program).unwrap_or_default();
                detail.wrong = bad.map(|v| reason(lang, Some(cost), v.kind)).collect();
                detail
            }
            Some(Left::Member(slot) | Left::End(slot)) => self.member_detail(lang, slot),
            None => Detail::default(),
        }
    }

    fn enter(&self, lang: &LanguageIdentifier, row: Row, state: &mut State) -> Then {
        match row {
            Row::Left(at) => match self.left().get(at) {
                Some(Left::Member(slot)) => Then::Pick(self.members(lang, *slot)),
                Some(left) => {
                    state.slot = Some(left.slot());
                    Then::Right(0)
                }
                None => Then::Nothing,
            },
            Row::Right(at) => match state.offered.get(at) {
                Some(&program) => {
                    let slot = state.slot.unwrap_or(0);
                    Then::Edit(vec![edit(AddPartyProgram { slot, program })], None)
                }
                None => Then::Nothing,
            },
        }
    }

    fn lands(&self, from: Row, onto: usize, state: &State) -> Option<usize> {
        self.taken(from, onto, state).map(|(_, _, end)| end)
    }

    fn dropped(&self, _lang: &LanguageIdentifier, from: Row, onto: usize, state: &mut State) -> Then {
        let Some((slot, program, end)) = self.taken(from, onto, state) else {
            return Then::Nothing;
        };
        state.slot = Some(slot);
        let mut edits = vec![];
        let mut row = end;
        if let Row::Left(at) = from {
            edits.extend(self.remove(at));
            // (What was under it is a row further up.)
            row -= (at < end) as usize;
        }
        edits.push(edit(AddPartyProgram { slot, program }));
        Then::Edit(edits, Some(row))
    }

    fn remove(&self, at: usize) -> Option<Edit> {
        match *self.left().get(at)? {
            Left::Program { slot, at, .. } => Some(edit(RemovePartyProgram { slot, at })),
            Left::Member(slot) => {
                self.save.view_party().navi(slot)?;
                Some(edit(ClearPartySlot(slot)))
            }
            Left::End(_) => None,
        }
    }

    fn clear(&self, state: &mut State) -> Edit {
        edit(ClearPartySlot(state.slot.unwrap_or(0)))
    }

    fn slot_at(&self, at: usize) -> Option<usize> {
        self.left().get(at).map(|left| left.slot())
    }

    fn enter_hint(&self, lang: &LanguageIdentifier, row: Row, _state: &State) -> String {
        match row {
            Row::Left(at) if matches!(self.left().get(at), Some(Left::Member(_))) => t!(lang, "hint-choose"),
            Row::Left(_) => t!(lang, "hint-add"),
            Row::Right(_) => t!(lang, "hint-put-in"),
        }
    }
}
