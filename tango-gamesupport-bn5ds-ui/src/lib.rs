//! BN5 DS's party: the two navis a file brings along, and the programs each
//! carries, edited on the party's page ([`party::Party`]). The cross the file
//! brings, and which of the cartridge's files is played, are picked where
//! other games pick their navi.

use tango_gamesupport_bn5ds_dataview::build::{partycust_violations, PartycustViolationKind};
use tango_gamesupport_bn5ds_dataview::edit::{PlayFile, SetCross, SetParty};
use tango_gamesupport_bn5ds_dataview::rom::{Assets, PartyProgramKind};
use tango_gamesupport_bn5ds_dataview::save::{Cross, Save, MAX_PARTY_PROGRAMS_EQUIPPED, NUM_TEAM_SLOTS};
use tango_gamesupport_bn5ds_dataview::NUM_PARTY_PROGRAMS;
use tango_gamesupport_common_dataview::model::edit::GameEdit;
use tango_gamesupport_common_dataview::model::{Edit, SaveModel};
use tango_gamesupport_common_ui::party::{self, Member, Navi, Program};
use tango_gamesupport_common_ui::rows::{self, navi_name};
use tango_gamesupport_common_ui::rules::Problem;
use tango_gamesupport_common_ui::{shared_tabs, words, Choices, GameUi, Identity, OwnTab, Tab};
use tango_gamesupport_common_ui::{BuildData, BuildLine, ChipCell, StatLine};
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
        gauge.chip.warned = cost > capacity;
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
        let wrong = partycust_violations(self.save, self.cart);
        let programs = party.programs(slot, self.cart);
        if programs.is_empty() {
            lines.push(BuildLine {
                chip: named(t!(lang, "bn5ds-partycust-empty")),
                dim: true,
                ..Default::default()
            });
        }
        lines.extend(programs.iter().enumerate().map(|(at, program)| BuildLine {
            chip: ChipCell {
                warned: wrong.iter().any(|v| v.slot == slot && v.at == at),
                ..named(self.program_name(*program))
            },
            place: self.cost(*program).map(|c| c.to_string()).unwrap_or_default().into(),
            ..Default::default()
        }));
        lines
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

    fn party(&self) -> Option<&dyn party::Party> {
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

    fn problems(&self, lang: &LanguageIdentifier) -> Vec<Problem> {
        let party = self.save.view_party();
        partycust_violations(self.save, self.cart)
            .into_iter()
            .map(|v| {
                let navi = party.navi(v.slot);
                let navi = navi.map_or_else(|| format!("#{}", v.slot + 1), |navi| navi_name(self.model, navi));
                let subject = format!("{navi}, {}", self.program_name(v.program));
                let line = words::said(lang, &subject, reason(lang, self.cost(v.program), v.kind));
                Problem::warning(Tab::Own, line)
            })
            .collect()
    }
}

impl party::Party for Party<'_> {
    fn room(&self) -> usize {
        NUM_TEAM_SLOTS
    }

    fn program_room(&self) -> usize {
        MAX_PARTY_PROGRAMS_EQUIPPED
    }

    fn members(&self) -> Vec<Member> {
        let party = self.save.view_party();
        let members = (0..NUM_TEAM_SLOTS).filter_map(|slot| {
            Some(Member {
                navi: party.navi(slot)?,
                programs: party.programs(slot, self.cart),
            })
        });
        members.collect()
    }

    /// (Those the file recruited.)
    fn navis(&self) -> Vec<usize> {
        self.save.view_party().choices()
    }

    fn programs(&self) -> Vec<usize> {
        let there = |program: &usize| self.cart.party_program(*program).is_some();
        (0..NUM_PARTY_PROGRAMS).filter(there).collect()
    }

    fn navi(&self, lang: &LanguageIdentifier, id: usize) -> Navi {
        let bonus = self.save.partycust_bonus(id);
        let bonuses = [bonus.max_hp, bonus.attack.into(), bonus.chip_attack];
        let stats = self.stats(lang, id).into_iter().zip(bonuses);
        Navi {
            name: navi_name(self.model, id),
            face: rows::emblem(self.model, id).unwrap_or_default(),
            stats: stats
                .map(|((label, value), bonus)| StatLine {
                    label: label.into(),
                    value: value.into(),
                    added: match bonus {
                        0 => Default::default(),
                        bonus => format!("+{bonus}").into(),
                    },
                })
                .collect(),
        }
    }

    fn program(&self, id: usize) -> Program {
        let text = self.cart.party_program(id).and_then(|p| p.description());
        Program {
            name: self.program_name(id),
            cost: self.cost(id).unwrap_or_default().into(),
            color: self.color(id),
            text: text.map(|d| rows::one_line(&d)).unwrap_or_default(),
        }
    }

    fn gauge(&self, id: usize) -> usize {
        self.cart.partycust_capacity(id).into()
    }

    fn wrong(&self, lang: &LanguageIdentifier, member: usize, at: Option<usize>) -> Vec<String> {
        // (The game packs its members into the first slots.)
        let bad = partycust_violations(self.save, self.cart).into_iter();
        let bad = bad.filter(|v| v.slot == member && at.is_none_or(|at| v.at == at));
        bad.map(|v| match at {
            Some(_) => reason(lang, self.cost(v.program), v.kind),
            None => {
                let program = self.program_name(v.program);
                words::said(lang, &program, reason(lang, self.cost(v.program), v.kind))
            }
        })
        .collect()
    }

    fn set(&self, members: Vec<Member>) -> Edit {
        edit(SetParty {
            members: members.into_iter().map(|m| (m.navi, m.programs)).collect(),
        })
    }
}
