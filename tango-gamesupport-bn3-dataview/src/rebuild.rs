//! What BN3 works out from MegaMan's style, NaviCust and EX Code: his
//! abilities, his bugs and his max HP. The game keeps these in the save and
//! reads them from there, and works them out again only when the NaviCust is
//! run, the style changes or an EX Code is entered. A save edited anywhere
//! else has to have them worked out for it.
//!
//! This follows the game's own routines, in their order (US Blue:
//! `0x0803B468`, `0x08047346`, `0x0803C73C`, `0x0803C370`, `0x0803CCE8`).

use crate::rom::ex_codes::{ex_code, ExCodeBug, ExCodeEffect};
use crate::rom::{style_type, StyleType};

/// A NaviCust has room for this many parts.
pub(crate) const SLOTS: usize = 25;
pub(crate) const NUM_ABILITIES: usize = 0x40;
pub(crate) const NUM_BUG_GROUPS: usize = 0x10;
const COLUMNS: usize = 5;
const COMMAND_LINE: usize = 2;

/// The abilities' places in the save's array, where they are used by name.
pub(crate) mod ability {
    pub const SUPER_ARMOR: usize = 0x01;
    pub const SHOES: usize = 0x02;
    pub const AIR_SHOES: usize = 0x03;
    pub const UNDER_SHIRT: usize = 0x04;
    pub const BREAK_BUSTER: usize = 0x06;
    pub const ATTACK: usize = 0x08;
    pub const SPEED: usize = 0x09;
    pub const CHARGE: usize = 0x0a;
    pub const BREAK_CHARGE: usize = 0x0e;
    pub const GUARD: usize = 0x0f;
    pub const REG_MEMORY: usize = 0x12;
    pub const CUSTOM: usize = 0x13;
    pub const MEGA: usize = 0x14;
    pub const GIGA: usize = 0x15;
    pub const FAST_GAUGE: usize = 0x18;
    pub const SNEAK_RUN: usize = 0x1a;
    pub const POISON_STEP: usize = 0x1f;
    pub const HUMOR: usize = 0x22;
    pub const BUG_STOP: usize = 0x23;
    pub const ATTACK_STEP: usize = 0x26;
    /// (Two bytes, in fives.)
    pub const MAX_HP: usize = 0x2c;
}

/// What the ROM says of a part, besides its name and its shapes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PartInfo {
    /// Programs of one kind get in each other's way. 0 is no kind.
    pub kind: u8,
    /// A plus part, which goes off the command line; or a solid one.
    pub plus: bool,
    pub color: u8,
    /// Which of the bugs it brings about.
    pub group: u8,
}

pub(crate) struct Inputs<'a> {
    pub style: u8,
    /// How many HP Memories have been used.
    pub hp_memories: u8,
    pub reg_memory: u8,
    pub ex_code: u8,
    /// Each slot's part, or 0.
    pub parts: [u8; SLOTS],
    /// Each cell's slot, from 1, or 0.
    pub grid: &'a [u8],
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Build {
    pub abilities: [u8; NUM_ABILITIES],
    pub bugs: [u8; NUM_BUG_GROUPS],
    pub bugged: bool,
    /// The max HP after the programs, after the bugs and after the EX Code:
    /// the game brings the current HP under each in turn.
    pub max_hps: [u16; 3],
}

impl Build {
    pub fn max_hp(&self) -> u16 {
        self.max_hps[2]
    }
}

struct Abilities([u8; NUM_ABILITIES]);

impl Abilities {
    fn set(&mut self, at: usize, to: u8) {
        self.0[at] = to;
    }

    fn add(&mut self, at: usize, by: u8, most: u8) {
        self.0[at] = self.0[at].wrapping_add(by).min(most);
    }

    /// (With no limit, here: the game holds it to 2 to 10 as it reads it.)
    fn custom(&mut self, by: i8) {
        self.0[ability::CUSTOM] = self.0[ability::CUSTOM].wrapping_add_signed(by);
    }

    fn hp(&self) -> u16 {
        u16::from_le_bytes([self.0[ability::MAX_HP], self.0[ability::MAX_HP + 1]])
    }

    fn set_hp(&mut self, to: u16) {
        self.0[ability::MAX_HP..][..2].copy_from_slice(&to.to_le_bytes());
    }

    fn max_hp(&self) -> u16 {
        (u32::from(self.hp()) * 5).min(9999) as u16
    }

    /// The most the buster's attack goes up to: Guts style's is higher.
    fn most_attack(&self) -> u8 {
        if self.0[ability::ATTACK_STEP] == 1 {
            4
        } else {
            9
        }
    }

    /// `0x08047346`
    fn of_style(style: u8, hp_memories: u8) -> Self {
        let style = style_type(style & 0x3f);
        let is = |other| u8::from(style == other);
        let mut a = Abilities([0; NUM_ABILITIES]);
        a.set(ability::MEGA, 5 + is(StyleType::Team));
        a.set(ability::GIGA, 1);
        a.set(ability::CUSTOM, 5 + is(StyleType::Custom));
        a.set(ability::ATTACK_STEP, 1 + is(StyleType::Guts));
        a.set(ability::ATTACK, is(StyleType::Guts));
        a.set(0x0d, 1 - is(StyleType::Shadow));
        a.set_hp(u16::from(hp_memories) * 4 + 20);
        a.set(0x1b, 0xff);
        a
    }

    /// The program's effect, where it has one (`0x0803C7E0`).
    fn program(&mut self, program: u8, reg_memory: u8) {
        match program {
            1 => self.set(ability::SUPER_ARMOR, 1),
            2 => self.set(ability::BREAK_BUSTER, 1),
            3 => self.set(ability::BREAK_CHARGE, 1),
            4 => self.set(0x17, 0x36),
            5 => self.set(0x17, 0x37),
            6 => self.set(0x17, 0x38),
            7 => self.set(0x17, 0x3a),
            8 => self.set(0x17, 0x35),
            9 => self.set(0x17, 0x19),
            10 => self.custom(1),
            11 => self.custom(2),
            12 => self.add(ability::MEGA, 1, 10),
            13 => self.add(ability::MEGA, 2, 10),
            14 => self.set(ability::GUARD, 2),
            15 => self.set(ability::GUARD, 4),
            16 => self.set(ability::GUARD, 6),
            17 => self.set(ability::SHOES, 1),
            18 => self.set(ability::SHOES, 2),
            19 => self.set(ability::GUARD, 8),
            20 => self.set(0x28, 1),
            21 => self.set(0x24, 1),
            22 => self.set(0x25, 1),
            23 => self.set(ability::SNEAK_RUN, 1),
            24 => self.set(0x1b, 2),
            25 => self.set(0x1b, 3),
            26 => self.set(0x1b, 1),
            27 => self.set(0x1b, 4),
            28 => self.set(0x1d, self.0[0x1d] | 2),
            29 => self.set(ability::AIR_SHOES, 1),
            30 => self.set(ability::UNDER_SHIRT, 1),
            31 => self.set(ability::FAST_GAUGE, 1),
            32 => self.set(0x1c, 1),
            33 => self.set(0x1c, 2),
            34 => self.set(0x1c, 3),
            35 => {
                self.set(0x0c, 0);
                self.add(0x0d, 1, 3);
            }
            36 => self.set_hp(self.hp() + 20),
            37 => self.set_hp(self.hp() + 40),
            38 => self.set_hp(self.hp() + 60),
            39 => self.set_hp(self.hp() + 100),
            // (Past 99 in all, the game takes the wrong thing from 99, and
            // ends with a lot. What it reads of it stops at 99.)
            40 => {
                let more = self.0[ability::REG_MEMORY].wrapping_add(5);
                let past = u16::from(reg_memory) + u16::from(more) > 99;
                self.set(ability::REG_MEMORY, if past { 99u8.wrapping_sub(more) } else { more });
            }
            41 => self.add(ability::ATTACK, self.0[ability::ATTACK_STEP], self.most_attack()),
            42 => self.add(ability::SPEED, 1, 4),
            43 => self.add(ability::CHARGE, 1, 4),
            44 => self.set(ability::BUG_STOP, 1),
            45 => self.set(ability::HUMOR, 1),
            46 => self.set(0x21, 1),
            47 => {
                self.set(ability::ATTACK, self.most_attack());
                self.set(ability::SPEED, 4);
                self.set(ability::CHARGE, 4);
            }
            48 => self.add(ability::GIGA, 1, 10),
            49 => {
                self.set(ability::BREAK_BUSTER, 1);
                self.set(ability::BREAK_CHARGE, 1);
                self.set(ability::SUPER_ARMOR, 1);
                self.set(ability::SHOES, 2);
                self.set(ability::AIR_SHOES, 1);
                self.set(ability::UNDER_SHIRT, 1);
                self.set(ability::GUARD, 4);
                self.custom(1);
                self.add(ability::MEGA, 1, 10);
            }
            50 => self.set(0x20, 1),
            _ => {}
        }
    }

    /// What `level` (1 to 3) of bug group `group` does (`0x0803C3C0`).
    /// Whether there is such a bug.
    fn bug(&mut self, group: usize, level: usize) -> bool {
        let at = level - 1;
        match group {
            1 => self.set(0x10, [4, 8, 12][at]),
            2 => self.set(0x11, [31, 15, 7][at]),
            3 => self.set(0x16, [31, 15, 7][at]),
            4 => self.set(0x17, [0x13, 0x14, 0x14][at]),
            5 => self.set(ability::FAST_GAUGE, 2),
            6 => self.set(0x19, 1),
            7 => {
                self.set(0x07, [2, 4, 0][at]);
                if level == 3 {
                    self.set(0x0b, 15);
                }
            }
            8 => self.set(0x1c, 0),
            9 => self.set(0x0c, level as u8),
            10 => self.set(0x1d, 1),
            11 => self.set(0x1e, 1),
            12 => self.set(ability::POISON_STEP, 1),
            13 => {
                self.set(0x2b, 1);
                self.set_hp(self.hp() / 2);
            }
            14 => self.custom(-1),
            _ => return false,
        }
        true
    }

    /// `0x0803CD20`
    fn ex_code(&mut self, effect: ExCodeEffect) {
        match effect {
            ExCodeEffect::MaxHp(hp) => self.set_hp(self.hp() + hp / 5),
            ExCodeEffect::SuperArmor => self.set(ability::SUPER_ARMOR, 1),
            ExCodeEffect::BreakBuster => self.set(ability::BREAK_BUSTER, 1),
            ExCodeEffect::BreakCharge => self.set(ability::BREAK_CHARGE, 1),
            ExCodeEffect::ShadowShoes => self.set(ability::SHOES, 1),
            ExCodeEffect::FloatShoes => self.set(ability::SHOES, 2),
            ExCodeEffect::AirShoes => self.set(ability::AIR_SHOES, 1),
            ExCodeEffect::UnderShirt => self.set(ability::UNDER_SHIRT, 1),
            ExCodeEffect::Block => self.set(ability::GUARD, 2),
            ExCodeEffect::Shield => self.set(ability::GUARD, 4),
            ExCodeEffect::Reflect => self.set(ability::GUARD, 6),
            ExCodeEffect::AntiDamage => self.set(ability::GUARD, 8),
            ExCodeEffect::MegaFolder(by) => self.add(ability::MEGA, by, 10),
            ExCodeEffect::GigaFolder(by) => self.add(ability::GIGA, by, 10),
            ExCodeEffect::FastGauge => self.set(ability::FAST_GAUGE, 1),
            ExCodeEffect::SneakRun => self.set(ability::SNEAK_RUN, 1),
            ExCodeEffect::Humor => self.set(ability::HUMOR, 1),
        }
    }
}

/// How far each group of bugs has gone, and the slots whose programs work, in
/// the order they do: the solid ones on the command line, the plus parts off
/// it, then the plus parts on it (`0x0803B468`).
fn sort_parts(inputs: &Inputs, info: &dyn Fn(u8) -> PartInfo) -> ([u8; NUM_BUG_GROUPS], Vec<usize>) {
    let part = |slot: usize| match inputs.parts.get(slot) {
        None | Some(0) => None,
        Some(&id) => Some((id, info(id))),
    };
    let cell = |x: usize, y: usize| usize::from(inputs.grid[y * COLUMNS + x]).checked_sub(1);
    let mut bugs = [0u8; NUM_BUG_GROUPS];
    let mut bug = |group: u8| {
        if let Some(level) = bugs.get_mut(usize::from(group)) {
            *level += 1;
        }
    };

    // Two of a kind.
    for a in 0..SLOTS {
        for b in (0..SLOTS).filter(|&b| b != a) {
            if let (Some((_, a)), Some((_, b))) = (part(a), part(b)) {
                if a.kind != 0 && a.kind == b.kind {
                    bug(b.group);
                }
            }
        }
    }

    // On the wrong side of the command line.
    let mut line: Vec<usize> = vec![];
    for slot in (0..COLUMNS).filter_map(|x| cell(x, COMMAND_LINE)) {
        if !line.contains(&slot) {
            line.push(slot);
        }
    }
    let (mut on, mut plus_off, mut plus_on) = (vec![], vec![], vec![]);
    for &slot in &line {
        match part(slot) {
            Some((_, info)) if info.plus => {
                bug(info.group);
                plus_on.push(slot);
            }
            Some(_) => on.push(slot),
            None => {}
        }
    }
    for slot in (0..SLOTS).filter(|slot| !line.contains(slot)) {
        match part(slot) {
            Some((_, info)) if info.plus => plus_off.push(slot),
            Some((_, info)) => bug(info.group),
            None => {}
        }
    }

    // Beside one of its own color.
    for slot in 0..SLOTS {
        let Some((_, own)) = part(slot) else { continue };
        let mut beside: Vec<usize> = vec![];
        for (x, y) in (0..COLUMNS).flat_map(|y| (0..COLUMNS).map(move |x| (x, y))) {
            if cell(x, y) != Some(slot) {
                continue;
            }
            let around = [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)];
            for (x, y) in around.into_iter().filter(|&(x, y)| x < COLUMNS && y < COLUMNS) {
                if let Some(other) = cell(x, y).filter(|&other| other != slot && !beside.contains(&other)) {
                    beside.push(other);
                }
            }
        }
        for (_, other) in beside.into_iter().filter_map(part) {
            if other.color == own.color {
                bug(other.group);
            }
        }
    }

    // The programs that are never without theirs.
    for (id, info) in (0..SLOTS).filter_map(part) {
        if (47..=50).contains(&(id / 4)) {
            bug(info.group);
        }
    }

    (bugs, [on, plus_off, plus_on].concat())
}

pub(crate) fn build(inputs: &Inputs, info: &dyn Fn(u8) -> PartInfo) -> Build {
    let (mut bugs, working) = sort_parts(inputs, info);

    let mut a = Abilities::of_style(inputs.style, inputs.hp_memories);
    for slot in working {
        a.program(inputs.parts[slot] / 4, inputs.reg_memory);
    }
    let after_programs = a.max_hp();

    let mut bugged = false;
    if a.0[ability::BUG_STOP] != 1 {
        for (group, &level) in bugs.iter().enumerate().skip(1) {
            if level > 0 {
                bugged |= a.bug(group, usize::from(level.min(3)));
            }
        }
    }
    let after_bugs = a.max_hp();

    if let Some(code) = ex_code(inputs.ex_code) {
        a.ex_code(code.effect);
        if let Some(bug) = code.bug {
            match bug {
                ExCodeBug::Custom(by) => a.custom(-(by as i8)),
                ExCodeBug::PoisonPanelStep => a.set(ability::POISON_STEP, 1),
            }
            bugged = true;
            bugs[NUM_BUG_GROUPS - 1] += 1;
        }
    }

    Build {
        max_hps: [after_programs, after_bugs, a.max_hp()],
        abilities: a.0,
        bugs,
        bugged,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> impl Iterator<Item = &str> {
        text.lines().filter(|line| !line.starts_with('#'))
    }

    fn hex(text: &str) -> Vec<u8> {
        let byte = |at: usize| u8::from_str_radix(&text[at..at + 2], 16).unwrap();
        (0..text.len()).step_by(2).map(byte).collect()
    }

    fn parts() -> Vec<PartInfo> {
        let part = |line: &str| {
            let of: Vec<u8> = line.split(' ').map(|n| n.parse().unwrap()).collect();
            PartInfo {
                kind: of[0],
                plus: of[1] == 1,
                color: of[2],
                group: of[3],
            }
        };
        lines(include_str!("testdata/parts.txt")).map(part).collect()
    }

    /// Builds with every sort of bug, and what the game's own code made of
    /// each when it was run on them.
    #[test]
    fn a_build_is_what_the_game_makes_of_it() {
        let parts = parts();
        let mut seen = 0;
        for line in lines(include_str!("testdata/builds.txt")) {
            let of: Vec<&str> = line.split([' ', '|']).filter(|field| !field.is_empty()).collect();
            let byte = |at: usize| hex(of[at])[0];
            let grid = hex(of[5]);
            let inputs = Inputs {
                style: byte(0),
                hp_memories: byte(1),
                reg_memory: byte(2),
                ex_code: byte(3),
                parts: hex(of[4]).try_into().unwrap(),
                grid: &grid,
            };
            let build = build(&inputs, &|id| parts[usize::from(id)]);
            assert_eq!(build.abilities[..], hex(of[6]), "{line}");
            assert_eq!(build.bugs[..], hex(of[7]), "{line}");
            assert_eq!(build.bugged, of[8] == "1", "{line}");
            assert_eq!(build.max_hp().to_string(), of[9], "{line}");
            seen += 1;
        }
        assert_eq!(seen, 24);
    }
}
