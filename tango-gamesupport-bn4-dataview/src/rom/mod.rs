mod msg;
pub mod navicust;
pub mod patch_cards;
pub use patch_cards::{
    PatchCard4Aura, PatchCard4Bug, PatchCard4Color, PatchCard4Effect, PatchCard4Panel, PatchCard4PetColor,
    PatchCard4Shot, PatchCard4Soul,
};

use tango_gamesupport_common_dataview::rom::{LegalChips, OtherVersion};

const RED_SUN_LEGAL_CHIPS: LegalChips =
    LegalChips::from_ranges(&[1..=186, 201..=280, 301..=301, 304..=304, 307..=308, 310..=312]);
const BLUE_MOON_LEGAL_CHIPS: LegalChips =
    LegalChips::from_ranges(&[1..=186, 201..=280, 302..=303, 305..=306, 309..=309, 311..=312]);

pub struct Offsets {
    legal_chips: LegalChips,
    other_version: OtherVersion,
    chip_data: u32,
    chip_names_pointers: u32,
    chip_descriptions_pointers: u32,
    chip_icon_palette_pointer: u32,
    ncp_data: u32,
    ncp_names_pointer: u32,
    ncp_descriptions_pointer: u32,
    element_icon_palette_pointer: u32,
    element_icons_pointer: u32,
    navicust_bg: image::Rgba<u8>,
    patch_card_names: &'static [&'static str; super::NUM_PATCH_CARD4S],
}

const NAVICUST_BG_RS: image::Rgba<u8> = image::Rgba([0x8c, 0x10, 0x10, 0xff]);
const NAVICUST_BG_BM: image::Rgba<u8> = image::Rgba([0x52, 0x10, 0xad, 0xff]);

#[rustfmt::skip]
pub static B4WJ_01: Offsets = Offsets {
    legal_chips:                    RED_SUN_LEGAL_CHIPS,
    other_version:                  OtherVersion { variant: 1, legal_chips: BLUE_MOON_LEGAL_CHIPS },
    chip_data:                      0x0801972c,
    chip_names_pointers:            0x0804fa6c,
    chip_descriptions_pointers:     0x0801fd20,
    chip_icon_palette_pointer:      0x080159d4,
    ncp_data:                       0x08045538,
    ncp_names_pointer:              0x0804fa7c,
    ncp_descriptions_pointer:       0x0803e55c,
    element_icon_palette_pointer:   0x081098ac,
    element_icons_pointer:          0x081098a0,

    navicust_bg: NAVICUST_BG_RS,
    patch_card_names: patch_cards::JA_NAMES,
};

#[rustfmt::skip]
pub static B4BJ_01: Offsets = Offsets {
    legal_chips:                    BLUE_MOON_LEGAL_CHIPS,
    other_version:                  OtherVersion { variant: 0, legal_chips: RED_SUN_LEGAL_CHIPS },
    chip_data:                      0x0801972c,
    chip_names_pointers:            0x0804fa78,
    chip_descriptions_pointers:     0x0801fd20,
    chip_icon_palette_pointer:      0x080159d4,
    ncp_data:                       0x08045540,
    ncp_names_pointer:              0x0804fa88,
    ncp_descriptions_pointer:       0x0803e564,
    element_icon_palette_pointer:   0x081098b8,
    element_icons_pointer:          0x081098ac,

    navicust_bg: NAVICUST_BG_BM,
    patch_card_names: patch_cards::JA_NAMES,
};

#[rustfmt::skip]
pub static B4WE_00: Offsets = Offsets {
    legal_chips:                    RED_SUN_LEGAL_CHIPS,
    other_version:                  OtherVersion { variant: 1, legal_chips: BLUE_MOON_LEGAL_CHIPS },
    chip_data:                      0x080197ec,
    chip_names_pointers:            0x0804fb74,
    chip_descriptions_pointers:     0x0801fde0,
    chip_icon_palette_pointer:      0x08015a78,
    ncp_data:                       0x0804563c,
    ncp_names_pointer:              0x0804fb84,
    ncp_descriptions_pointer:       0x0803e63c,
    element_icon_palette_pointer:   0x08106bd8,
    element_icons_pointer:          0x081099cc,

    navicust_bg: NAVICUST_BG_RS,
    patch_card_names: patch_cards::EN_NAMES,
};

#[rustfmt::skip]
pub static B4BE_00: Offsets = Offsets {
    legal_chips:                    BLUE_MOON_LEGAL_CHIPS,
    other_version:                  OtherVersion { variant: 0, legal_chips: RED_SUN_LEGAL_CHIPS },
    chip_data:                      0x080197ec,
    chip_names_pointers:            0x0804fb80,
    chip_descriptions_pointers:     0x0801fde0,
    chip_icon_palette_pointer:      0x08015a78,
    ncp_data:                       0x08045644,
    ncp_names_pointer:              0x0804fb90,
    ncp_descriptions_pointer:       0x0803e644,
    element_icon_palette_pointer:   0x081099e4,
    element_icons_pointer:          0x081099d8,

    navicust_bg: NAVICUST_BG_BM,
    patch_card_names: patch_cards::EN_NAMES,
};

pub struct Assets {
    offsets: &'static Offsets,
    msg_parser: msg::Parser,
    mapper: tango_gamesupport_common_dataview::rom::MemoryMapper,
    chip_icon_palette: tango_gamesupport_common_dataview::rom::Palette,
    element_icon_palette: tango_gamesupport_common_dataview::rom::Palette,
}

struct Chip<'a> {
    id: usize,
    assets: &'a Assets,
}

/// What a chip's effect is like. (Only what is read here has a name.)
#[bitfield_struct::bitfield(u8)]
#[derive(bytemuck::AnyBitPattern)]
struct EffectFlags {
    #[bits(5)]
    __: u8,
    dark: bool,
    #[bits(2)]
    __: u8,
}

#[repr(packed, C)]
#[derive(bytemuck::AnyBitPattern, Clone, Copy)]
struct RawChip {
    codes: [u8; 4],
    _attack_element: u8,
    _rarity: u8,
    mb: u8,
    element: u8,
    class: u8,

    effect_flags: EffectFlags,

    _counter_settings: u8,
    _attack_family: u8,
    _attack_subfamily: u8,
    _dark_soul_usage_behavior: u8,
    _unk_0e: [u8; 2],
    _attack_params: [u8; 4],
    _delay: u8,
    _karma: u8,
    _library_flags: u8,
    _unk_17: u8,
    _alphabet_sort: u16,
    attack_power: u16,
    library_sort_order: u16,
    _battle_chip_gate_usage: u8,
    _unused: u8,
    icon_ptr: u32,
    image_ptr: u32,
    palette_ptr: u32,
}
const _: () = assert!(std::mem::size_of::<RawChip>() == 0x2c);

impl<'a> Chip<'a> {
    fn raw(&self) -> RawChip {
        bytemuck::pod_read_unaligned(
            &self.assets.mapper.get(self.assets.offsets.chip_data)[self.id * std::mem::size_of::<RawChip>()..]
                [..std::mem::size_of::<RawChip>()],
        )
    }
}

impl Chip<'_> {
    /// This chip's list icon. `None` when a (patched) ROM's icon
    /// pointer or sheet runs out of mappable range — the trait method
    /// renders those blank instead of panicking.
    fn try_icon(&self) -> Option<image::RgbaImage> {
        let raw = self.raw();
        let tiles = self.assets.mapper.get(raw.icon_ptr);
        let paletted = tango_gamesupport_common_dataview::rom::read_merged_tiles(
            tiles.get(..tango_gamesupport_common_dataview::rom::TILE_BYTES * 2 * 2)?,
            2,
        )
        .ok()?;
        Some(tango_gamesupport_common_dataview::rom::apply_palette(
            paletted,
            &self.assets.chip_icon_palette,
        ))
    }

    /// This chip's artwork, same fallible-read rule as
    /// [`try_icon`](Self::try_icon).
    fn try_image(&self) -> Option<image::RgbaImage> {
        let raw = self.raw();
        let tiles = self.assets.mapper.get(raw.image_ptr);
        let paletted = tango_gamesupport_common_dataview::rom::read_merged_tiles(
            tiles.get(..tango_gamesupport_common_dataview::rom::TILE_BYTES * 7 * 6)?,
            7,
        )
        .ok()?;
        let palette_raw = self.assets.mapper.get(raw.palette_ptr);
        let palette = bytemuck::pod_read_unaligned::<tango_gamesupport_common_dataview::rom::Palette>(
            palette_raw.get(..std::mem::size_of::<tango_gamesupport_common_dataview::rom::Palette>())?,
        );
        Some(tango_gamesupport_common_dataview::rom::apply_palette(
            paletted, &palette,
        ))
    }
}

impl<'a> tango_gamesupport_common_dataview::rom::Chip for Chip<'a> {
    fn name(&self) -> Option<String> {
        let pointer = self.assets.offsets.chip_names_pointers + ((self.id / 0x100) * 4) as u32;
        let id = self.id % 0x100;

        let region = self.assets.mapper.get(bytemuck::pod_read_unaligned::<u32>(
            &self.assets.mapper.get(pointer)[..std::mem::size_of::<u32>()],
        ));
        let entry = tango_gamesupport_common_dataview::msg::get_entry(&region, id)?;

        self.assets
            .msg_parser
            .parse(entry)
            .ok()?
            .into_iter()
            .map(|part| {
                Some(match part {
                    tango_gamesupport_common_dataview::msg::Chunk::Text(s) => s,
                    tango_gamesupport_common_dataview::msg::Chunk::Command(command) => match command {
                        msg::Command::EreaderNameCommand(cmd) => {
                            if let Ok(parts) = self.assets.msg_parser.parse(&self.assets.mapper.get(
                                (super::save::EREADER_NAME_OFFSET + cmd.index as usize * super::save::EREADER_NAME_SIZE)
                                    as u32
                                    | 0x02000000,
                            )) {
                                parts
                                    .into_iter()
                                    .flat_map(|part| {
                                        match part {
                                            tango_gamesupport_common_dataview::msg::Chunk::Text(s) => s,
                                            _ => "".to_string(),
                                        }
                                        .chars()
                                        .collect::<Vec<_>>()
                                    })
                                    .collect::<String>()
                            } else {
                                return None;
                            }
                        }
                        _ => "".to_string(),
                    },
                })
            })
            .collect::<Option<String>>()
    }

    fn description(&self) -> Option<String> {
        let pointer = self.assets.offsets.chip_descriptions_pointers + ((self.id / 0x100) * 4) as u32;
        let id = self.id % 0x100;

        let region = self.assets.mapper.get(bytemuck::pod_read_unaligned::<u32>(
            &self.assets.mapper.get(pointer)[..std::mem::size_of::<u32>()],
        ));
        let entry = tango_gamesupport_common_dataview::msg::get_entry(&region, id)?;

        self.assets
            .msg_parser
            .parse(entry)
            .ok()?
            .into_iter()
            .map(|part| {
                Some(match part {
                    tango_gamesupport_common_dataview::msg::Chunk::Text(s) => s,
                    tango_gamesupport_common_dataview::msg::Chunk::Command(command) => match command {
                        msg::Command::EreaderDescriptionCommand(cmd) => {
                            if let Ok(parts) = self.assets.msg_parser.parse(&self.assets.mapper.get(
                                (super::save::EREADER_DESCRIPTION_OFFSET
                                    + cmd.index as usize * super::save::EREADER_DESCRIPTION_SIZE)
                                    as u32
                                    | 0x02000000,
                            )) {
                                parts
                                    .into_iter()
                                    .flat_map(|part| {
                                        match part {
                                            tango_gamesupport_common_dataview::msg::Chunk::Text(s) => s,
                                            _ => "".to_string(),
                                        }
                                        .chars()
                                        .collect::<Vec<_>>()
                                    })
                                    .collect::<String>()
                            } else {
                                return None;
                            }
                        }
                        _ => "".to_string(),
                    },
                })
            })
            .collect::<Option<String>>()
    }

    fn icon(&self) -> image::RgbaImage {
        // A (patched) ROM whose pointers run out of mappable range
        // renders blank instead of panicking.
        self.try_icon().unwrap_or_else(|| {
            image::RgbaImage::new(
                (2 * tango_gamesupport_common_dataview::rom::TILE_WIDTH) as u32,
                (2 * tango_gamesupport_common_dataview::rom::TILE_HEIGHT) as u32,
            )
        })
    }

    fn image(&self) -> image::RgbaImage {
        self.try_image().unwrap_or_else(|| {
            image::RgbaImage::new(
                (7 * tango_gamesupport_common_dataview::rom::TILE_WIDTH) as u32,
                (6 * tango_gamesupport_common_dataview::rom::TILE_HEIGHT) as u32,
            )
        })
    }

    fn codes(&self) -> Vec<char> {
        let raw = self.raw();
        raw.codes
            .iter()
            .cloned()
            .filter(|code| *code != 0xff)
            .map(|code| b"ABCDEFGHIJKLMNOPQRSTUVWXYZ*"[code as usize] as char)
            .collect()
    }

    fn element(&self) -> usize {
        let raw = self.raw();
        raw.element as usize
    }

    fn class(&self) -> tango_gamesupport_common_dataview::rom::ChipClass {
        let raw = self.raw();
        match raw.class {
            0 => tango_gamesupport_common_dataview::rom::ChipClass::Standard,
            1 => tango_gamesupport_common_dataview::rom::ChipClass::Mega,
            2 => tango_gamesupport_common_dataview::rom::ChipClass::Giga,
            4 => tango_gamesupport_common_dataview::rom::ChipClass::ProgramAdvance,
            _ => tango_gamesupport_common_dataview::rom::ChipClass::None,
        }
    }

    fn dark(&self) -> bool {
        let raw = self.raw();
        raw.effect_flags.dark()
    }

    fn mb(&self) -> u8 {
        let raw = self.raw();
        raw.mb
    }

    fn attack_power(&self) -> u32 {
        let raw = self.raw();
        if raw.attack_power < 1000 {
            raw.attack_power as u32
        } else {
            0
        }
    }

    fn library_sort_order(&self) -> Option<usize> {
        let raw = self.raw();
        Some(raw.library_sort_order as usize)
    }
}

struct NavicustPart<'a> {
    id: usize,
    assets: &'a Assets,
}

#[repr(packed, C)]
#[derive(bytemuck::AnyBitPattern, Clone, Copy)]
struct RawNavicustPart {
    _unk_00: u8,
    is_solid: u8,
    _unk_02: u8,
    color: u8,
    effect_group: u8,
    _unk_06: [u8; 3],
    uncompressed_bitmap_ptr: u32,
    compressed_bitmap_ptr: u32,
}
const _: () = assert!(std::mem::size_of::<RawNavicustPart>() == 0x10);

/// Decode a raw navicust-part color byte. Shared with the save layer
/// (the color bar uses the same encoding). Note bn4's pink/yellow order
/// differs from bn5/bn6.
pub fn navicust_part_color(raw: u8) -> Option<tango_gamesupport_common_dataview::rom::NavicustPartColor> {
    use tango_gamesupport_common_dataview::rom::NavicustPartColor as C;
    Some(match raw {
        1 => C::White,
        2 => C::Pink,
        3 => C::Yellow,
        4 => C::Red,
        5 => C::Blue,
        6 => C::Green,
        _ => return None,
    })
}

impl<'a> NavicustPart<'a> {
    fn raw(&self) -> RawNavicustPart {
        bytemuck::pod_read_unaligned(
            &self.assets.mapper.get(self.assets.offsets.ncp_data)[self.id * std::mem::size_of::<RawNavicustPart>()..]
                [..std::mem::size_of::<RawNavicustPart>()],
        )
    }
}

impl<'a> tango_gamesupport_common_dataview::rom::NavicustPart for NavicustPart<'a> {
    fn name(&self) -> Option<String> {
        let region = self.assets.mapper.get(bytemuck::pod_read_unaligned::<u32>(
            &self.assets.mapper.get(self.assets.offsets.ncp_names_pointer)[..std::mem::size_of::<u32>()],
        ));
        let entry = tango_gamesupport_common_dataview::msg::get_entry(&region, self.id / 4)?;

        Some(
            self.assets
                .msg_parser
                .parse(entry)
                .ok()?
                .into_iter()
                .flat_map(|part| {
                    match &part {
                        tango_gamesupport_common_dataview::msg::Chunk::Text(s) => s,
                        _ => "",
                    }
                    .chars()
                    .collect::<Vec<_>>()
                })
                .collect::<String>(),
        )
    }

    fn description(&self) -> Option<String> {
        let region = self.assets.mapper.get(bytemuck::pod_read_unaligned::<u32>(
            &self.assets.mapper.get(self.assets.offsets.ncp_descriptions_pointer)[..std::mem::size_of::<u32>()],
        ));
        let entry = tango_gamesupport_common_dataview::msg::get_entry(&region, self.id / 4)?;

        Some(
            self.assets
                .msg_parser
                .parse(entry)
                .ok()?
                .into_iter()
                .flat_map(|part| {
                    match part {
                        tango_gamesupport_common_dataview::msg::Chunk::Text(s) => s,
                        _ => "".to_string(),
                    }
                    .chars()
                    .collect::<Vec<_>>()
                })
                .collect::<String>(),
        )
    }

    fn color(&self) -> Option<tango_gamesupport_common_dataview::rom::NavicustPartColor> {
        navicust_part_color(self.raw().color)
    }

    fn is_solid(&self) -> bool {
        let raw = self.raw();
        raw.is_solid == 0
    }

    fn uncompressed_bitmap(&self) -> tango_gamesupport_common_dataview::rom::NavicustBitmap {
        let raw = self.raw();
        ndarray::Array2::from_shape_vec(
            (5, 5),
            self.assets.mapper.get(raw.uncompressed_bitmap_ptr)[..25]
                .iter()
                .map(|x| *x != 0)
                .collect(),
        )
        .unwrap()
    }

    fn compressed_bitmap(&self) -> Option<tango_gamesupport_common_dataview::rom::NavicustBitmap> {
        // BN4 has compressed bitmaps but doens't use them. In fact, the one for UnderSht is just wrong.
        None
    }
}

/// The locale-independent definition of a patch card (decoded from the ROM).
/// Names live separately ([`patch_cards::JA_NAMES`]/[`EN_NAMES`](patch_cards::EN_NAMES))
/// since they come from the physical cards, not the ROM.
pub struct PatchCard4 {
    pub(crate) slot: u8,
    pub(crate) effect: PatchCard4Effect,
    pub(crate) bugs: &'static [PatchCard4Bug],
}

/// A patch card joined with its locale name -- what
/// [`Assets::patch_card4`] hands the BN4 UI. Concrete (this model is
/// BN4's own); the UI reaches it by downcasting the shared assets
/// (`underlying_any`).
pub struct PatchCard4Info {
    pub name: &'static str,
    pub slot: u8,
    pub effect: PatchCard4Effect,
    pub bugs: &'static [PatchCard4Bug],
}

impl Assets {
    /// The Mod Card catalog entry for `id`, or `None` for id 0 / gaps.
    pub fn patch_card4(&self, id: usize) -> Option<PatchCard4Info> {
        let data = patch_cards::PATCH_CARDS.get(id)?.as_ref()?;
        let name = self.offsets.patch_card_names.get(id).copied().unwrap_or("");
        Some(PatchCard4Info {
            name,
            slot: data.slot,
            effect: data.effect,
            bugs: data.bugs,
        })
    }

    pub fn num_patch_card4s(&self) -> usize {
        super::NUM_PATCH_CARD4S
    }
}

impl Assets {
    pub fn new(offsets: &'static Offsets, charset: &[&str], rom: Vec<u8>, wram: Vec<u8>) -> Self {
        let mapper = tango_gamesupport_common_dataview::rom::MemoryMapper::new(rom, wram);

        let chip_icon_palette = bytemuck::pod_read_unaligned::<tango_gamesupport_common_dataview::rom::Palette>(
            &mapper.get(bytemuck::pod_read_unaligned::<u32>(
                &mapper.get(offsets.chip_icon_palette_pointer)[..std::mem::size_of::<u32>()],
            ))[..std::mem::size_of::<tango_gamesupport_common_dataview::rom::Palette>()],
        );

        let element_icon_palette = bytemuck::pod_read_unaligned::<tango_gamesupport_common_dataview::rom::Palette>(
            &mapper.get(bytemuck::pod_read_unaligned::<u32>(
                &mapper.get(offsets.element_icon_palette_pointer)[..std::mem::size_of::<u32>()],
            ))[..std::mem::size_of::<tango_gamesupport_common_dataview::rom::Palette>()],
        );

        Self {
            offsets,
            msg_parser: msg::parser(charset),
            mapper,
            chip_icon_palette,
            element_icon_palette,
        }
    }
}

impl tango_gamesupport_common_dataview::rom::Assets for Assets {
    fn chip_is_legal(&self, id: usize) -> bool {
        self.offsets.legal_chips.contains(id)
    }

    fn chip_other_version(&self, id: usize) -> Option<u8> {
        self.offsets.other_version.only(self.offsets.legal_chips, id)
    }

    fn chip(&self, id: usize) -> Option<Box<dyn tango_gamesupport_common_dataview::rom::Chip + '_>> {
        if id >= self.num_chips() {
            return None;
        }
        Some(Box::new(Chip { id, assets: self }))
    }

    fn num_chips(&self) -> usize {
        super::NUM_CHIPS
    }

    fn element_icon(&self, id: usize) -> Option<image::RgbaImage> {
        if id >= 13 {
            return None;
        }

        let buf = self.mapper.get(bytemuck::pod_read_unaligned::<u32>(
            self.mapper
                .get(self.offsets.element_icons_pointer)
                .get(..std::mem::size_of::<u32>())?,
        ));
        let paletted = tango_gamesupport_common_dataview::rom::read_merged_tiles(
            buf.get(id * tango_gamesupport_common_dataview::rom::TILE_BYTES * 4..)?
                .get(..tango_gamesupport_common_dataview::rom::TILE_BYTES * 2 * 2)?,
            2,
        )
        .ok()?;
        Some(tango_gamesupport_common_dataview::rom::apply_palette(
            paletted,
            &self.element_icon_palette,
        ))
    }

    fn navicust_part(&self, id: usize) -> Option<Box<dyn tango_gamesupport_common_dataview::rom::NavicustPart + '_>> {
        if id >= self.num_navicust_parts() {
            return None;
        }
        Some(Box::new(NavicustPart { id, assets: self }))
    }

    fn num_navicust_parts(&self) -> usize {
        super::NUM_NAVICUST_PARTS
    }

    fn navicust_layout(&self) -> Option<tango_gamesupport_common_dataview::rom::NavicustLayout> {
        Some(tango_gamesupport_common_dataview::rom::NavicustLayout {
            command_line: 2,
            has_out_of_bounds: false,
            background: self.offsets.navicust_bg,
        })
    }
}

#[rustfmt::skip]
pub const EN_CHARSET: &[&str] = &[" ", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z", "*", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z", "-", "×", "=", ":", "%", "?", "+", "÷", "※", "ー", "!", "&", ",", "。", ".", "・", ";", "'", "\"", "~", "/", "(", ")", "「", "」", "α", "β", "Ω", "V5", "_", "[MB]", "[z]", "[square]", "[circle]", "[cross]", "■", "⋯", "…", "#", "[bracket1]", "[bracket2]", ">", "<", "★", "♥", "♦", "♣", "♠", "�", "�", "�", "�", "�", "�", "�", "�", "�", "�", "�", "�", "�", "�", "[?]"];

#[rustfmt::skip]
pub const JA_CHARSET: &[&str] = &[" ", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "ア", "イ", "ウ", "エ", "オ", "カ", "キ", "ク", "ケ", "コ", "サ", "シ", "ス", "セ", "ソ", "タ", "チ", "ツ", "テ", "ト", "ナ", "ニ", "ヌ", "ネ", "ノ", "ハ", "ヒ", "フ", "ヘ", "ホ", "マ", "ミ", "ム", "メ", "モ", "ヤ", "ユ", "ヨ", "ラ", "リ", "ル", "レ", "ロ", "ワ", "熱", "斗", "ヲ", "ン", "ガ", "ギ", "グ", "ゲ", "ゴ", "ザ", "ジ", "ズ", "ゼ", "ゾ", "ダ", "ヂ", "ヅ", "デ", "ド", "バ", "ビ", "ブ", "ベ", "ボ", "パ", "ピ", "プ", "ペ", "ポ", "ァ", "ィ", "ゥ", "ェ", "ォ", "ッ", "ャ", "ュ", "ョ", "ヴ", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z", "*", "-", "×", "=", ":", "%", "?", "+", "空", "港", "ー", "!", "現", "実", "&", "、", "。", ".", "・", ";", "’", "\"", "~", "/", "(", ")", "「", "」", "V2", "V3", "V4", "V5", "_", "[z]", "周", "あ", "い", "う", "え", "お", "か", "き", "く", "け", "こ", "さ", "し", "す", "せ", "そ", "た", "ち", "つ", "て", "と", "な", "に", "ぬ", "ね", "の", "は", "ひ", "ふ", "へ", "ほ", "ま", "み", "む", "め", "も", "や", "ゆ", "よ", "ら", "り", "る", "れ", "ろ", "わ", "研", "究", "を", "ん", "が", "ぎ", "ぐ", "げ", "ご", "ざ", "じ", "ず", "ぜ", "ぞ", "だ", "ぢ", "づ", "で", "ど", "ば", "び", "ぶ", "べ", "ぼ", "ぱ", "ぴ", "ぷ", "ぺ", "ぽ", "ぁ", "ぃ", "ぅ", "ぇ", "ぉ", "っ", "ゃ", "ゅ", "ょ", "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y", "z", "容", "量", "全", "木", "[MB]", "無", "嵐", "[square]", "[circle]", "[cross]", "駅", "匠", "不", "止", "彩", "起", "父", "集", "院", "一", "二", "三", "四", "五", "六", "七", "八", "陽", "十", "百", "千", "万", "脳", "上", "下", "左", "右", "手", "足", "日", "目", "月", "転", "各", "人", "入", "出", "山", "口", "光", "電", "気", "助", "科", "戸", "名", "前", "学", "校", "省", "祐", "室", "世", "界", "舟", "朗", "枚", "野", "悪", "路", "闇", "大", "小", "中", "自", "分", "間", "村", "花", "問", "異", "門", "城", "王", "兄", "帯", "道", "行", "街", "屋", "水", "見", "終", "丁", "桜", "先", "生", "長", "今", "了", "点", "井", "子", "言", "太", "属", "風", "会", "性", "持", "時", "勝", "赤", "毎", "年", "火", "改", "計", "画", "休", "体", "波", "回", "外", "地", "病", "正", "造", "値", "合", "戦", "川", "秋", "原", "町", "所", "用", "金", "郎", "作", "数", "方", "社", "攻", "撃", "力", "同", "武", "何", "発", "少", "味", "以", "白", "早", "暮", "面", "組", "後", "文", "字", "本", "階", "明", "才", "者", "立", "泉", "々", "ヶ", "連", "射", "国", "綾", "切", "土", "炎", "伊", "■"];
