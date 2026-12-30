use bitvec::view::BitView;

use crate::rebuild;
use crate::rom::ex_codes::ExCodeBug;
use crate::rom::extra_ncp_color;
use crate::rom::navicust::NavicustBug;
use tango_gamesupport_common_dataview::save::{
    ChipsView as _, NavicustRefusal, NavicustView as _, NavicustViewMut as _,
};

pub const SAVE_SIZE: usize = 0x57b0;
pub const GAME_NAME_OFFSET: usize = 0x1e00;
pub const CHECKSUM_OFFSET: usize = 0x1dd8;

/// The error codes entered, each at its own place.
const ERROR_CODES_OFFSET: usize = 0x0440;
const EX_CODE_OFFSET: usize = 0x1270;
const NAVICUST_PARTS_OFFSET: usize = 0x1300;
const FOLDERS_OFFSET: usize = 0x1410;
/// The style in use. (Only its low six bits are the style.)
const STYLE_OFFSET: usize = 0x1881;
/// MegaMan is in the Net from this area on, where his HP doesn't come back.
const AREA_OFFSET: usize = 0x1884;
const FIRST_NET_AREA: u8 = 0x80;
/// The style he has, in use or not, and how far it has come.
const OWN_STYLE_OFFSET: usize = 0x1894;
const OWN_STYLE_PROGRESS_OFFSET: usize = 0x1895;
const REG_MEMORY_OFFSET: usize = 0x1897;
const HP_OFFSET: usize = 0x18a0;
const MAX_HP_OFFSET: usize = 0x18a2;
const HP_MEMORIES_OFFSET: usize = 0x1a20;
const BUGS_OFFSET: usize = 0x1b60;
const NAVICUST_GRID_OFFSET: usize = 0x1d90;
/// The current HP again.
const HP_COPY_OFFSET: usize = 0x1dc4;
const ABILITIES_OFFSET: usize = 0x5770;
/// The game flag that is set while the NaviCust has a bug.
const BUGGED_FLAG: usize = 0x58;

#[derive(PartialEq, Debug, Copy, Clone)]
pub enum Variant {
    White,
    Blue,
}

const fn checksum_start_for_variant(variant: Variant) -> u32 {
    match variant {
        Variant::White => 0x16,
        Variant::Blue => 0x22,
    }
}

#[derive(PartialEq, Debug, Clone)]
pub struct GameInfo {
    pub variant: Variant,
}

#[derive(Clone)]
pub struct Save {
    buf: [u8; SAVE_SIZE],
    game_info: GameInfo,
}

fn compute_raw_checksum(buf: &[u8]) -> u32 {
    tango_gamesupport_common_dataview::save::compute_raw_checksum(buf, CHECKSUM_OFFSET)
}

impl Save {
    pub fn new(buf: &[u8]) -> Result<Self, tango_gamesupport_common_dataview::save::Error> {
        let buf: [u8; SAVE_SIZE] = tango_gamesupport_common_dataview::save::read_image(buf, 0)?;

        let n = &buf[GAME_NAME_OFFSET..][..20];
        if n != b"ROCKMANEXE3 20021002" && n != b"BBN3 v0.5.0 20021002" {
            return Err(tango_gamesupport_common_dataview::save::Error::InvalidGameName(
                n.to_vec(),
            ));
        }

        let save_checksum = tango_gamesupport_common_dataview::save::read_checksum_u32(&buf, CHECKSUM_OFFSET);
        let raw_checksum = compute_raw_checksum(&buf);
        let game_info = {
            const WHITE: u32 = checksum_start_for_variant(Variant::White);
            const BLUE: u32 = checksum_start_for_variant(Variant::Blue);
            GameInfo {
                variant: match save_checksum.checked_sub(raw_checksum) {
                    Some(WHITE) => Variant::White,
                    Some(BLUE) => Variant::Blue,
                    _ => {
                        return Err(tango_gamesupport_common_dataview::save::Error::ChecksumMismatch {
                            actual: save_checksum,
                            expected: vec![raw_checksum + WHITE, raw_checksum + BLUE],
                            shift: 0,
                        });
                    }
                },
            }
        };

        let save = Self { buf, game_info };

        Ok(save)
    }

    pub fn from_wram(buf: &[u8], game_info: GameInfo) -> Result<Self, tango_gamesupport_common_dataview::save::Error> {
        Ok(Self {
            buf: tango_gamesupport_common_dataview::save::read_image(buf, 0)?,
            game_info,
        })
    }

    #[allow(dead_code)]
    pub fn checksum(&self) -> u32 {
        tango_gamesupport_common_dataview::save::read_checksum_u32(&self.buf, CHECKSUM_OFFSET)
    }

    #[allow(dead_code)]
    pub fn compute_checksum(&self) -> u32 {
        compute_raw_checksum(&self.buf) + checksum_start_for_variant(self.game_info.variant)
    }

    pub fn game_info(&self) -> &GameInfo {
        &self.game_info
    }

    fn flag(&self, i: usize) -> bool {
        self.buf[0x0030 + i / 8].view_bits::<bitvec::order::Msb0>()[i % 8]
    }

    fn set_flag(&mut self, i: usize, v: bool) {
        self.buf[0x0030 + i / 8]
            .view_bits_mut::<bitvec::order::Msb0>()
            .set(i % 8, v)
    }

    fn u16(&self, at: usize) -> u16 {
        u16::from_le_bytes([self.buf[at], self.buf[at + 1]])
    }

    fn set_u16(&mut self, at: usize, to: u16) {
        self.buf[at..][..2].copy_from_slice(&to.to_le_bytes());
    }

    /// The part in each slot, or 0.
    fn parts(&self) -> [u8; rebuild::SLOTS] {
        std::array::from_fn(|slot| self.buf[NAVICUST_PARTS_OFFSET + slot * std::mem::size_of::<RawNavicustPart>()])
    }

    fn build(&self, assets: &super::rom::Assets) -> rebuild::Build {
        self.build_with(&|id| assets.part_info(id))
    }

    fn build_with(&self, info: &dyn Fn(u8) -> rebuild::PartInfo) -> rebuild::Build {
        rebuild::build(
            &rebuild::Inputs {
                style: self.buf[STYLE_OFFSET],
                hp_memories: self.buf[HP_MEMORIES_OFFSET],
                reg_memory: self.buf[REG_MEMORY_OFFSET],
                ex_code: self.buf[EX_CODE_OFFSET],
                parts: self.parts(),
                grid: &self.buf[NAVICUST_GRID_OFFSET..][..rebuild::SLOTS],
            },
            info,
        )
    }

    /// Work out again all that the game does from the style, the NaviCust and
    /// the EX Code: it reads what the save has of it, and wouldn't otherwise
    /// see that they changed.
    pub fn rebuild(&mut self, assets: &super::rom::Assets) {
        let build = self.build(assets);
        self.write_build(&build);
        self.drop_heavy_regular_chips(&build, assets);

        // The one part off color has its error code entered, as it must have
        // been for the game to run it.
        let style = self.buf[STYLE_OFFSET];
        if let [id] = self.off_color_parts(style, assets)[..] {
            let (at, value) = assets.error_code(id, style);
            self.buf[ERROR_CODES_OFFSET + at] = value;
        }
    }

    fn write_build(&mut self, build: &rebuild::Build) {
        self.buf[ABILITIES_OFFSET..][..rebuild::NUM_ABILITIES].copy_from_slice(&build.abilities);
        self.buf[BUGS_OFFSET..][..rebuild::NUM_BUG_GROUPS].copy_from_slice(&build.bugs);
        self.set_flag(BUGGED_FLAG, build.bugged);
        self.set_u16(MAX_HP_OFFSET, build.max_hp());

        if self.buf[AREA_OFFSET] < FIRST_NET_AREA {
            self.set_u16(HP_OFFSET, build.max_hp());
            self.set_u16(HP_COPY_OFFSET, build.max_hp());
            return;
        }
        for max in build.max_hps {
            let hp = if self.u16(HP_OFFSET) > max {
                max
            } else {
                self.u16(HP_COPY_OFFSET).min(max)
            };
            self.set_u16(HP_OFFSET, hp);
        }
    }

    /// A Regular chip the memory no longer has room for is one no more. (The
    /// game looks at the first and the third folder. The Japanese versions
    /// mean to, but take the second's for the third's.)
    fn drop_heavy_regular_chips(&mut self, build: &rebuild::Build, assets: &super::rom::Assets) {
        use tango_gamesupport_common_dataview::rom::Assets as _;

        let memory = self.buf[REG_MEMORY_OFFSET].saturating_add(build.abilities[rebuild::ability::REG_MEMORY]);
        for folder in [0, 2] {
            let regular = self.buf[REGULAR_CHIP_INDEXES_OFFSET + folder];
            if regular >= 30 {
                continue;
            }
            let at = FOLDERS_OFFSET + (folder * 30 + usize::from(regular)) * std::mem::size_of::<RawChip>();
            let chip = assets.chip(usize::from(self.u16(at)));
            if chip.is_some_and(|chip| chip.mb() > memory) {
                self.buf[REGULAR_CHIP_INDEXES_OFFSET + folder] = 0xff;
            }
        }
        let equipped = usize::from(self.buf[EQUIPPED_FOLDER_OFFSET]);
        if equipped < 3 {
            self.buf[ACTIVE_REGULAR_CHIP_OFFSET] = self.buf[REGULAR_CHIP_INDEXES_OFFSET + equipped];
        }
    }

    /// The parts installed that style `style` has no color for.
    fn off_color_parts(&self, style: u8, assets: &super::rom::Assets) -> Vec<u8> {
        let parts = self.parts().into_iter().filter(|&id| id != 0);
        parts.filter(|&id| assets.is_off_color(id, style)).collect()
    }

    /// Whether the NaviCust as it is would run with style `style`: no more
    /// than one of its parts is off color.
    pub fn style_takes_parts(&self, style: u8, assets: &super::rom::Assets) -> bool {
        self.off_color_parts(style, assets).len() <= 1
    }

    /// Put MegaMan in style `style`, or in none (0), which leaves him the one
    /// he has. Returns `false` if there is no such style. What comes of it is
    /// for [`Save::rebuild`].
    pub fn set_style(&mut self, style: u8) -> bool {
        if !super::rom::is_style(style) {
            return false;
        }
        if style != 0 && self.buf[OWN_STYLE_OFFSET] & 0x3f != style {
            self.buf[OWN_STYLE_OFFSET] = style;
            self.buf[OWN_STYLE_PROGRESS_OFFSET] = 0;
        }
        self.buf[STYLE_OFFSET] = if style == 0 { 0 } else { self.buf[OWN_STYLE_OFFSET] };
        true
    }

    /// The style MegaMan is in, as [`super::rom::is_style`] has them.
    pub fn style(&self) -> u8 {
        self.buf[STYLE_OFFSET] & 0x3f
    }

    /// The bugs MegaMan has, each with how far it has gone (1 to 3): those
    /// his NaviCust brings, unless BugStop stops them, and the EX Code's.
    pub fn bugs(&self) -> Vec<(NavicustBug, u8)> {
        let stopped = self.buf[ABILITIES_OFFSET + rebuild::ability::BUG_STOP] != 0;
        let levels = self.buf[BUGS_OFFSET..][..rebuild::NUM_BUG_GROUPS].iter().enumerate();
        let mut bugs: Vec<(NavicustBug, u8)> = levels
            .filter(|(_, &level)| level != 0 && !stopped)
            .filter_map(|(group, &level)| Some((NavicustBug::of_group(group)?, level.min(3))))
            .collect();
        let (bug, level) = match self.ex_code().and_then(|code| code.bug) {
            Some(ExCodeBug::Custom(by)) => (NavicustBug::LoseCustomSlot, by),
            Some(ExCodeBug::PoisonPanelStep) => (NavicustBug::SwampPanel, 1),
            None => return bugs,
        };
        match bugs.iter_mut().find(|(other, _)| *other == bug) {
            Some((NavicustBug::LoseCustomSlot, slots)) => *slots += level,
            Some(_) => {}
            None => bugs.push((bug, level)),
        }
        bugs
    }

    /// The EX Code in effect.
    pub fn ex_code(&self) -> Option<super::rom::ex_codes::ExCode> {
        super::rom::ex_codes::ex_code(self.buf[EX_CODE_OFFSET])
    }

    /// Enter an EX Code, or take it back. Returns `false` if there is no such
    /// code. What comes of it is for [`Save::rebuild`].
    pub fn set_ex_code(&mut self, code: Option<u8>) -> bool {
        if code.is_some_and(|code| super::rom::ex_codes::ex_code(code).is_none()) {
            return false;
        }
        self.buf[EX_CODE_OFFSET] = code.unwrap_or(0);
        true
    }
}

/// BN3's own assets, under whatever a patch has put over them.
fn own_assets(assets: &dyn tango_gamesupport_common_dataview::rom::Assets) -> Option<&super::rom::Assets> {
    assets.underlying_any().downcast_ref()
}

impl tango_gamesupport_common_dataview::save::Save for Save {
    fn view_navi(&self) -> Option<Box<dyn tango_gamesupport_common_dataview::save::NaviView + '_>> {
        Some(Box::new(NaviView { save: self }))
    }

    fn as_raw_wram(&self) -> std::borrow::Cow<'_, [u8]> {
        std::borrow::Cow::Borrowed(&self.buf)
    }

    fn view_chips(&self) -> Option<Box<dyn tango_gamesupport_common_dataview::save::ChipsView + '_>> {
        Some(Box::new(ChipsView { save: self }))
    }

    fn view_chips_mut(&mut self) -> Option<Box<dyn tango_gamesupport_common_dataview::save::ChipsViewMut + '_>> {
        Some(Box::new(ChipsView { save: self }))
    }

    fn view_navicust(&self) -> Option<Box<dyn tango_gamesupport_common_dataview::save::NavicustView + '_>> {
        Some(Box::new(NavicustView { save: self }))
    }

    fn view_navicust_mut(&mut self) -> Option<Box<dyn tango_gamesupport_common_dataview::save::NavicustViewMut + '_>> {
        Some(Box::new(NavicustView { save: self }))
    }

    fn to_sram_dump(&self) -> Vec<u8> {
        tango_gamesupport_common_dataview::save::sram_dump(&self.buf, 0, None)
    }

    fn rebuild_checksum(&mut self) {
        let checksum = self.compute_checksum();
        tango_gamesupport_common_dataview::save::write_checksum_u32(&mut self.buf, CHECKSUM_OFFSET, checksum);
    }
}

pub struct ChipsView<S> {
    save: S,
}

const EQUIPPED_FOLDER_OFFSET: usize = 0x1882;
/// The Regular-chip slot the game uses for the equipped folder in battle.
/// The three persistent per-folder selections immediately follow it.
const ACTIVE_REGULAR_CHIP_OFFSET: usize = 0x189c;
const REGULAR_CHIP_INDEXES_OFFSET: usize = ACTIVE_REGULAR_CHIP_OFFSET + 1;

#[repr(packed, C)]
#[derive(bytemuck::AnyBitPattern, bytemuck::NoUninit, Clone, Copy, Default)]
struct RawChip {
    id: u16,
    code: u16,
}
const _: () = assert!(std::mem::size_of::<RawChip>() == 0x4);

impl<S: std::ops::Deref<Target = Save>> tango_gamesupport_common_dataview::save::ChipsView for ChipsView<S> {
    fn num_folders(&self) -> usize {
        3 // TODO
    }

    fn equipped_folder_index(&self) -> usize {
        self.save.buf[EQUIPPED_FOLDER_OFFSET] as usize
    }

    fn regular_chip_index(&self, folder_index: usize) -> Option<Option<usize>> {
        if folder_index >= self.num_folders() {
            return None;
        }
        let idx = self.save.buf[REGULAR_CHIP_INDEXES_OFFSET + folder_index];
        Some(if idx >= 30 { None } else { Some(idx as usize) })
    }

    fn chip(&self, folder_index: usize, chip_index: usize) -> Option<tango_gamesupport_common_dataview::save::Chip> {
        if folder_index >= self.num_folders() || chip_index >= 30 {
            return None;
        }

        let raw = bytemuck::pod_read_unaligned::<RawChip>(
            &self.save.buf[0x1410
                + folder_index * (30 * std::mem::size_of::<RawChip>())
                + chip_index * std::mem::size_of::<RawChip>()..][..std::mem::size_of::<RawChip>()],
        );

        Some(tango_gamesupport_common_dataview::save::Chip {
            id: raw.id as usize,
            code: num_traits::FromPrimitive::from_u16(raw.code)?,
        })
    }

    fn pack_count(&self, id: usize, variant: usize) -> Option<usize> {
        if id >= super::NUM_PACK_CHIPS || variant >= 6 {
            return None;
        }
        // counts-first record: buf[base + id*0x12 + variant], variant = code position.
        // Unused code slots hold 0xff padding; a real count never exceeds 99, so
        // treat anything larger as "not owned".
        self.save
            .buf
            .get(0x1f60 + id * 0x12 + variant)
            .map(|&b| if b <= 99 { b as usize } else { 0 })
    }
}

impl<S: std::ops::DerefMut<Target = Save>> tango_gamesupport_common_dataview::save::ChipsViewMut for ChipsView<S> {
    fn set_chip(
        &mut self,
        folder_index: usize,
        chip_index: usize,
        chip: tango_gamesupport_common_dataview::save::Chip,
    ) -> bool {
        if folder_index >= self.num_folders() || chip_index >= 30 {
            return false;
        }

        self.save.buf[0x1410
            + folder_index * (30 * std::mem::size_of::<RawChip>())
            + chip_index * std::mem::size_of::<RawChip>()..][..std::mem::size_of::<RawChip>()]
            .copy_from_slice(bytemuck::bytes_of(&RawChip {
                id: chip.id as u16,
                code: chip.code as u16,
            }));

        true
    }

    fn clear_chip(&mut self, folder_index: usize, chip_index: usize) -> bool {
        if folder_index >= self.num_folders() || chip_index >= 30 {
            return false;
        }

        // 0xffff code reads back as an invalid ChipCode, so `chip()` returns None.
        self.save.buf[0x1410
            + folder_index * (30 * std::mem::size_of::<RawChip>())
            + chip_index * std::mem::size_of::<RawChip>()..][..std::mem::size_of::<RawChip>()]
            .fill(0xff);

        true
    }

    fn set_regular_chip_index(&mut self, folder_index: usize, chip_index: Option<usize>) -> bool {
        if folder_index >= self.num_folders() {
            return false;
        }

        // 0xff (out of the 0..30 range) reads back as "no regular".
        let raw = match chip_index {
            Some(i) if i < 30 => i as u8,
            None => 0xff,
            Some(_) => return false,
        };
        self.save.buf[REGULAR_CHIP_INDEXES_OFFSET + folder_index] = raw;
        if self.equipped_folder_index() == folder_index {
            self.save.buf[ACTIVE_REGULAR_CHIP_OFFSET] = raw;
        }
        true
    }

    fn set_pack_count(&mut self, id: usize, variant: usize, count: usize) -> bool {
        if id >= super::NUM_PACK_CHIPS || variant >= 6 {
            return false;
        }
        if let Some(b) = self.save.buf.get_mut(0x1f60 + id * 0x12 + variant) {
            *b = count as u8;
            true
        } else {
            false
        }
    }

    fn rebuild_anticheat(&mut self) {
        // BN3 has no anti-cheat shadow copy (introduced in BN4).
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tango_gamesupport_common_dataview::save::Save as _;

    fn blank_save(equipped_folder_index: usize) -> Save {
        let mut buf = [0; SAVE_SIZE];
        buf[EQUIPPED_FOLDER_OFFSET] = equipped_folder_index as u8;
        buf[ACTIVE_REGULAR_CHIP_OFFSET] = 0xff;
        buf[REGULAR_CHIP_INDEXES_OFFSET..][..3].fill(0xff);
        Save::from_wram(
            &buf,
            GameInfo {
                variant: Variant::White,
            },
        )
        .unwrap()
    }

    #[test]
    fn regular_chip_keeps_the_equipped_folder_cache_in_sync() {
        let mut save = blank_save(1);

        {
            let mut chips = save.view_chips_mut().unwrap();

            // Editing an unequipped folder must not change the cache used by
            // the currently equipped folder.
            assert!(chips.set_regular_chip_index(0, Some(9)));
            assert_eq!(chips.regular_chip_index(0), Some(Some(9)));
        }
        assert_eq!(save.buf[ACTIVE_REGULAR_CHIP_OFFSET], 0xff);

        {
            let mut chips = save.view_chips_mut().unwrap();
            assert!(chips.set_regular_chip_index(1, Some(4)));
        }
        assert_eq!(save.buf[ACTIVE_REGULAR_CHIP_OFFSET], 4);
        assert_eq!(save.buf[REGULAR_CHIP_INDEXES_OFFSET + 1], 4);

        {
            let mut chips = save.view_chips_mut().unwrap();
            assert!(chips.set_regular_chip_index(1, None));
        }
        assert_eq!(save.buf[ACTIVE_REGULAR_CHIP_OFFSET], 0xff);
        assert_eq!(save.buf[REGULAR_CHIP_INDEXES_OFFSET + 1], 0xff);
    }

    use tango_gamesupport_common_dataview::rom;

    const PART: usize = 132;

    fn bitmap(rows: [&str; 5]) -> rom::NavicustBitmap {
        ndarray::Array2::from_shape_fn((5, 5), |(y, x)| rows[y].as_bytes()[x] == b'#')
    }

    /// A part that loses one square when compressed.
    struct Part;
    impl rom::NavicustPart for Part {
        fn name(&self) -> Option<String> {
            None
        }
        fn description(&self) -> Option<String> {
            None
        }
        fn color(&self) -> Option<rom::NavicustPartColor> {
            Some(rom::NavicustPartColor::White)
        }
        fn is_solid(&self) -> bool {
            true
        }
        fn compressed_bitmap(&self) -> Option<rom::NavicustBitmap> {
            Some(bitmap([".....", ".##..", ".##..", ".....", "....."]))
        }
        fn uncompressed_bitmap(&self) -> rom::NavicustBitmap {
            bitmap([".....", ".##..", ".###.", ".....", "....."])
        }
    }

    struct Assets;
    impl rom::Assets for Assets {
        fn navicust_part(&self, id: usize) -> Option<Box<dyn rom::NavicustPart + '_>> {
            (id == PART).then(|| Box::new(Part) as Box<dyn rom::NavicustPart>)
        }
    }

    /// A save with `PART` installed in the middle of the grid and the
    /// grid drawn as the game drew it: compressed or not.
    fn save_with_part(drawn_compressed: bool) -> Save {
        let mut save = blank_save(0);
        save.buf[0x1300..][..std::mem::size_of::<RawNavicustPart>()].copy_from_slice(bytemuck::bytes_of(
            &RawNavicustPart {
                id: PART as u8,
                col: 2,
                row: 2,
                ..Default::default()
            },
        ));
        let mut cells = vec![(1, 1), (1, 2), (2, 1), (2, 2)];
        if !drawn_compressed {
            cells.push((2, 3));
        }
        for (row, col) in cells {
            save.buf[0x1d90 + row * 5 + col] = 1;
        }
        save
    }

    fn legal(save: &Save) -> bool {
        tango_gamesupport_common_dataview::build::navicust_violations(save, &Assets).is_empty()
    }

    #[test]
    fn a_program_is_compressed_in_all_its_colors() {
        let mut save = blank_save(0);
        let part = tango_gamesupport_common_dataview::save::NavicustPart {
            id: PART + 1,
            col: 2,
            row: 2,
            rot: 0,
            compressed: true,
        };
        assert!(save
            .view_navicust_mut()
            .unwrap()
            .set_navicust_part(0, Some(part.clone())));
        let flags = |save: &Save| {
            [PART - 1, PART, PART + 1, PART + 2, PART + 3, PART + 4].map(|id| save.flag(NAVICUST_COMPRESSED_FLAGS + id))
        };
        assert_eq!(flags(&save), [false, true, true, true, true, false]);
        assert_eq!(save.view_navicust().unwrap().navicust_part(0), Some(part));

        // Taking it out leaves the program compressed.
        assert!(save.view_navicust_mut().unwrap().set_navicust_part(0, None));
        assert_eq!(flags(&save), [false, true, true, true, true, false]);
    }

    #[test]
    fn a_copy_isnt_uncompressed_into_another_part() {
        let mut save = save_with_part(true);
        save.set_flag(NAVICUST_COMPRESSED_FLAGS + PART, true);
        // The part in the save takes (1..=2, 1..=2), and (3, 2) uncompressed.
        let part = |col, row, compressed| tango_gamesupport_common_dataview::save::NavicustPart {
            id: PART,
            col,
            row,
            rot: 0,
            compressed,
        };
        let view = save.view_navicust().unwrap();
        assert_eq!(view.refuses(&part(4, 2, true), &Assets), None);
        assert!(
            view.refuses(&part(4, 2, false), &Assets) == Some(NavicustRefusal::Copies),
            "the first would grow into it"
        );
        assert!(
            view.refuses(&part(2, 4, false), &Assets).is_none(),
            "there is room for both to grow"
        );
    }

    #[test]
    fn a_style_is_put_on_and_taken_off() {
        let mut save = blank_save(0);
        assert!(save.set_style(0x1b));
        assert_eq!((save.buf[STYLE_OFFSET], save.buf[OWN_STYLE_OFFSET]), (0x1b, 0x1b));

        // In no style, he still has the one he has, as far as it has come.
        save.buf[OWN_STYLE_OFFSET] = 0x9b;
        save.buf[OWN_STYLE_PROGRESS_OFFSET] = 3;
        assert!(save.set_style(0));
        assert_eq!((save.buf[STYLE_OFFSET], save.buf[OWN_STYLE_OFFSET]), (0, 0x9b));
        assert!(save.set_style(0x1b));
        assert_eq!((save.buf[STYLE_OFFSET], save.buf[OWN_STYLE_PROGRESS_OFFSET]), (0x9b, 3));
        assert_eq!(save.view_navicust().unwrap().style(), Some(0x1b));

        assert!(save.set_style(0x0a));
        assert_eq!(
            (save.buf[OWN_STYLE_OFFSET], save.buf[OWN_STYLE_PROGRESS_OFFSET]),
            (0x0a, 0)
        );

        for not_one in [0x01, 0x08, 0x0d, 0x4a, 0xff] {
            assert!(!save.set_style(not_one));
        }
        assert_eq!(save.buf[STYLE_OFFSET], 0x0a);
    }

    #[test]
    fn hp_comes_back_outside_the_net_only() {
        let mut save = blank_save(0);
        let info = |_| rebuild::PartInfo::default();
        save.buf[HP_MEMORIES_OFFSET] = 45;
        assert!(save.set_ex_code(Some(0x2a)));
        save.write_build(&save.build_with(&info));
        assert_eq!((save.u16(HP_OFFSET), save.u16(MAX_HP_OFFSET)), (1700, 1700));

        save.buf[AREA_OFFSET] = 0x90;
        save.set_u16(HP_OFFSET, 650);
        save.set_u16(HP_COPY_OFFSET, 650);
        save.write_build(&save.build_with(&info));
        assert_eq!((save.u16(HP_OFFSET), save.u16(MAX_HP_OFFSET)), (650, 1700));

        assert!(!save.set_ex_code(Some(0x42)));
        assert!(save.set_ex_code(None));
        save.buf[HP_MEMORIES_OFFSET] = 0;
        save.write_build(&save.build_with(&info));
        assert_eq!((save.u16(HP_OFFSET), save.u16(MAX_HP_OFFSET)), (100, 100));
    }

    /// The saves Tango comes with were saved by the game.
    #[test]
    fn untouched_saves_stay_as_they_are() {
        let saves = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tango-gamesupport-bn3/src/saves");
        let mut seen = 0;
        for entry in std::fs::read_dir(saves).unwrap() {
            let wram = std::fs::read(entry.unwrap().path()).unwrap();
            let save = Save::from_wram(
                &wram,
                GameInfo {
                    variant: Variant::White,
                },
            )
            .unwrap();
            let mut again = save.clone();
            again.write_build(&save.build_with(&|_| rebuild::PartInfo::default()));
            assert!(again.buf == save.buf);
            seen += 1;
        }
        assert!(seen > 0);
    }

    #[test]
    fn compressed_parts_read_the_games_compression_flags() {
        let mut save = save_with_part(true);
        assert!(!legal(&save), "drawn compressed without its Compression code");

        // The part's flag is a bit of save byte 0x310 + id / 8. Flag
        // 0x2e0 + id, which tango used to read, is an unrelated flag.
        save.set_flag(0x02e0 + PART, true);
        assert!(!save.view_navicust().unwrap().navicust_part(0).unwrap().compressed);
        save.set_flag(NAVICUST_COMPRESSED_FLAGS + PART, true);
        assert_ne!(save.buf[0x310 + PART / 8] & (0x80 >> (PART % 8)), 0);
        assert!(save.view_navicust().unwrap().navicust_part(0).unwrap().compressed);
        assert!(legal(&save));
    }

    #[test]
    fn an_uncompressed_shape_still_fails_once_the_part_is_compressed() {
        let mut save = save_with_part(false);
        assert!(legal(&save));
        save.set_flag(NAVICUST_COMPRESSED_FLAGS + PART, true);
        assert!(!legal(&save));
    }
}

pub struct NavicustView<S> {
    save: S,
}

/// The first of the game flags that mark a NaviCust part as compressed:
/// flag `NAVICUST_COMPRESSED_FLAGS + id` is set when part `id` takes its
/// compressed shape. The game picks a part's shape by testing that flag
/// (US Blue 0x0803AEC2; the same routine in White and the Japanese
/// versions), and a correct Compression code sets it for all four colors
/// of the part (US Blue 0x0803B7EC). It is a flag number, not a byte
/// offset: the flags start at save byte 0x30 + 0x1700 / 8 = 0x310.
const NAVICUST_COMPRESSED_FLAGS: usize = 0x1700;

#[repr(packed, C)]
#[derive(bytemuck::AnyBitPattern, bytemuck::NoUninit, Clone, Copy, Default)]
struct RawNavicustPart {
    id: u8,
    _unk_01: u8,
    col: u8,
    row: u8,
    rot: u8,
    _unk_05: [u8; 3],
}
const _: () = assert!(std::mem::size_of::<RawNavicustPart>() == 0x8);

impl<S: std::ops::Deref<Target = Save>> tango_gamesupport_common_dataview::save::NavicustView for NavicustView<S> {
    fn size(&self) -> [usize; 2] {
        [5, 5]
    }

    fn style(&self) -> Option<usize> {
        Some((self.save.buf[STYLE_OFFSET] & 0x3f) as usize)
    }

    fn navicust_part(&self, i: usize) -> Option<tango_gamesupport_common_dataview::save::NavicustPart> {
        if i >= self.count() {
            return None;
        }

        let raw = bytemuck::pod_read_unaligned::<RawNavicustPart>(
            &self.save.buf[NAVICUST_PARTS_OFFSET + i * std::mem::size_of::<RawNavicustPart>()..]
                [..std::mem::size_of::<RawNavicustPart>()],
        );

        if raw.id == 0 {
            return None;
        }

        Some(tango_gamesupport_common_dataview::save::NavicustPart {
            id: raw.id as usize,
            col: raw.col,
            row: raw.row,
            rot: raw.rot,
            compressed: self.save.flag(NAVICUST_COMPRESSED_FLAGS + raw.id as usize),
        })
    }

    fn materialized(&self) -> tango_gamesupport_common_dataview::navicust::MaterializedNavicust {
        tango_gamesupport_common_dataview::navicust::materialized_from_wram(
            &self.save.buf[NAVICUST_GRID_OFFSET..][..(5 * 5)],
            [5, 5],
        )
    }

    fn navicust_color_bar(&self) -> Vec<Option<tango_gamesupport_common_dataview::rom::NavicustPartColor>> {
        vec![
            Some(tango_gamesupport_common_dataview::rom::NavicustPartColor::White),
            Some(tango_gamesupport_common_dataview::rom::NavicustPartColor::Pink),
            Some(tango_gamesupport_common_dataview::rom::NavicustPartColor::Yellow),
            extra_ncp_color(self.style().unwrap() as u8),
        ]
    }

    /// Only one part may be off color; and since a program is compressed in
    /// all its copies at once, the others have to fit as this one is.
    fn refuses(
        &self,
        part: &tango_gamesupport_common_dataview::save::NavicustPart,
        assets: &dyn tango_gamesupport_common_dataview::rom::Assets,
    ) -> Option<NavicustRefusal> {
        let style = self.save.buf[STYLE_OFFSET];
        if let (Some(own), Ok(id)) = (own_assets(assets), u8::try_from(part.id)) {
            if own.is_off_color(id, style) && !self.save.off_color_parts(style, own).is_empty() {
                return Some(NavicustRefusal::OffColor);
            }
        }

        let copies = (0..self.count()).filter_map(|slot| self.navicust_part(slot));
        if copies
            .filter(|copy| copy.id / 4 == part.id / 4)
            .all(|copy| copy.compressed == part.compressed)
        {
            return None;
        }
        let mut with = self.save.clone();
        let mut with = NavicustView { save: &mut with };
        let Some(slot) = (0..with.count()).find(|&slot| with.navicust_part(slot).is_none()) else {
            return Some(NavicustRefusal::Copies);
        };
        with.set_navicust_part(slot, Some(part.clone()));
        let fit = tango_gamesupport_common_dataview::navicust::all_fit(&with, [5, 5], assets);
        (!fit).then_some(NavicustRefusal::Copies)
    }
}

/// The first of the four parts, one in each color, that are part `id`'s program.
fn program_start(id: usize) -> usize {
    id / 4 * 4
}

impl<S: std::ops::DerefMut<Target = Save>> tango_gamesupport_common_dataview::save::NavicustViewMut
    for NavicustView<S>
{
    fn set_navicust_part(
        &mut self,
        i: usize,
        part: Option<tango_gamesupport_common_dataview::save::NavicustPart>,
    ) -> bool {
        if i >= self.count() {
            return false;
        }
        let raw = match part {
            Some(part) => {
                if part.id >= super::NUM_NAVICUST_PARTS {
                    return false;
                }
                // The game compresses a program, not a part: in all its
                // colors, and wherever it is installed.
                for id in program_start(part.id)..program_start(part.id) + 4 {
                    self.save.set_flag(NAVICUST_COMPRESSED_FLAGS + id, part.compressed);
                }
                RawNavicustPart {
                    id: part.id as u8,
                    col: part.col,
                    row: part.row,
                    rot: part.rot,
                    ..Default::default()
                }
            }
            // An all-zero part (id 0) reads back as an empty slot.
            None => RawNavicustPart::default(),
        };
        self.save.buf[NAVICUST_PARTS_OFFSET + i * std::mem::size_of::<RawNavicustPart>()..]
            [..std::mem::size_of::<RawNavicustPart>()]
            .copy_from_slice(bytemuck::bytes_of(&raw));
        true
    }

    fn clear_materialized(&mut self) {
        self.save.buf[NAVICUST_GRID_OFFSET..][..5 * 5].fill(0);
    }

    fn rebuild_materialized(&mut self, assets: &dyn tango_gamesupport_common_dataview::rom::Assets) {
        let grid = tango_gamesupport_common_dataview::navicust::materialize(&*self, [5, 5], assets);
        for (to, slot) in self.save.buf[NAVICUST_GRID_OFFSET..][..5 * 5].iter_mut().zip(grid) {
            *to = slot.map_or(0, |slot| slot as u8 + 1);
        }
        if let Some(assets) = own_assets(assets) {
            self.save.rebuild(assets);
        }
    }
}

pub struct NaviView<S> {
    save: S,
}

impl<S: std::ops::Deref<Target = Save>> tango_gamesupport_common_dataview::save::NaviView for NaviView<S> {
    // BN3 has no link-navi roster; the player navi is implicit, so the id is a
    // placeholder the Navi card ignores (the ROM has no navi entry for it).
    fn navi(&self) -> usize {
        0
    }

    fn max_hp(&self, assets: &dyn tango_gamesupport_common_dataview::rom::Assets) -> u16 {
        match own_assets(assets) {
            Some(assets) => self.save.build(assets).max_hp(),
            None => self.save.u16(MAX_HP_OFFSET),
        }
    }

    fn folder_limits(
        &self,
        assets: &dyn tango_gamesupport_common_dataview::rom::Assets,
    ) -> tango_gamesupport_common_dataview::save::FolderLimits {
        // (Worked out, not as the save has it, which may be out of date.)
        let abilities = match own_assets(assets) {
            Some(assets) => self.save.build(assets).abilities,
            None => std::array::from_fn(|at| self.save.buf[ABILITIES_OFFSET + at]),
        };
        let reg_memory = self.save.buf[REG_MEMORY_OFFSET]
            .saturating_add(abilities[rebuild::ability::REG_MEMORY])
            .min(99);
        let mega = usize::from(abilities[rebuild::ability::MEGA]);
        let giga = usize::from(abilities[rebuild::ability::GIGA]);

        tango_gamesupport_common_dataview::save::FolderLimits {
            reg_memory: Some(reg_memory),
            mega_limit: Some(mega),
            giga_limit: Some(giga),
            max_copies: |chip| match chip.class() {
                tango_gamesupport_common_dataview::rom::ChipClass::Mega
                | tango_gamesupport_common_dataview::rom::ChipClass::Giga => 1,
                tango_gamesupport_common_dataview::rom::ChipClass::Standard => 4,
                _ => 0,
            },
            ..Default::default()
        }
    }
}
