use byteorder::ReadBytesExt;

/// The chip ids a ROM's chip table accepts. These sets are hardcoded from
/// the nonzero pack counts in the corresponding bundled save templates.
#[derive(Clone, Copy, Debug)]
pub struct LegalChips {
    ranges: &'static [std::ops::RangeInclusive<usize>],
}

impl LegalChips {
    pub const NONE: Self = Self { ranges: &[] };

    /// Build a hardcoded, non-contiguous set. Inclusive ranges keep long runs
    /// and isolated chips readable.
    pub const fn from_ranges(ranges: &'static [std::ops::RangeInclusive<usize>]) -> Self {
        Self { ranges }
    }

    pub fn contains(self, chip_id: usize) -> bool {
        self.ranges.iter().any(|range| range.contains(&chip_id))
    }
}

/// The chips of the game's other version: its variant, and what its chip
/// table accepts.
#[derive(Clone, Copy, Debug)]
pub struct OtherVersion {
    pub variant: u8,
    pub legal_chips: LegalChips,
}

impl OtherVersion {
    /// Its variant, if chip `id` is its and not this version's, whose own are
    /// `legal_chips`.
    pub fn only(self, legal_chips: LegalChips, id: usize) -> Option<u8> {
        (self.legal_chips.contains(id) && !legal_chips.contains(id)).then_some(self.variant)
    }
}

#[cfg(test)]
mod legal_chips_tests {
    use super::{LegalChips, OtherVersion};

    #[test]
    fn only_what_this_version_lacks_is_the_others() {
        let here = LegalChips::from_ranges(&[1..=3, 7..=7]);
        let other = OtherVersion {
            variant: 1,
            legal_chips: LegalChips::from_ranges(&[1..=3, 8..=8]),
        };
        assert_eq!(other.only(here, 2), None);
        assert_eq!(other.only(here, 7), None);
        assert_eq!(other.only(here, 8), Some(1));
        assert_eq!(other.only(here, 9), None);
    }

    #[test]
    fn ranges_are_non_contiguous_and_have_no_implicit_tail() {
        let legal = LegalChips::from_ranges(&[1..=3, 7..=7]);
        assert!(!legal.contains(0));
        assert!(legal.contains(1));
        assert!(legal.contains(3));
        assert!(!legal.contains(4));
        assert!(legal.contains(7));
        assert!(!legal.contains(9));
        assert!(!legal.contains(10));
        assert!(!legal.contains(100));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChipClass {
    Standard,
    Navi, // Only used for BN1 and 2.
    Mega,
    Giga,
    None,
    ProgramAdvance,
}

pub trait Chip {
    fn name(&self) -> Option<String>;
    fn description(&self) -> Option<String>;
    fn icon(&self) -> image::RgbaImage;
    fn image(&self) -> image::RgbaImage;
    fn codes(&self) -> Vec<char>;
    fn element(&self) -> usize;
    fn class(&self) -> ChipClass;
    fn dark(&self) -> bool;
    fn mb(&self) -> u8;
    fn attack_power(&self) -> u32;
    fn library_sort_order(&self) -> Option<usize>;
}

pub struct PatchCard56Effect {
    pub id: usize,
    pub kind: PatchCard56EffectKind,
    pub name: Option<String>,
    pub parameter: u8,
    pub is_ability: bool,
    pub is_debuff: bool,
}

pub trait PatchCard56 {
    fn name(&self) -> Option<String>;
    fn mb(&self) -> u8;
    fn effects(&self) -> Vec<PatchCard56Effect>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchCard56EffectKind {
    /// Max HP `+parameter×10`.
    MaxHpPlus,
    /// Max HP `+parameter%`.
    MaxHpPlusPercent,
    /// Max HP `-parameter×10`.
    MaxHpMinus,
    /// Max HP `-parameter%`.
    MaxHpMinusPercent,
    /// Set element to Normal.
    NormalBody,
    /// Set element to Fire.
    FireBody,
    /// Set element to Aqua.
    AquaBody,
    /// Set element to Elec.
    ElecBody,
    /// Set element to Wood.
    WoodBody,
    /// MegaBuster Attack `+parameter`.
    AttackPlus,
    /// MegaBuster Attack `-parameter`.
    AttackMinus,
    /// MegaBuster Attack `×parameter`.
    AttackTimes,
    /// Buster rapid (speed) `+parameter`.
    SpeedPlus,
    /// Buster rapid (speed) `-parameter`.
    SpeedMinus,
    /// Buster charge `+parameter`.
    ChargePlus,
    /// Buster charge `-parameter`.
    ChargeMinus,
    /// Custom screen `+parameter` chips.
    CustomPlus,
    /// Custom screen `-parameter` chips.
    CustomMinus,
    /// Mega-chip folder limit `+parameter`.
    MegaFolderPlus,
    /// Mega-chip folder limit `-parameter`.
    MegaFolderMinus,
    /// Giga-chip folder limit `+parameter`.
    GigaFolderPlus,
    /// Giga-chip folder limit `-parameter`.
    GigaFolderMinus,
    /// DoubleSoul duration `+parameter` turns (BN5 only).
    SoulTimePlus,
    /// DoubleSoul duration `-parameter` turns (BN5 only).
    SoulTimeMinus,
    /// Can't be pushed back.
    SuperArmor,
    /// Immune to status ailments.
    StatusGuard,
    /// Immune to panel-type effects.
    FloatShoes,
    /// Can move over holes.
    AirShoes,
    /// Survive a lethal hit on 1 HP.
    UnderShirt,
    /// The MegaBuster fires three shots at once.
    TripleBuster,
    /// The B-button tap is overridden to a fixed chip or guard. The specific
    /// chip is given by the effect's ROM name.
    BButtonChip,
    /// The MegaBuster's shots gain an added effect. The specific modifier is
    /// given by the effect's ROM name.
    BusterModifier,
    /// The charged B-button shot is overridden to a fixed chip. The specific
    /// chip is given by the effect's ROM name.
    BChargeChip,
    /// Anything the enum above doesn't name: the charge-shot side effects,
    /// the auras, the B+Left chips, the gauge speeds, the Rush/Beat/Tango
    /// supports, and the whole NaviCust bug family. They're all fully
    /// described by the effect's ROM name, so an effect landing here still
    /// displays correctly — it just isn't modelled any finer.
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, std::hash::Hash)]
pub enum NavicustPartColor {
    White,
    Yellow,
    Pink,
    Red,
    Blue,
    Green,
    Orange,
    Purple,
    Gray,
}

pub type NavicustBitmap = ndarray::Array2<bool>;

pub trait NavicustPart {
    fn name(&self) -> Option<String>;
    fn description(&self) -> Option<String>;
    fn color(&self) -> Option<NavicustPartColor>;
    fn is_solid(&self) -> bool;
    fn compressed_bitmap(&self) -> Option<NavicustBitmap>;
    fn uncompressed_bitmap(&self) -> NavicustBitmap;
}

#[derive(Debug, Clone)]
pub enum PatchCard56EffectTemplatePart {
    String(String),
    PrintVar(usize),
}

pub type PatchCard56EffectTemplate = Vec<PatchCard56EffectTemplatePart>;

pub trait Navi {
    fn name(&self) -> Option<String>;
    fn emblem(&self) -> image::RgbaImage;

    /// The navi's intrinsic base max HP, when the game keeps a navi HP table in
    /// the ROM. Games without one return `None`, and callers fall back to the
    /// HP recorded in the save.
    fn base_max_hp(&self) -> Option<u16> {
        None
    }
}

pub struct NavicustLayout {
    pub command_line: usize,
    pub has_out_of_bounds: bool,
    pub background: image::Rgba<u8>,
}

/// A game's ROM-derived tables, as the shared views consume them.
/// Every method defaults to "this game has none of these", so an
/// implementation only speaks for what its game actually models — a
/// game without chips (or without anything at all) doesn't stub out
/// tables that were never its vocabulary.
pub trait Assets: crate::save::AsAny {
    /// Chip legality for this exact ROM. Implementations return statically
    /// extracted ranges; this never depends on the opened save's inventory.
    fn chip_is_legal(&self, id: usize) -> bool {
        let _ = id;
        false
    }

    /// Which other version of the game a chip is from, by its variant: one
    /// this ROM has whole, but that only that version's chip table accepts.
    /// `None` for one that is legal here, or that no version has.
    fn chip_other_version(&self, id: usize) -> Option<u8> {
        let _ = id;
        None
    }

    fn chip(&self, id: usize) -> Option<Box<dyn Chip + '_>> {
        let _ = id;
        None
    }
    fn num_chips(&self) -> usize {
        0
    }
    fn chips_have_mb(&self) -> bool {
        true
    }
    fn element_icon(&self, id: usize) -> Option<image::RgbaImage> {
        let _ = id;
        None
    }
    fn patch_card56(&self, id: usize) -> Option<Box<dyn PatchCard56 + '_>> {
        let _ = id;
        None
    }
    fn num_patch_card56s(&self) -> usize {
        0
    }
    fn navicust_part(&self, id: usize) -> Option<Box<dyn NavicustPart + '_>> {
        let _ = id;
        None
    }
    fn num_navicust_parts(&self) -> usize {
        0
    }
    /// The display name of the style `NavicustView::style()` points at.
    /// The style *system* (types, elements, the extra-NCP color) is
    /// BN3's own model; the equipped style's name is part of the shared
    /// navicust view (the grid's color bar is titled with it), so it
    /// stays a narrow hook here — and patches can override it.
    fn style_name(&self, id: usize) -> Option<String> {
        let _ = id;
        None
    }
    fn navi(&self, id: usize) -> Option<Box<dyn Navi + '_>> {
        let _ = id;
        None
    }
    fn num_navis(&self) -> usize {
        0
    }
    /// The navis the navi-edit grid should show, grouped into the rows it
    /// should lay them out in. Each inner slice is one row of navi ids; the
    /// UI renders rows top-to-bottom and ids left-to-right exactly as given.
    fn navi_order(&self) -> &[&[usize]] {
        &[]
    }
    fn navicust_layout(&self) -> Option<NavicustLayout> {
        None
    }
    /// The game's own concrete assets, for game-specific UIs to downcast
    /// (BN4's Mod Card catalog lives there, not on this trait). Layering
    /// wrappers (the patch-override layer) forward to what they wrap;
    /// everything else answers with itself, which the default provides.
    /// Only name-override-able entities are on the shared trait, so
    /// bypassing a wrapper here loses nothing.
    fn underlying_any(&self) -> &dyn std::any::Any {
        self.as_any()
    }
}

/// The assets of a game that models nothing behind its save (netplay
/// only, no `load_rom_assets_fn`): every default answer, i.e. no
/// tables at all. Loading such a save bakes from these, so the editor
/// shell renders its empty state instead of the game needing a
/// no-assets path.
pub struct EmptyAssets;

impl Assets for EmptyAssets {}

#[repr(transparent)]
#[derive(bytemuck::Pod, bytemuck::Zeroable, Clone, Copy, Default)]
pub struct Bgr555 {
    raw: [u8; 2],
}

impl Bgr555 {
    pub const fn new(raw: [u8; 2]) -> Self {
        Self { raw }
    }

    pub const fn to_le(&self) -> u16 {
        u16::from_le_bytes(self.raw)
    }

    pub const fn to_rgba8(&self) -> image::Rgba<u8> {
        let raw = self.to_le();
        image::Rgba([
            ((raw & 0x1f) * 0xff / 0x1f) as u8,
            (((raw >> 5) & 0x1f) * 0xff / 0x1f) as u8,
            (((raw >> 10) & 0x1f) * 0xff / 0x1f) as u8,
            0xff,
        ])
    }
}

pub type Palette = [Bgr555; 16];

type PalettedImage = image::ImageBuffer<image::Luma<u8>, Vec<u8>>;

pub const TILE_WIDTH: usize = 8;
pub const TILE_HEIGHT: usize = 8;
pub const TILE_BYTES: usize = TILE_WIDTH * TILE_HEIGHT / 2;

pub fn read_tile(raw: &[u8]) -> Result<PalettedImage, std::io::Error> {
    image::ImageBuffer::from_vec(
        TILE_WIDTH as u32,
        TILE_HEIGHT as u32,
        raw.iter().flat_map(|v| vec![v & 0xf, v >> 4]).collect(),
    )
    .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "buffer too small"))
}

pub fn merge_tiles(tiles: &[PalettedImage], cols: usize) -> PalettedImage {
    let rows = tiles.len() / cols;
    let mut img = image::ImageBuffer::new((cols * TILE_WIDTH) as u32, (rows * TILE_HEIGHT) as u32);
    for (i, tile) in tiles.iter().enumerate() {
        let x = i % cols;
        let y = i / cols;
        image::imageops::replace(&mut img, tile, (x * TILE_WIDTH) as i64, (y * TILE_HEIGHT) as i64);
    }
    img
}

pub fn apply_palette(paletted: PalettedImage, palette: &Palette) -> image::RgbaImage {
    image::ImageBuffer::from_vec(
        paletted.width(),
        paletted.height(),
        paletted
            .iter()
            .flat_map(|v| {
                if *v > 0 {
                    palette[*v as usize].to_rgba8()
                } else {
                    image::Rgba([0, 0, 0, 0])
                }
                .0
            })
            .collect(),
    )
    .unwrap()
}

pub fn read_merged_tiles(raw: &[u8], cols: usize) -> Result<PalettedImage, std::io::Error> {
    Ok(merge_tiles(
        &raw.chunks(TILE_BYTES).map(read_tile).collect::<Result<Vec<_>, _>>()?,
        cols,
    ))
}

pub fn unlz77(r: &mut impl std::io::Read) -> std::io::Result<Vec<u8>> {
    let mut out = vec![];

    let header = r.read_u32::<byteorder::LittleEndian>()?;
    if (header & 0xff) != 0x10 {
        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid header"));
    }

    let n = (header >> 8) as usize;
    while out.len() < n {
        let ref_ = r.read_u8()?;

        for i in 0..8 {
            if out.len() >= n {
                break;
            }

            if (ref_ & (0x80 >> i)) == 0 {
                out.push(r.read_u8()?);
                continue;
            }

            // Yes that's right, it's big endian here!
            let info = r.read_u16::<byteorder::BigEndian>()?;

            let m = info >> 12;
            let offset = info & 0x0fff;

            for _ in 0..(m + 3) {
                out.push(out[out.len() - offset as usize - 1]);
            }
        }
    }

    out.truncate(n);
    Ok(out)
}

pub struct MemoryMapper {
    rom: Vec<u8>,
    wram: Vec<u8>,
    unlz77_cache: std::sync::Mutex<std::collections::HashMap<u32, Vec<u8>>>,
}

impl MemoryMapper {
    pub fn new(rom: Vec<u8>, wram: Vec<u8>) -> Self {
        Self {
            rom,
            wram,
            unlz77_cache: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    pub fn get(&self, start: u32) -> std::borrow::Cow<'_, [u8]> {
        #[allow(clippy::manual_range_contains)]
        if start >= 0x02000000 && start < 0x04000000 {
            std::borrow::Cow::Borrowed(&self.wram[(start & !0x02000000) as usize..])
        } else if start >= 0x08000000 && start < 0x0a000000 {
            std::borrow::Cow::Borrowed(&self.rom[(start & !0x08000000) as usize..])
        } else if start >= 0x88000000 && start < 0x8a000000 {
            std::borrow::Cow::Owned(
                self.unlz77_cache
                    .lock()
                    .unwrap()
                    .entry(start)
                    .or_insert_with(|| unlz77(&mut &self.rom[(start & !0x88000000) as usize..]).unwrap()[4..].to_vec())
                    .clone(),
            )
        } else {
            panic!("could not get slice")
        }
    }
}
