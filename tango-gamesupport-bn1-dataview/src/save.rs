use tango_gamesupport_common_dataview::save;

pub const SAVE_SIZE: usize = 0x2308;
pub const GAME_NAME_OFFSET: usize = 0x03fc;
pub const CHECKSUM_OFFSET: usize = 0x03f0;

/// The items he has, a count each.
const ITEMS_OFFSET: usize = 0x02d0;
const ARMOR_OFFSET: usize = 0x0227;
/// An armor is worn by the item it is, counted from this one: the normal
/// armor, which is none.
pub(crate) const ARMOR_ITEMS: usize = 0x42;
/// The armors there are: the normal one, Heat, Aqua and Wood. (There is no
/// item for a 1.)
pub const ARMORS: [u8; 4] = [0, 2, 3, 4];

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Region {
    US,
    JP,
}

#[derive(PartialEq, Debug, Clone)]
pub struct GameInfo {
    pub region: Region,
}

#[derive(Clone)]
pub struct Save {
    buf: [u8; SAVE_SIZE],
    game_info: GameInfo,
}

impl Save {
    pub fn new(buf: &[u8]) -> Result<Self, save::Error> {
        let buf: [u8; SAVE_SIZE] = save::read_image(buf, 0)?;

        let game_info = match &buf[GAME_NAME_OFFSET..][..20] {
            b"ROCKMAN EXE 20010120" => GameInfo { region: Region::JP },
            b"ROCKMAN EXE 20010727" => GameInfo { region: Region::US },
            n => {
                return Err(save::Error::InvalidGameName(n.to_vec()));
            }
        };

        let save = Self { buf, game_info };

        save::verify_checksum(save.checksum(), save.compute_checksum(), 0)?;

        Ok(save)
    }

    pub fn from_wram(buf: &[u8], game_info: GameInfo) -> Result<Self, save::Error> {
        Ok(Self {
            buf: save::read_image(buf, 0)?,
            game_info,
        })
    }

    pub fn game_info(&self) -> &GameInfo {
        &self.game_info
    }

    pub fn checksum(&self) -> u32 {
        save::read_checksum_u32(&self.buf, CHECKSUM_OFFSET)
    }

    pub fn compute_checksum(&self) -> u32 {
        save::compute_raw_checksum(&self.buf, CHECKSUM_OFFSET) + 0x16
    }

    /// The armor worn, of [`ARMORS`].
    pub fn armor(&self) -> u8 {
        self.buf[ARMOR_OFFSET]
    }

    /// Put on an armor, which he then has. Returns `false` if there is no
    /// such armor. (The game's own menu writes nothing else: `0x0801BB04` in
    /// the US version.)
    pub fn set_armor(&mut self, armor: u8) -> bool {
        if !ARMORS.contains(&armor) {
            return false;
        }
        self.buf[ARMOR_OFFSET] = armor;
        let owned = &mut self.buf[ITEMS_OFFSET + ARMOR_ITEMS + usize::from(armor)];
        *owned = (*owned).max(1);
        true
    }
}

impl save::Save for Save {
    fn view_chips(&self) -> Option<Box<dyn save::ChipsView + '_>> {
        Some(Box::new(ChipsView { save: self }))
    }

    fn view_chips_mut(&mut self) -> Option<Box<dyn save::ChipsViewMut + '_>> {
        Some(Box::new(ChipsView { save: self }))
    }

    fn view_navi(&self) -> Option<Box<dyn tango_gamesupport_common_dataview::save::NaviView + '_>> {
        Some(Box::new(NaviView { save: self }))
    }

    fn as_raw_wram(&self) -> std::borrow::Cow<'_, [u8]> {
        std::borrow::Cow::Borrowed(&self.buf)
    }

    fn to_sram_dump(&self) -> Vec<u8> {
        save::sram_dump(&self.buf, 0, None)
    }

    fn rebuild_checksum(&mut self) {
        let checksum = self.compute_checksum();
        save::write_checksum_u32(&mut self.buf, CHECKSUM_OFFSET, checksum);
    }
}

pub struct ChipsView<S> {
    save: S,
}

#[repr(packed, C)]
#[derive(bytemuck::AnyBitPattern, bytemuck::NoUninit, Clone, Copy, Default)]
struct RawChip {
    id: u8,
    code: u8,
}
const _: () = assert!(std::mem::size_of::<RawChip>() == 0x2);

impl<S: std::ops::Deref<Target = Save>> save::ChipsView for ChipsView<S> {
    fn num_folders(&self) -> usize {
        1
    }

    fn equipped_folder_index(&self) -> usize {
        0
    }

    fn chip(&self, folder_index: usize, chip_index: usize) -> Option<save::Chip> {
        if folder_index >= 1 || chip_index >= 30 {
            return None;
        }

        let raw = bytemuck::pod_read_unaligned::<RawChip>(
            &self.save.buf[0x01c0 + chip_index * std::mem::size_of::<RawChip>()..][..std::mem::size_of::<RawChip>()],
        );

        Some(save::Chip {
            id: raw.id as usize,
            code: num_traits::FromPrimitive::from_u8(raw.code)?,
        })
    }

    fn pack_count(&self, id: usize, variant: usize) -> Option<usize> {
        if id >= super::NUM_PACK_CHIPS || variant >= 5 {
            return None;
        }
        // counts-first record: buf[base + id*0x10 + variant], variant = code position.
        // Unused code slots hold 0xff padding; a real count never exceeds 99, so
        // treat anything larger as "not owned".
        self.save
            .buf
            .get(0x04a0 + id * 0x10 + variant)
            .map(|&b| if b <= 99 { b as usize } else { 0 })
    }
}

impl<S: std::ops::DerefMut<Target = Save>> save::ChipsViewMut for ChipsView<S> {
    fn set_chip(&mut self, folder_index: usize, chip_index: usize, chip: save::Chip) -> bool {
        if folder_index >= 1 || chip_index >= 30 {
            return false;
        }

        self.save.buf[0x01c0 + chip_index * std::mem::size_of::<RawChip>()..][..std::mem::size_of::<RawChip>()]
            .copy_from_slice(bytemuck::bytes_of(&RawChip {
                id: chip.id as u8,
                code: chip.code as u8,
            }));

        true
    }

    fn clear_chip(&mut self, folder_index: usize, chip_index: usize) -> bool {
        if folder_index >= 1 || chip_index >= 30 {
            return false;
        }

        // 0xff code reads back as an invalid ChipCode, so `chip()` returns None.
        self.save.buf[0x01c0 + chip_index * std::mem::size_of::<RawChip>()..][..std::mem::size_of::<RawChip>()]
            .fill(0xff);

        true
    }

    fn set_pack_count(&mut self, id: usize, variant: usize, count: usize) -> bool {
        if id >= super::NUM_PACK_CHIPS || variant >= 5 {
            return false;
        }
        if let Some(b) = self.save.buf.get_mut(0x04a0 + id * 0x10 + variant) {
            *b = count as u8;
            true
        } else {
            false
        }
    }

    fn rebuild_anticheat(&mut self) {
        // BN1 has no anti-cheat shadow copy (introduced in BN4).
    }
}

pub struct NaviView<S> {
    save: S,
}

impl<S: std::ops::Deref<Target = Save>> tango_gamesupport_common_dataview::save::NaviView for NaviView<S> {
    // BN1 has no link-navi roster; the player navi is implicit, so the id is a
    // placeholder the Navi card ignores (the ROM has no navi entry for it).
    fn navi(&self) -> usize {
        0
    }

    fn max_hp(&self, _assets: &dyn tango_gamesupport_common_dataview::rom::Assets) -> u16 {
        bytemuck::pod_read_unaligned::<u16>(&self.save.buf[0x022e..][..std::mem::size_of::<u16>()])
    }

    fn folder_limits(
        &self,
        _assets: &dyn tango_gamesupport_common_dataview::rom::Assets,
    ) -> tango_gamesupport_common_dataview::save::FolderLimits {
        tango_gamesupport_common_dataview::save::FolderLimits {
            navi_limit: Some(5),
            max_copies: |_| 10,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_armor_put_on_is_had() {
        let mut save = Save::from_wram(&[0; SAVE_SIZE], GameInfo { region: Region::US }).unwrap();
        assert!(!save.set_armor(1));
        assert!(!save.set_armor(5));
        assert!(save.buf.iter().all(|&byte| byte == 0));
        assert!(save.set_armor(3));
        assert_eq!((save.armor(), save.buf[0x0315]), (3, 1));
        assert!(save.set_armor(0));
        assert_eq!((save.armor(), save.buf[0x0315]), (0, 1));
    }
}
