use tango_gamesupport_common_dataview::save::ChipsView as _;

pub const SAVE_SIZE: usize = 0x3a78;
pub const GAME_NAME_OFFSET: usize = 0x1198;
pub const CHECKSUM_OFFSET: usize = 0x114c;

/// The style in use: its element, its type from bit 3, and from bit 6 how far
/// it has come, less one.
const STYLE_OFFSET: usize = 0x0dc1;
/// MegaMan's buster's attack, speed and charge, his HP and his max HP, as his
/// style leaves them.
const STATS_OFFSET: usize = 0x0dd4;
const HP_OFFSET: usize = 0x0de0;
const MAX_HP_OFFSET: usize = 0x0de2;
/// The styles he has, five a type: how far each has come, or 0.
const STYLES_OFFSET: usize = 0x0f00;
const NUM_STYLE_SLOTS: usize = 5 * 5 + 1;
/// The normal style's, and Hub's.
const NORMAL_SLOT: usize = 0;
const HUB_SLOT: usize = 5 * 5;
/// The game's list of them has this many lines: these two, and the two others
/// it lets him have.
const MAX_STYLES: usize = 4;
/// How far a style comes.
const MAX_STYLE_LEVEL: u8 = 3;
/// The same as his style finds them.
const BASE_STATS_OFFSET: usize = 0x1128;
const BASE_HP_OFFSET: usize = 0x1130;
const BASE_MAX_HP_OFFSET: usize = 0x1132;

#[derive(Clone)]
pub struct Save {
    buf: [u8; SAVE_SIZE],
}

impl Save {
    pub fn new(buf: &[u8]) -> Result<Self, tango_gamesupport_common_dataview::save::Error> {
        let save = Save::from_wram(buf)?;
        let n = &save.buf[GAME_NAME_OFFSET..][..20];
        if n != b"ROCKMANEXE2 20011016" {
            return Err(tango_gamesupport_common_dataview::save::Error::InvalidGameName(
                n.to_vec(),
            ));
        }

        tango_gamesupport_common_dataview::save::verify_checksum(save.checksum(), save.compute_checksum(), 0)?;

        Ok(save)
    }

    pub fn from_wram(buf: &[u8]) -> Result<Self, tango_gamesupport_common_dataview::save::Error> {
        Ok(Self {
            buf: tango_gamesupport_common_dataview::save::read_image(buf, 0)?,
        })
    }

    pub fn checksum(&self) -> u32 {
        tango_gamesupport_common_dataview::save::read_checksum_u32(&self.buf, CHECKSUM_OFFSET)
    }

    pub fn compute_checksum(&self) -> u32 {
        tango_gamesupport_common_dataview::save::compute_raw_checksum(&self.buf, CHECKSUM_OFFSET) + 0x16
    }

    /// The current Style Change, packed as `(type << 3) | element`; the type decodes via this
    /// crate's `rom::style_type`. Stored next to `equipped_folder_index`
    /// (0x0dc2).
    pub fn style(&self) -> usize {
        (self.buf[STYLE_OFFSET] & 0x3f) as usize
    }

    /// Put MegaMan in style `style`, which he then has: as far as it had come,
    /// or, if he didn't have it, all the way. Returns `false` if there is no
    /// such style.
    pub fn set_style(&mut self, style: u8) -> bool {
        if !super::rom::is_style(style) {
            return false;
        }
        let slot = |style: u8| STYLES_OFFSET + usize::from(style >> 3) * 5 + usize::from(style & 7);
        let (was, now) = (slot(self.style() as u8), slot(style));
        let levels = !matches!(now - STYLES_OFFSET, NORMAL_SLOT | HUB_SLOT);
        if self.buf[now] == 0 {
            self.buf[now] = if levels { MAX_STYLE_LEVEL } else { 1 };
            self.make_room_for_style(was, now);
        }
        let level = if levels {
            self.buf[now].min(MAX_STYLE_LEVEL) - 1
        } else {
            0
        };
        self.buf[STYLE_OFFSET] = style | level << 6;
        self.rebuild_stats();
        true
    }

    /// With more styles than the game's list has lines for, the one he was in
    /// goes, or another; never the normal one, Hub, or the one at `now`.
    fn make_room_for_style(&mut self, was: usize, now: usize) {
        let all = STYLES_OFFSET..STYLES_OFFSET + NUM_STYLE_SLOTS;
        let spare = |at: &usize| ![STYLES_OFFSET + NORMAL_SLOT, STYLES_OFFSET + HUB_SLOT, now].contains(at);
        while all.clone().filter(|&at| self.buf[at] != 0).count() > MAX_STYLES {
            let had = |at: &usize| spare(at) && self.buf[*at] != 0;
            let Some(gone) = Some(was).filter(had).or_else(|| all.clone().find(had)) else {
                return;
            };
            self.buf[gone] = 0;
        }
    }

    /// Work out what the style makes of the buster and the HP, as the game does
    /// (`0x080248D0` in the US version): Guts and Hub double the attack and
    /// have the least speed, and Hub halves the max HP.
    fn rebuild_stats(&mut self) {
        use super::rom::StyleType;
        let style = super::rom::style_type(self.style() as u8);
        let [mut attack, mut speed, charge]: [u8; 3] = self.buf[BASE_STATS_OFFSET..][..3].try_into().unwrap();
        if matches!(style, StyleType::Guts | StyleType::Hub) {
            attack = attack.wrapping_add(1).wrapping_mul(2).wrapping_sub(1);
            speed = 0;
        }
        self.buf[STATS_OFFSET..][..3].copy_from_slice(&[attack, speed, charge]);

        let u16_at = |at: usize| u16::from_le_bytes([self.buf[at], self.buf[at + 1]]);
        let (mut hp, mut max_hp) = (u16_at(BASE_HP_OFFSET), u16_at(BASE_MAX_HP_OFFSET));
        if style == StyleType::Hub {
            max_hp /= 2;
            hp = hp.min(max_hp);
        }
        self.buf[HP_OFFSET..][..2].copy_from_slice(&hp.to_le_bytes());
        self.buf[MAX_HP_OFFSET..][..2].copy_from_slice(&max_hp.to_le_bytes());
    }
}

impl tango_gamesupport_common_dataview::save::Save for Save {
    fn view_chips(&self) -> Option<Box<dyn tango_gamesupport_common_dataview::save::ChipsView + '_>> {
        Some(Box::new(ChipsView { save: self }))
    }

    fn view_chips_mut(&mut self) -> Option<Box<dyn tango_gamesupport_common_dataview::save::ChipsViewMut + '_>> {
        Some(Box::new(ChipsView { save: self }))
    }

    fn view_navi(&self) -> Option<Box<dyn tango_gamesupport_common_dataview::save::NaviView + '_>> {
        Some(Box::new(NaviView { save: self }))
    }

    fn as_raw_wram(&self) -> std::borrow::Cow<'_, [u8]> {
        std::borrow::Cow::Borrowed(&self.buf)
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

const EQUIPPED_FOLDER_OFFSET: usize = 0x0dc2;
/// The Regular-chip slot the game uses for the equipped folder in battle.
/// The three persistent per-folder selections immediately follow it.
const ACTIVE_REGULAR_CHIP_OFFSET: usize = 0x0ddc;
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
        3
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
            &self.save.buf[0x0ab0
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
            .get(0x11b0 + id * 0x12 + variant)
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

        self.save.buf[0x0ab0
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
        self.save.buf[0x0ab0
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
        if let Some(b) = self.save.buf.get_mut(0x11b0 + id * 0x12 + variant) {
            *b = count as u8;
            true
        } else {
            false
        }
    }

    fn rebuild_anticheat(&mut self) {
        // BN2 has no anti-cheat shadow copy (introduced in BN4).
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
        Save::from_wram(&buf).unwrap()
    }

    /// (The numbers are the game's own, from saves it made: all but the normal
    /// style's.)
    #[test]
    fn a_style_makes_its_own_of_the_stats() {
        let mut save = blank_save(0);
        save.buf[BASE_STATS_OFFSET..][..3].fill(4);
        for at in [BASE_HP_OFFSET, BASE_MAX_HP_OFFSET] {
            save.buf[at..][..2].copy_from_slice(&1000u16.to_le_bytes());
        }
        let stats = |save: &Save| -> ([u8; 3], [u8; 4]) {
            let hp = save.buf[HP_OFFSET..][..4].try_into().unwrap();
            (save.buf[STATS_OFFSET..][..3].try_into().unwrap(), hp)
        };
        for (style, byte, buster, hp) in [
            (0x28, 0x28, [9, 0, 4], 500u16),
            (0x09, 0x89, [9, 0, 4], 1000),
            (0x11, 0x91, [4, 4, 4], 1000),
            (0x19, 0x99, [4, 4, 4], 1000),
            (0x21, 0xa1, [4, 4, 4], 1000),
            (0x00, 0x00, [4, 4, 4], 1000),
        ] {
            assert!(save.set_style(style));
            let [low, high] = hp.to_le_bytes();
            assert_eq!(save.buf[STYLE_OFFSET], byte);
            assert_eq!(stats(&save), (buster, [low, high, low, high]), "{style:#x}");
        }
        for no_style in [0x01, 0x08, 0x0d, 0x29, 0x30] {
            assert!(!save.set_style(no_style), "{no_style:#x}");
        }
    }

    #[test]
    fn he_has_no_more_styles_than_the_game_lists() {
        let mut save = blank_save(0);
        let had = |save: &Save| -> Vec<usize> {
            (0..NUM_STYLE_SLOTS)
                .filter(|at| save.buf[STYLES_OFFSET + at] != 0)
                .collect()
        };
        for style in [0x00, 0x28, 0x09, 0x12] {
            assert!(save.set_style(style));
        }
        assert_eq!(had(&save), [0, 6, 12, 25]);
        // The one he was in goes; and the one he had stays as far as it was.
        save.buf[STYLES_OFFSET + 6] = 2;
        assert!(save.set_style(0x24));
        assert_eq!(had(&save), [0, 6, 24, 25]);
        assert!(save.set_style(0x09));
        assert_eq!(save.buf[STYLE_OFFSET], 0x49);
        assert_eq!(had(&save), [0, 6, 24, 25]);
        assert!(save.set_style(0x00));
        assert!(save.set_style(0x1b));
        assert_eq!(had(&save), [0, 18, 24, 25]);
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
}

pub struct NaviView<S> {
    save: S,
}

impl<S: std::ops::Deref<Target = Save>> tango_gamesupport_common_dataview::save::NaviView for NaviView<S> {
    // BN2 has no link-navi roster; the player navi is implicit, so the id is a
    // placeholder the Navi card ignores (the ROM has no navi entry for it).
    fn navi(&self) -> usize {
        0
    }

    fn max_hp(&self, _assets: &dyn tango_gamesupport_common_dataview::rom::Assets) -> u16 {
        bytemuck::pod_read_unaligned::<u16>(&self.save.buf[0x0de2..][..std::mem::size_of::<u16>()])
    }

    fn folder_limits(
        &self,
        _assets: &dyn tango_gamesupport_common_dataview::rom::Assets,
    ) -> tango_gamesupport_common_dataview::save::FolderLimits {
        tango_gamesupport_common_dataview::save::FolderLimits {
            // Regular Memory (raised permanently by RegUP items).
            reg_memory: Some(self.save.buf[0x0dd7]),
            navi_limit: Some(
                if matches!(
                    super::rom::style_type(self.save.style() as u8),
                    super::rom::StyleType::Team | super::rom::StyleType::Hub
                ) {
                    8
                } else {
                    5
                },
            ),
            max_copies: |_| 5,
            ..Default::default()
        }
    }
}
