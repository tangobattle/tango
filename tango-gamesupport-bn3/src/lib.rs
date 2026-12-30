pub use tango_gamesupport_bn3_dataview as dataview;

pub mod pvp;

use std::sync::LazyLock;
use tango_gamesupport::{BackgroundRef, Error, Family, Game, LazyImage, Region, SaveTemplates, Volume};

const MATCH_TYPES: &[usize] = &[4, 1];
const BACKGROUND: BackgroundRef = BackgroundRef {
    volume: Volume::Vol1,
    tga: "07.tga",
};
/// Every cartridge in this family, as its ROM header names it.
///
/// A match needs both seats' engine support and a factory only
/// holds its own, so this is where the peer's gets resolved — the
/// one place that knows what this family's siblings are.
pub static FAMILY: &[tango_backend_mgba::Seat] = &[
    (b"A6BJ", 1, &pvp::PVP_A6BJ_01),
    (b"A3XJ", 1, &pvp::PVP_A3XJ_01),
    (b"A6BE", 0, &pvp::PVP_A6BE_00),
    (b"A3XE", 0, &pvp::PVP_A3XE_00),
];

static ENGINE_PVP_A6BJ_01: tango_backend_mgba::GbaBackend =
    tango_backend_mgba::GbaBackend::new(&pvp::PVP_A6BJ_01, FAMILY);
static ENGINE_PVP_A3XJ_01: tango_backend_mgba::GbaBackend =
    tango_backend_mgba::GbaBackend::new(&pvp::PVP_A3XJ_01, FAMILY);
static ENGINE_PVP_A6BE_00: tango_backend_mgba::GbaBackend =
    tango_backend_mgba::GbaBackend::new(&pvp::PVP_A6BE_00, FAMILY);
static ENGINE_PVP_A3XE_00: tango_backend_mgba::GbaBackend =
    tango_backend_mgba::GbaBackend::new(&pvp::PVP_A3XE_00, FAMILY);

static EXE3W_LOGO: LazyImage = LazyLock::new(|| image::load_from_memory(include_bytes!("logos/exe3-0.png")).unwrap());
static EXE3B_LOGO: LazyImage = LazyLock::new(|| image::load_from_memory(include_bytes!("logos/exe3-1.png")).unwrap());
static BN3W_LOGO: LazyImage = LazyLock::new(|| image::load_from_memory(include_bytes!("logos/bn3-0.png")).unwrap());
static BN3B_LOGO: LazyImage = LazyLock::new(|| image::load_from_memory(include_bytes!("logos/bn3-1.png")).unwrap());

macro_rules! bn3_save {
    ($file:expr, $variant:ident) => {
        LazyLock::new(|| {
            crate::dataview::save::Save::from_wram(
                include_bytes!($file),
                crate::dataview::save::GameInfo {
                    variant: crate::dataview::save::Variant::$variant,
                },
            )
            .unwrap()
        })
    };
}

// (One a version: any other style, in any element, is picked in the save
// editor.)
static WHITE_ANY: LazyLock<crate::dataview::save::Save> = bn3_save!("saves/white_any.raw", White);
static WHITE_T: SaveTemplates = LazyLock::new(|| {
    vec![(
        "",
        tango_gamesupport_common_dataview::wrap_save(Box::new(WHITE_ANY.clone())),
    )]
});

static BLUE_ANY: LazyLock<crate::dataview::save::Save> = bn3_save!("saves/blue_any.raw", Blue);
static BLUE_T: SaveTemplates = LazyLock::new(|| {
    vec![(
        "",
        tango_gamesupport_common_dataview::wrap_save(Box::new(BLUE_ANY.clone())),
    )]
});

fn parse_save(data: &[u8], variant: dataview::save::Variant) -> Result<tango_gamesupport::BoxedSave, Error> {
    let save = dataview::save::Save::new(data)?;
    if save.game_info() != &(dataview::save::GameInfo { variant }) {
        return Err(Error::IncompatibleSave);
    }
    Ok(tango_gamesupport_common_dataview::wrap_save(Box::new(save)))
}

pub static EXE3W: Game = Game {
    family: &EXE3_FAMILY,
    variant: 0,
    rom_code: b"A6BJ",
    revision: 0x01,
    crc32: 0xe48e6bc9,
    rom_size: 0x800000,
    region: Region::JP,
    parse_save_fn: |data| parse_save(data, dataview::save::Variant::White),
    load_rom_assets_fn: Some(|rom, wram, charset| {
        tango_gamesupport_common_dataview::wrap_assets(Box::new(dataview::rom::Assets::new(
            &dataview::rom::A6BJ_01,
            charset.unwrap_or(dataview::rom::JA_CHARSET),
            rom.to_vec(),
            wram.to_vec(),
        )))
    }),
    pvp: &ENGINE_PVP_A6BJ_01,
    save_templates: Some(&WHITE_T),
    logo_image: Some(&EXE3W_LOGO),
    background: Some(BACKGROUND),
};

pub static EXE3B: Game = Game {
    family: &EXE3_FAMILY,
    variant: 1,
    rom_code: b"A3XJ",
    revision: 0x01,
    crc32: 0xfd57493b,
    rom_size: 0x800000,
    region: Region::JP,
    parse_save_fn: |data| parse_save(data, dataview::save::Variant::Blue),
    load_rom_assets_fn: Some(|rom, wram, charset| {
        tango_gamesupport_common_dataview::wrap_assets(Box::new(dataview::rom::Assets::new(
            &dataview::rom::A3XJ_01,
            charset.unwrap_or(dataview::rom::JA_CHARSET),
            rom.to_vec(),
            wram.to_vec(),
        )))
    }),
    pvp: &ENGINE_PVP_A3XJ_01,
    save_templates: Some(&BLUE_T),
    logo_image: Some(&EXE3B_LOGO),
    background: Some(BACKGROUND),
};

pub static BN3W: Game = Game {
    family: &BN3_FAMILY,
    variant: 0,
    rom_code: b"A6BE",
    revision: 0x00,
    crc32: 0x0be4410a,
    rom_size: 0x800000,
    region: Region::US,
    parse_save_fn: |data| parse_save(data, dataview::save::Variant::White),
    load_rom_assets_fn: Some(|rom, wram, charset| {
        tango_gamesupport_common_dataview::wrap_assets(Box::new(dataview::rom::Assets::new(
            &dataview::rom::A6BE_00,
            charset.unwrap_or(dataview::rom::EN_CHARSET),
            rom.to_vec(),
            wram.to_vec(),
        )))
    }),
    pvp: &ENGINE_PVP_A6BE_00,
    save_templates: Some(&WHITE_T),
    logo_image: Some(&BN3W_LOGO),
    background: Some(BACKGROUND),
};

pub static BN3B: Game = Game {
    family: &BN3_FAMILY,
    variant: 1,
    rom_code: b"A3XE",
    revision: 0x00,
    crc32: 0xc0c780f9,
    rom_size: 0x800000,
    region: Region::US,
    parse_save_fn: |data| parse_save(data, dataview::save::Variant::Blue),
    load_rom_assets_fn: Some(|rom, wram, charset| {
        tango_gamesupport_common_dataview::wrap_assets(Box::new(dataview::rom::Assets::new(
            &dataview::rom::A3XE_00,
            charset.unwrap_or(dataview::rom::EN_CHARSET),
            rom.to_vec(),
            wram.to_vec(),
        )))
    }),
    pvp: &ENGINE_PVP_A3XE_00,
    save_templates: Some(&BLUE_T),
    logo_image: Some(&BN3B_LOGO),
    background: Some(BACKGROUND),
};

/// Expands to this crate's per-locale Fluent fragments for `$fam` (bare
/// keys; the family supplies the namespace).
macro_rules! family_translations {
    ($fam:literal) => {
        &[
            ("de-DE", include_str!(concat!("../locales/de-DE/", $fam, ".ftl"))),
            ("en-US", include_str!(concat!("../locales/en-US/", $fam, ".ftl"))),
            ("es-419", include_str!(concat!("../locales/es-419/", $fam, ".ftl"))),
            ("fr-FR", include_str!(concat!("../locales/fr-FR/", $fam, ".ftl"))),
            ("ja-JP", include_str!(concat!("../locales/ja-JP/", $fam, ".ftl"))),
            ("nl-NL", include_str!(concat!("../locales/nl-NL/", $fam, ".ftl"))),
            ("pt-BR", include_str!(concat!("../locales/pt-BR/", $fam, ".ftl"))),
            ("ru-RU", include_str!(concat!("../locales/ru-RU/", $fam, ".ftl"))),
            ("vi-VN", include_str!(concat!("../locales/vi-VN/", $fam, ".ftl"))),
            ("zh-CN", include_str!(concat!("../locales/zh-CN/", $fam, ".ftl"))),
            ("zh-TW", include_str!(concat!("../locales/zh-TW/", $fam, ".ftl"))),
        ]
    };
}

pub static EXE3_FAMILY: Family = Family {
    id: "exe3",
    games: &[&EXE3W, &EXE3B],
    match_types: MATCH_TYPES,
    players_colored_by_seat: false,
    translations: family_translations!("exe3"),
};

pub static BN3_FAMILY: Family = Family {
    id: "bn3",
    games: &[&BN3W, &BN3B],
    match_types: MATCH_TYPES,
    players_colored_by_seat: false,
    translations: family_translations!("bn3"),
};

/// Every game family this crate provides. The app aggregates the
/// `FAMILIES` of the enabled crates into its registry + localizer.
pub static FAMILIES: &[&Family] = &[&EXE3_FAMILY, &BN3_FAMILY];
