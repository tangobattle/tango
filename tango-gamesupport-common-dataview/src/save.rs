pub trait SaveClone {
    fn clone_box(&self) -> Box<dyn Save + Sync + Send>;
}

impl<T> SaveClone for T
where
    T: 'static + Save + Sync + Send + Clone,
{
    fn clone_box(&self) -> Box<dyn Save + Sync + Send> {
        Box::new(self.clone())
    }
}

/// `Any`-upcast, blanket-implemented for every concrete type so trait
/// objects ([`Save`], [`crate::rom::Assets`]) can be downcast to their
/// game's concrete type. This is how game-specific model surface (BN4's
/// patch cards, BN3's styles) stays out of the shared traits: the
/// game's own UI crate downcasts and uses the concrete API.
///
/// Careful with boxes: the blanket impl covers `Box<dyn Save>` itself
/// too, so `boxed.as_any()` answers for the *box*. Go through the trait
/// object — `boxed.as_ref().as_any()` / `boxed.as_mut().as_any_mut()` —
/// to reach the concrete save.
pub trait AsAny {
    fn as_any(&self) -> &dyn std::any::Any;
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}

impl<T: std::any::Any> AsAny for T {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

pub struct FolderLimits {
    pub navi_limit: Option<usize>,
    pub mega_limit: Option<usize>,
    pub giga_limit: Option<usize>,
    pub dark_limit: Option<usize>,
    /// Regular Memory capacity, or `None` if the game has no Regular chip.
    pub reg_memory: Option<u8>,
    /// Combined-MB budget for the Tag pair, or `None` if no Tag chips.
    pub tag_memory: Option<u32>,
    /// Max copies of one chip given its MB.
    pub max_copies: fn(&dyn crate::rom::Chip) -> usize,
}

impl Default for FolderLimits {
    fn default() -> Self {
        Self {
            navi_limit: Default::default(),
            mega_limit: Default::default(),
            giga_limit: Default::default(),
            dark_limit: Default::default(),
            reg_memory: Default::default(),
            tag_memory: Default::default(),
            max_copies: |_| usize::MAX,
        }
    }
}

pub trait Save
where
    Self: SaveClone + AsAny,
{
    fn to_sram_dump(&self) -> Vec<u8>;
    fn as_raw_wram(&self) -> std::borrow::Cow<'_, [u8]>;

    fn rebuild_checksum(&mut self);

    fn uses_common_rules(&self) -> bool {
        true
    }
    /// Return typed findings only when there are violations.
    fn game_violations(&self, _assets: &dyn crate::rom::Assets) -> Option<Box<dyn std::any::Any + Send + Sync>> {
        None
    }

    fn view_chips(&self) -> Option<Box<dyn ChipsView + '_>> {
        None
    }

    fn view_chips_mut(&mut self) -> Option<Box<dyn ChipsViewMut + '_>> {
        None
    }

    /// The BN5/BN6 patch-card list. BN4's slot-based Mod Cards are that
    /// game's own model — its save exposes them concretely (reach it via
    /// [`AsAny`]), not through the shared trait.
    fn view_patch_card56s(&self) -> Option<Box<dyn PatchCard56sView + '_>> {
        None
    }

    fn view_patch_card56s_mut(&mut self) -> Option<Box<dyn PatchCard56sViewMut + '_>> {
        None
    }

    fn view_navi(&self) -> Option<Box<dyn NaviView + '_>> {
        None
    }

    fn view_navi_mut(&mut self) -> Option<Box<dyn NaviViewMut + '_>> {
        None
    }

    /// The navicust customizer, or `None` when the save has no navicust —
    /// either the game has none at all, or a link navi is equipped (see
    /// [`NaviView`]).
    fn view_navicust(&self) -> Option<Box<dyn NavicustView + '_>> {
        None
    }

    fn view_navicust_mut(&mut self) -> Option<Box<dyn NavicustViewMut + '_>> {
        None
    }

    fn view_auto_battle_data(&self) -> Option<Box<dyn AutoBattleDataView + '_>> {
        None
    }

    fn view_auto_battle_data_mut(&mut self) -> Option<Box<dyn AutoBattleDataViewMut + '_>> {
        None
    }
}

impl Clone for Box<dyn Save + Send + Sync> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

pub fn mask(buf: &mut [u8], mask_offset: usize) {
    let mask = bytemuck::pod_read_unaligned::<u32>(&buf[mask_offset..][..std::mem::size_of::<u32>()]);
    for b in buf.iter_mut() {
        *b ^= mask as u8;
    }
    buf[mask_offset..][..std::mem::size_of::<u32>()].copy_from_slice(bytemuck::bytes_of(&mask));
}

pub fn compute_raw_checksum(buf: &[u8], checksum_offset: usize) -> u32 {
    buf.iter().map(|v| *v as u32).sum::<u32>()
        - buf[checksum_offset..][..std::mem::size_of::<u32>()]
            .iter()
            .map(|v| *v as u32)
            .sum::<u32>()
}

/// The size of the GBA SRAM dump a save is written back out as.
pub const SRAM_DUMP_SIZE: usize = 0x10000;

/// The `N`-byte save image starting at `start` in `buf`, or
/// [`Error::InvalidSize`] (with `buf`'s whole length) when `buf` stops
/// short of it.
pub fn read_image<const N: usize>(buf: &[u8], start: usize) -> Result<[u8; N], Error> {
    buf.get(start..)
        .and_then(|buf| buf.get(..N))
        .and_then(|buf| buf.try_into().ok())
        .ok_or(Error::InvalidSize(buf.len()))
}

/// The u32 checksum stored at `checksum_offset`.
pub fn read_checksum_u32(buf: &[u8], checksum_offset: usize) -> u32 {
    bytemuck::pod_read_unaligned::<u32>(&buf[checksum_offset..][..std::mem::size_of::<u32>()])
}

/// Store `checksum` as the u32 at `checksum_offset`.
pub fn write_checksum_u32(buf: &mut [u8], checksum_offset: usize, checksum: u32) {
    buf[checksum_offset..][..std::mem::size_of::<u32>()].copy_from_slice(bytemuck::bytes_of(&checksum));
}

/// `Ok` when the stored checksum `actual` is the `computed` one, else the
/// single-candidate [`Error::ChecksumMismatch`].
pub fn verify_checksum(actual: u32, computed: u32, shift: usize) -> Result<(), Error> {
    if actual != computed {
        return Err(Error::ChecksumMismatch {
            actual,
            expected: vec![computed],
            shift,
        });
    }
    Ok(())
}

/// A [`SRAM_DUMP_SIZE`] SRAM dump holding `image` at `start`, masked in
/// place with the mask word at `mask_offset` for games that mask their
/// save.
pub fn sram_dump(image: &[u8], start: usize, mask_offset: Option<usize>) -> Vec<u8> {
    let mut buf = vec![0; SRAM_DUMP_SIZE];
    let dst = &mut buf[start..][..image.len()];
    dst.copy_from_slice(image);
    if let Some(mask_offset) = mask_offset {
        mask(dst, mask_offset);
    }
    buf
}

// Discriminant order is A..Z then Star — the order the games list codes
// in, so the derived Ord is the sort order.
#[derive(num_derive::FromPrimitive, Clone, Copy, Debug, std::hash::Hash, Eq, PartialEq, Ord, PartialOrd)]
pub enum ChipCode {
    A = 0,
    B = 1,
    C = 2,
    D = 3,
    E = 4,
    F = 5,
    G = 6,
    H = 7,
    I = 8,
    J = 9,
    K = 10,
    L = 11,
    M = 12,
    N = 13,
    O = 14,
    P = 15,
    Q = 16,
    R = 17,
    S = 18,
    T = 19,
    U = 20,
    V = 21,
    W = 22,
    X = 23,
    Y = 24,
    Z = 25,
    Star = 26,
}

impl std::fmt::Display for ChipCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ChipCode::A => "A",
            ChipCode::B => "B",
            ChipCode::C => "C",
            ChipCode::D => "D",
            ChipCode::E => "E",
            ChipCode::F => "F",
            ChipCode::G => "G",
            ChipCode::H => "H",
            ChipCode::I => "I",
            ChipCode::J => "J",
            ChipCode::K => "K",
            ChipCode::L => "L",
            ChipCode::M => "M",
            ChipCode::N => "N",
            ChipCode::O => "O",
            ChipCode::P => "P",
            ChipCode::Q => "Q",
            ChipCode::R => "R",
            ChipCode::S => "S",
            ChipCode::T => "T",
            ChipCode::U => "U",
            ChipCode::V => "V",
            ChipCode::W => "W",
            ChipCode::X => "X",
            ChipCode::Y => "Y",
            ChipCode::Z => "Z",
            ChipCode::Star => "*",
        })
    }
}

impl ChipCode {
    /// Maps a code letter (`'A'..='Z'` or `'*'`) — as returned by
    /// [`crate::rom::Chip::codes`] — to its [`ChipCode`]. The letter's
    /// position in `A..Z*` is exactly the enum discriminant, so this is
    /// a lookup + `FromPrimitive`. Returns `None` for any other char.
    pub fn from_char(c: char) -> Option<ChipCode> {
        let idx = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ*".iter().position(|&b| b as char == c)?;
        num_traits::FromPrimitive::from_usize(idx)
    }
}

#[derive(Clone, Debug, std::hash::Hash, Eq, PartialEq)]
pub struct Chip {
    pub id: usize,
    pub code: ChipCode,
}

pub trait ChipsView {
    fn num_folders(&self) -> usize;
    /// How many chip slots a folder holds. Thirty in the Battle Network
    /// games; Battle Chip Challenge's program deck is twelve.
    fn folder_size(&self) -> usize {
        30
    }
    fn equipped_folder_index(&self) -> usize;
    /// The folder's Regular chip slot. Outer `None` means the game has
    /// no Regular chip feature; inner `None` means it has one but none
    /// is currently set.
    fn regular_chip_index(&self, _folder_index: usize) -> Option<Option<usize>> {
        None
    }
    /// The folder's Tag chip pair. Outer `None` means the game has no
    /// Tag chip feature; inner `None` means it has one but no pair is
    /// currently set.
    fn tag_chip_indexes(&self, _folder_index: usize) -> Option<Option<[usize; 2]>> {
        None
    }
    fn chip(&self, folder_index: usize, chip_index: usize) -> Option<Chip>;
    fn pack_count(&self, id: usize, variant: usize) -> Option<usize> {
        let _ = id;
        let _ = variant;
        None
    }
}

pub trait ChipsViewMut: ChipsView {
    fn set_equipped_folder(&mut self, folder_index: usize) -> bool {
        let _ = folder_index;
        false
    }
    fn set_chip(&mut self, folder_index: usize, chip_index: usize, chip: Chip) -> bool;
    /// Empty a folder slot (so [`ChipsView::chip`] reads back `None`).
    /// Defaults to unsupported; games with editable folders override it.
    fn clear_chip(&mut self, folder_index: usize, chip_index: usize) -> bool {
        let _ = (folder_index, chip_index);
        false
    }
    fn set_tag_chip_indexes(&mut self, folder_index: usize, chip_indexes: Option<[usize; 2]>) -> bool {
        let _ = folder_index;
        let _ = chip_indexes;
        false
    }
    /// Set or clear the folder's Regular chip. `None` clears it (so
    /// [`ChipsView::regular_chip_index`] reads back `Some(None)`).
    fn set_regular_chip_index(&mut self, folder_index: usize, chip_index: Option<usize>) -> bool {
        let _ = folder_index;
        let _ = chip_index;
        false
    }
    fn set_pack_count(&mut self, id: usize, variant: usize, count: usize) -> bool {
        let _ = id;
        let _ = variant;
        let _ = count;
        false
    }
    fn rebuild_anticheat(&mut self);
}

#[derive(Clone, Debug, std::hash::Hash, Eq, PartialEq)]
pub struct PatchCard {
    pub id: usize,
    pub enabled: bool,
}

pub trait PatchCard56sView {
    fn count(&self) -> usize;
    fn patch_card(&self, slot: usize) -> Option<PatchCard>;
}

pub trait PatchCard56sViewMut: PatchCard56sView {
    fn set_count(&mut self, count: usize);
    fn set_patch_card(&mut self, slot: usize, patch_card: PatchCard) -> bool;
    fn rebuild_anticheat(&mut self);
}

/// The save's navi: which navi is equipped (a link navi when `navi() != 0`,
/// the player's own navi otherwise). Deliberately its own view, separate
/// from [`NavicustView`], so it can grow more navi-level fields without
/// being entangled with the navicust. When a link navi is equipped the
/// save has no editable navicust, so [`Save::view_navicust`] returns `None`.
pub trait NaviView {
    fn navi(&self) -> usize;

    /// The navi's base max HP — from HP Memories / leveling only, excluding
    /// NaviCust and Mod-Code HP bonuses. For the games without a link-navi
    /// roster (BN1–4) this is the player navi's HP.
    fn max_hp(&self, assets: &dyn crate::rom::Assets) -> u16;

    /// The navi's live MegaBuster levels and B-button power attack, or `None`
    /// for games that don't expose them. See [`NaviBusterStats`].
    fn buster_stats(&self, _assets: &dyn crate::rom::Assets) -> Option<NaviBusterStats> {
        None
    }

    /// The folder-construction limits for this navi — the class caps (navi/
    /// mega/giga/dark), the per-chip copy cap, and the Regular/Tag memory
    /// budgets. These depend on the equipped navi (its style, NaviCust, and
    /// Patch Cards all feed in), which is why they live on the navi view.
    fn folder_limits(&self, assets: &dyn crate::rom::Assets) -> crate::save::FolderLimits;
}

/// A navi's MegaBuster loadout, as the game's MegaBuster status screen shows it.
///
/// `attack`/`speed`/`charge` are the displayed levels (1–5). For the player's
/// own navi they fold in NaviCust programs and Patch Cards; a link navi reports
/// the fixed levels from its stats block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NaviBusterStats {
    /// MegaBuster Attack level (1–5).
    pub attack: u8,
    /// MegaBuster Rapid/Speed level (1–5).
    pub speed: u8,
    /// MegaBuster Charge level (1–5).
    pub charge: u8,
    /// B-button power attack: the charged-shot attack id, or 0 for the plain
    /// MegaBuster charge shot. Link navis carry a signature attack here.
    pub b_power_attack: u8,
}

pub trait NaviViewMut: NaviView {
    /// Set the equipped navi index. Returns `false` (no write) if `navi`
    /// is out of range for this game.
    fn set_navi(&mut self, navi: usize) -> bool;
}

#[derive(Clone, Debug, std::hash::Hash, Eq, PartialEq)]
pub struct NavicustPart {
    pub id: usize,
    pub col: u8,
    pub row: u8,
    pub rot: u8,
    pub compressed: bool,
}

pub trait NavicustView {
    fn count(&self) -> usize {
        25
    }
    /// The equipped style's id, for games whose navicust carries one
    /// (BN3). The id resolves to a display name via
    /// [`crate::rom::Assets::style_name`]; everything else about the
    /// style system is the game's own model.
    fn style(&self) -> Option<usize> {
        None
    }
    fn size(&self) -> [usize; 2];
    fn navicust_part(&self, i: usize) -> Option<NavicustPart>;
    fn materialized(&self) -> crate::navicust::MaterializedNavicust;
    fn navicust_color_bar(&self) -> Vec<Option<crate::rom::NavicustPartColor>>;
    /// Why the game's own rules don't let `part` in with the parts there, if
    /// they don't. That there is room for it is for the caller to see to.
    fn refuses(&self, _part: &NavicustPart, _assets: &dyn crate::rom::Assets) -> Option<NavicustRefusal> {
        None
    }
}

/// Why a game doesn't let a part into its NaviCust ([`NavicustView::refuses`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavicustRefusal {
    /// Only one part may be of a color that isn't the style's, and one is.
    OffColor,
    /// A program is compressed in all its copies at once, and the others
    /// don't fit as this one is.
    Copies,
}

pub trait NavicustViewMut: NavicustView {
    /// Write slot `i`. `None` empties the slot. Returns `false` (no
    /// write) if `i` is out of range or the part id is invalid.
    fn set_navicust_part(&mut self, i: usize, part: Option<NavicustPart>) -> bool;
    fn clear_materialized(&mut self);
    fn rebuild_materialized(&mut self, assets: &dyn crate::rom::Assets);
}

pub trait AutoBattleDataView {
    fn chip_use_count(&self, id: usize) -> Option<usize>;
    fn secondary_chip_use_count(&self, id: usize) -> Option<usize>;
    fn materialized(&self) -> crate::auto_battle_data::MaterializedAutoBattleData;
}

pub trait AutoBattleDataViewMut: AutoBattleDataView {
    fn set_chip_use_count(&mut self, id: usize, count: usize) -> bool;
    fn set_secondary_chip_use_count(&mut self, id: usize, count: usize) -> bool;
    fn clear_materialized(&mut self);
    fn rebuild_materialized(&mut self, assets: &dyn crate::rom::Assets);
}

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("invalid size: {0} bytes")]
    InvalidSize(usize),

    #[error("invalid game name: {0:02x?}")]
    InvalidGameName(Vec<u8>),

    #[error("invalid checksum: {actual:08x} not in {expected:08x?} (shift: {shift})")]
    ChecksumMismatch {
        expected: Vec<u32>,
        actual: u32,
        shift: usize,
    },

    #[error("invalid shift: {0}")]
    InvalidShift(usize),
}
