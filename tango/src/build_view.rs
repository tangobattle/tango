//! A save's build as the screen shows it, read only, and as it is copied:
//! the NaviCust, the folder, the patch cards and whatever else the game
//! has, each a tab.

use crate::i18n::{self, Script};
use crate::{fonts, navicust, t};
use indexmap::IndexMap;
use slint::{Image, ModelRc, VecModel};
use std::collections::HashSet;
use tango_gamesupport_bcc_dataview as bcc;
use tango_gamesupport_bn4_dataview as bn4;
use tango_gamesupport_bn5ds_dataview as bn5ds;
use tango_gamesupport_common_dataview::auto_battle_data::GroupedAutoBattleData;
use tango_gamesupport_common_dataview::build::{self, BuildViolation, FolderUsage};
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_dataview::rom::ChipClass;
use tango_gamesupport_common_dataview::save::Chip;
use tango_ui::{
    BuildCount, BuildData, BuildLine, BuildPage, BuildTab, CardEffect, CardRow, DeckCard, GridCell, GridPart, LineKind,
};
use unic_langid::LanguageIdentifier;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    Navicust,
    Folder,
    PatchCards,
    AutoBattleData,
    ProgramDeck,
    Party,
}

/// What each game's save and cartridge are beneath the shared views.
pub fn bn4_of(model: &SaveModel) -> Option<(&bn4::save::Save, &bn4::rom::Assets)> {
    Some((
        model.save.as_any().downcast_ref()?,
        model.assets.underlying_any().downcast_ref()?,
    ))
}

pub fn bcc_of(model: &SaveModel) -> Option<(&bcc::save::Save, &bcc::rom::Assets)> {
    Some((
        model.save.as_any().downcast_ref()?,
        model.assets.underlying_any().downcast_ref()?,
    ))
}

pub fn bn5ds_of(model: &SaveModel) -> Option<(&bn5ds::save::Save, &bn5ds::rom::Assets)> {
    Some((
        model.save.as_any().downcast_ref()?,
        model.assets.underlying_any().downcast_ref()?,
    ))
}

pub fn tabs(model: &SaveModel) -> Vec<Tab> {
    if bcc_of(model).is_some() {
        return vec![Tab::ProgramDeck];
    }
    let save = model.save.as_ref();
    [
        (Tab::Navicust, save.view_navicust().is_some()),
        (Tab::Folder, save.view_chips().is_some()),
        (Tab::Party, bn5ds_of(model).is_some()),
        (
            Tab::PatchCards,
            save.view_patch_card56s().is_some() || bn4_of(model).is_some(),
        ),
        (Tab::AutoBattleData, save.view_auto_battle_data().is_some()),
    ]
    .into_iter()
    .filter_map(|(tab, has)| has.then_some(tab))
    .collect()
}

fn title(lang: &LanguageIdentifier, tab: Tab) -> String {
    match tab {
        Tab::Navicust => t!(lang, "save-tab-navicust"),
        Tab::Folder => t!(lang, "save-tab-folder"),
        Tab::PatchCards => t!(lang, "save-tab-patch-cards"),
        Tab::AutoBattleData => t!(lang, "save-tab-auto-battle-data"),
        Tab::ProgramDeck => t!(lang, "save-tab-program-deck"),
        Tab::Party => t!(lang, "save-tab-party"),
    }
}

/// The tabs with something in them that breaks the game's rules.
pub fn broken(model: &SaveModel) -> HashSet<Tab> {
    let mut out: HashSet<Tab> = violations(model)
        .iter()
        .map(|v| match v {
            BuildViolation::FolderNotFull { .. } | BuildViolation::Chip { .. } => Tab::Folder,
            BuildViolation::PatchCard { .. } => Tab::PatchCards,
            BuildViolation::NavicustPart { .. } | BuildViolation::NavicustMaterializationMismatch => Tab::Navicust,
        })
        .collect();
    if bcc_of(model).is_some_and(|(save, assets)| !bcc::build::violations(save, assets).is_empty()) {
        out.insert(Tab::ProgramDeck);
    }
    if bn4_of(model).is_some_and(|(save, assets)| !bn4::build::patch_card4_violations(save, assets).is_empty()) {
        out.insert(Tab::PatchCards);
    }
    if bn5ds_of(model).is_some_and(|(save, assets)| !bn5ds::build::partycust_violations(save, assets).is_empty()) {
        out.insert(Tab::Party);
    }
    out
}

fn violations(model: &SaveModel) -> Vec<BuildViolation> {
    if model.save.uses_common_rules() {
        build::violations(model.save.as_ref(), model.assets.as_ref())
    } else {
        vec![]
    }
}

pub fn list<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows))
}

pub fn picture(image: &image::RgbaImage) -> Image {
    Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(
        image.as_raw(),
        image.width(),
        image.height(),
    ))
}

pub fn color([r, g, b, a]: [u8; 4]) -> slint::Color {
    slint::Color::from_argb_u8(a, r, g, b)
}

/// The script of what the game wrote: its region's, unless the patch says
/// it is in another language.
pub fn game_script(model: &SaveModel) -> Script {
    let patched = model.patch.as_ref().and_then(|p| p.rom_overrides.language.clone());
    i18n::script(&patched.unwrap_or_else(|| tango_library::game::region_to_language(model.game.region())))
}

/// Tab `tab` (an index into [`tabs`]) of a build, to show.
pub fn data(lang: &LanguageIdentifier, model: &SaveModel, tab: usize, grouped: bool) -> BuildData {
    let mut data = BuildData {
        columns: 7,
        rows: 7,
        ..Default::default()
    };
    let all = tabs(model);
    let broken = broken(model);
    let tab_rows = all.iter().map(|t| BuildTab {
        text: title(lang, *t).into(),
        bad: broken.contains(t),
    });
    data.tabs = list(tab_rows.collect());
    data.tab = tab as i32;
    data.face = fonts::family(game_script(model)).into();
    let tab = all.get(tab).copied();
    data.problems = list(
        tab.map(|tab| crate::violations::on_tab(lang, model, tab))
            .unwrap_or_default()
            .into_iter()
            .map(Into::into)
            .collect(),
    );
    data.can_copy = tab.is_some();
    data.can_copy_image = tab == Some(Tab::Navicust);
    data.can_group = tab == Some(Tab::Folder);
    data.grouped = grouped;
    let lines = |data: &mut BuildData, counts: Vec<BuildCount>, left: Vec<BuildLine>, right: Vec<BuildLine>| {
        data.counts = list(counts);
        data.left = list(left);
        data.right = list(right);
        data.page = BuildPage::Lines;
    };
    match tab {
        Some(Tab::Folder) => {
            let mut left = folder_lines(lang, model, grouped);
            let right = left.split_off(left.len().div_ceil(2));
            lines(&mut data, folder_counts(lang, model), left, right);
        }
        Some(Tab::AutoBattleData) => {
            let mut sections = auto_battle_data(lang, model);
            // (The two standard sections are as long as the rest together.)
            let rest = sections.split_off(sections.len().min(2));
            let lines_of = |sections: Vec<Section>| {
                let mut out = vec![];
                for section in sections {
                    out.push(heading(section.title));
                    out.extend(section.runs.into_iter().map(|(chip, count)| BuildLine {
                        place: format!("{count}×").into(),
                        ..chip_line(lang, model, chip)
                    }));
                }
                out
            };
            lines(&mut data, vec![], lines_of(sections), lines_of(rest));
        }
        Some(Tab::ProgramDeck) => {
            data.counts = list(program_deck(lang, model));
            data.deck = list(deck_cards(lang, model, None));
            data.page = BuildPage::Deck;
        }
        Some(Tab::Party) => lines(&mut data, vec![], party(lang, model, 0), party(lang, model, 1)),
        Some(Tab::PatchCards) => show_cards(&mut data, lang, model),
        Some(Tab::Navicust) => show_navicust(&mut data, lang, model),
        None => {
            data.counts = Default::default();
            data.empty = t!(lang, "save-empty").into();
            data.page = BuildPage::None;
        }
    }
    data
}

/// Nothing to show: no save is chosen, or it can't be read.
pub fn nothing(lang: &LanguageIdentifier) -> BuildData {
    BuildData {
        empty: t!(lang, "save-empty").into(),
        page: BuildPage::None,
        ..Default::default()
    }
}

fn heading(text: String) -> BuildLine {
    BuildLine {
        title: true,
        name: text.into(),
        ..Default::default()
    }
}

/// A chip's line: its icon, its name, the color of its class.
pub fn chip_line(lang: &LanguageIdentifier, model: &SaveModel, id: Option<usize>) -> BuildLine {
    let Some(id) = id else {
        return BuildLine {
            name: "—".into(),
            off: true,
            ..Default::default()
        };
    };
    let info = model.assets.chip(id);
    let kind = match &info {
        Some(info) if info.dark() => LineKind::Dark,
        Some(info) => match info.class() {
            ChipClass::Mega => LineKind::Mega,
            ChipClass::Giga => LineKind::Giga,
            _ => LineKind::Plain,
        },
        None => LineKind::Plain,
    };
    BuildLine {
        icon: info.as_ref().map(|i| picture(&crop_icon(i.icon()))).unwrap_or_default(),
        name: chip_name(lang, model, id).into(),
        kind,
        ..Default::default()
    }
}

/// A chip's icon without the frame around it.
fn crop_icon(icon: image::RgbaImage) -> image::RgbaImage {
    if icon.width() >= 15 && icon.height() >= 15 {
        image::imageops::crop_imm(&icon, 1, 1, 14, 14).to_image()
    } else {
        icon
    }
}

/// A navi's emblem without the empty edge it has.
pub fn crop_emblem(emblem: image::RgbaImage) -> image::RgbaImage {
    image::imageops::crop_imm(&emblem, 1, 0, 15, 15).to_image()
}

pub fn chip_name(lang: &LanguageIdentifier, model: &SaveModel, id: usize) -> String {
    let name = model.assets.chip(id).and_then(|info| info.name());
    name.unwrap_or_else(|| t!(lang, "build-chip-unknown", id = id as i64))
}

// ---- The folder ----

/// A row of the folder: one chip, or with the grouping on all of one chip
/// and code.
#[derive(Default)]
struct FolderRow {
    chip: Option<Chip>,
    slots: Vec<usize>,
    regular: bool,
    tags: [bool; 2],
}

fn folder_rows(model: &SaveModel, grouped: bool) -> Vec<FolderRow> {
    let Some(view) = model.save.view_chips() else {
        return vec![];
    };
    let folder = view.equipped_folder_index();
    let regular = view.regular_chip_index(folder).flatten();
    let tags = view.tag_chip_indexes(folder).flatten();
    let mut rows: IndexMap<(Option<Chip>, usize), FolderRow> = IndexMap::new();
    for slot in 0..view.folder_size() {
        let chip = view.chip(folder, slot);
        let row = rows.entry((chip.clone(), if grouped { 0 } else { slot })).or_default();
        row.chip = chip;
        row.slots.push(slot);
        row.regular |= regular == Some(slot);
        for (held, tag) in row.tags.iter_mut().zip(tags.into_iter().flatten()) {
            *held |= tag == slot;
        }
    }
    rows.into_values().collect()
}

fn folder_lines(lang: &LanguageIdentifier, model: &SaveModel, grouped: bool) -> Vec<BuildLine> {
    let bad: HashSet<usize> = violations(model)
        .iter()
        .filter_map(|v| match v {
            BuildViolation::Chip { slot, .. } => Some(*slot),
            _ => None,
        })
        .collect();
    folder_rows(model, grouped)
        .into_iter()
        .map(|row| BuildLine {
            place: if grouped {
                format!("{}×", row.slots.len())
            } else {
                format!("{:02}", row.slots[0] + 1)
            }
            .into(),
            regular: row.regular,
            tag: row.tags.contains(&true),
            code: row.chip.as_ref().map(|c| c.code.to_string()).unwrap_or_default().into(),
            bad: row.slots.iter().any(|slot| bad.contains(slot)),
            ..chip_line(lang, model, row.chip.map(|c| c.id))
        })
        .collect()
}

/// How full the folder is, and how much of each limit it uses.
fn folder_counts(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<BuildCount> {
    let (save, assets) = (model.save.as_ref(), model.assets.as_ref());
    let Some(view) = save.view_chips() else { return vec![] };
    let folder = view.equipped_folder_index();
    let size = view.folder_size();
    let filled = (0..size).filter(|slot| view.chip(folder, *slot).is_some()).count();
    let usage = FolderUsage::scan(save, assets, folder);
    let limits = save.view_navi().map(|n| n.folder_limits(assets)).unwrap_or_default();
    let mut out = vec![BuildCount {
        text: t!(lang, "folder-edit-count", count = filled as i64, limit = size as i64).into(),
        over: filled < size,
    }];
    let mut class = |limit: Option<usize>, used: usize, text: &dyn Fn(i64, i64) -> String| {
        out.extend(limit.map(|limit| BuildCount {
            text: text(used as i64, limit as i64).into(),
            over: used > limit,
        }));
    };
    class(limits.navi_limit, usage.navi, &|used, limit| {
        t!(lang, "folder-edit-navi", used = used, limit = limit)
    });
    class(limits.mega_limit, usage.mega, &|used, limit| {
        t!(lang, "folder-edit-mega", used = used, limit = limit)
    });
    class(limits.giga_limit, usage.giga, &|used, limit| {
        t!(lang, "folder-edit-giga", used = used, limit = limit)
    });
    class(limits.dark_limit, usage.dark, &|used, limit| {
        t!(lang, "folder-edit-dark", used = used, limit = limit)
    });
    let mb = |slot: usize| {
        let chip = view.chip(folder, slot)?;
        Some(assets.chip(chip.id)?.mb() as u32)
    };
    if let Some(limit) = limits.reg_memory.map(u32::from) {
        let used = view.regular_chip_index(folder).flatten().and_then(mb).unwrap_or(0);
        out.push(BuildCount {
            text: t!(lang, "folder-edit-reg-memory", mb = format!("{used} / {limit}")).into(),
            over: used > limit,
        });
    }
    if let Some(limit) = limits.tag_memory {
        let tags = view.tag_chip_indexes(folder).flatten().into_iter().flatten();
        let used: u32 = tags.filter_map(mb).sum();
        out.push(BuildCount {
            text: t!(lang, "folder-edit-tag-memory", mb = format!("{used} / {limit}")).into(),
            over: used > limit,
        });
    }
    out
}

/// What is written beside a chip that is the Regular one or a Tag one, as
/// it is copied.
fn marks(row: &FolderRow) -> String {
    let marks = [(row.regular, "[REG]"), (row.tags[0], "[TAG1]"), (row.tags[1], "[TAG2]")];
    marks.into_iter().filter_map(|(on, mark)| on.then_some(mark)).collect()
}

fn folder_text(lang: &LanguageIdentifier, model: &SaveModel, grouped: bool) -> String {
    let mut out = String::new();
    for row in folder_rows(model, grouped) {
        let mut cells = vec![];
        if grouped {
            cells.push(row.slots.len().to_string());
        }
        match &row.chip {
            Some(chip) => {
                cells.push(chip_name(lang, model, chip.id));
                cells.push(chip.code.to_string());
                cells.extend(Some(marks(&row)).filter(|m| !m.is_empty()));
            }
            None => cells.push("---".to_string()),
        }
        out.push_str(&cells.join("\t"));
        out.push('\n');
    }
    out
}

/// The folder as a table with the chips' icons in it, for what pastes rich
/// text.
fn folder_html(lang: &LanguageIdentifier, model: &SaveModel, grouped: bool) -> String {
    let mut icons = std::collections::HashMap::new();
    let mut out = String::from("<table><tbody>");
    for row in folder_rows(model, grouped) {
        out.push_str("<tr>");
        let mut cell = |html: &str| {
            out.push_str("<td>");
            out.push_str(html);
            out.push_str("</td>");
        };
        if grouped {
            cell(&row.slots.len().to_string());
        }
        match &row.chip {
            Some(chip) => {
                let icon = icons.entry(chip.id).or_insert_with(|| icon_html(model, chip.id));
                cell(&format!("{icon}{}", escape(&chip_name(lang, model, chip.id))));
                cell(&escape(&chip.code.to_string()));
                cell(&marks(&row));
            }
            None => cell("---"),
        }
        out.push_str("</tr>");
    }
    out.push_str("</tbody></table>");
    out
}

/// A chip's icon, the picture itself in the markup: what is pasted needs
/// no file.
fn icon_html(model: &SaveModel, id: usize) -> String {
    use base64::Engine as _;
    let png = || {
        let mut png = std::io::Cursor::new(vec![]);
        let icon = crop_icon(model.assets.chip(id)?.icon());
        icon.write_to(&mut png, image::ImageFormat::Png).ok()?;
        Some(base64::engine::general_purpose::STANDARD.encode(png.into_inner()))
    };
    png()
        .map(|png| format!(r#"<img alt="" width="14" height="14" src="data:image/png;base64,{png}"> "#))
        .unwrap_or_default()
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

// ---- The NaviCust ----

/// The NaviCust's squares, as the view draws them.
pub fn grid_cells(grid: &navicust::Grid) -> Vec<GridCell> {
    let cells = (0..grid.rows).flat_map(|row| (0..grid.columns).map(move |column| (column, row)));
    let cells = cells.map(|(column, row)| {
        let cell = grid.cell(column, row);
        let [top, left, bottom, right] = cell.ends;
        let (fill, line, solid) = cell.part.unwrap_or_default();
        GridCell {
            hidden: cell.hidden,
            outside: cell.outside,
            filled: cell.part.is_some(),
            plus: !solid,
            color: color(fill),
            shade: color(line),
            top,
            left,
            bottom,
            right,
            corner: cell.corner,
        }
    });
    cells.collect()
}

fn show_navicust(data: &mut BuildData, lang: &LanguageIdentifier, model: &SaveModel) {
    let Some((grid, view)) = navicust::Grid::of(model).zip(model.save.view_navicust()) else {
        return;
    };
    let parts = (0..view.count()).filter_map(|i| {
        let part = view.navicust_part(i)?;
        let info = model.assets.navicust_part(part.id)?;
        Some(GridPart {
            color: info.color().map(|c| color(navicust::colors(&c).0)).unwrap_or_default(),
            plus: !info.is_solid(),
            name: info
                .name()
                .unwrap_or_else(|| t!(lang, "build-navicust-part-unknown", id = part.id as i64))
                .into(),
            text: one_line(&info.description().unwrap_or_default()).into(),
        })
    });
    // (Four colors are a NaviCust's own; there is a place for each.)
    let mut bar: Vec<slint::Color> = grid.bar.iter().flatten().map(|c| color(*c)).collect();
    bar.resize(bar.len().max(4), color([0x20, 0x20, 0x20, 0xff]));
    data.counts = Default::default();
    data.columns = grid.columns as i32;
    data.rows = grid.rows as i32;
    data.command_line = grid.command_line as i32;
    data.cells = list(grid_cells(&grid));
    data.parts = list(parts.collect());
    data.bar = list(bar);
    data.style_name = grid.style.clone().unwrap_or_default().into();
    data.page = BuildPage::Navicust;
}

/// What the game breaks into the lines of its own box, on one.
pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn navicust_text(lang: &LanguageIdentifier, model: &SaveModel) -> String {
    let Some(view) = model.save.view_navicust() else {
        return String::new();
    };
    let mut out = String::new();
    if let Some(style) = view.style().and_then(|id| model.assets.style_name(id)) {
        out.push_str(&style);
        out.push('\n');
    }
    let (mut solid, mut plus) = (vec![], vec![]);
    for part in (0..view.count()).filter_map(|i| view.navicust_part(i)) {
        let Some(info) = model.assets.navicust_part(part.id) else {
            continue;
        };
        let name = info
            .name()
            .unwrap_or_else(|| t!(lang, "build-navicust-part-unknown", id = part.id as i64));
        if info.is_solid() { &mut solid } else { &mut plus }.push(name);
    }
    for i in 0..solid.len().max(plus.len()) {
        let of = |names: &[String]| names.get(i).cloned().unwrap_or_default();
        out.push_str(&format!("{}\t{}\n", of(&solid), of(&plus)));
    }
    out
}

// ---- Patch cards ----

pub const CARD4_SLOTS: [&str; 6] = ["0A", "0B", "0C", "0D", "0E", "0F"];

fn show_cards(data: &mut BuildData, lang: &LanguageIdentifier, model: &SaveModel) {
    let mut cards = match bn4_of(model) {
        Some((save, assets)) => cards4(lang, save, assets),
        None => cards56(lang, model),
    };
    let mut y = 0.0;
    for card in &mut cards {
        let effects = slint::Model::row_count(&card.parameters).max(slint::Model::row_count(&card.abilities));
        card.y = y;
        card.height = 12.0 + 18.0 * effects.max(1) as f32;
        y += card.height;
    }
    let total = build::patch_card56_total_mb(model.save.as_ref(), model.assets.as_ref());
    let counts = total.map(|used| BuildCount {
        text: t!(
            lang,
            "patch-card-edit-mb",
            mb = used as i64,
            limit = build::MAX_PATCH_CARD56_MB as i64
        )
        .into(),
        over: used > build::MAX_PATCH_CARD56_MB,
    });
    data.counts = list(counts.into_iter().collect());
    data.cards_height = y;
    data.empty = t!(lang, "patch-card4-none").into();
    data.page = if cards.is_empty() {
        BuildPage::None
    } else {
        BuildPage::Cards
    };
    data.cards = list(cards);
}

/// BN5's and BN6's: a list, in order, of cards with their parts.
fn cards56(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<CardRow> {
    let Some(view) = model.save.view_patch_card56s() else {
        return vec![];
    };
    let over = build::patch_card56_overflow_slots(model.save.as_ref(), model.assets.as_ref());
    (0..view.count())
        .filter_map(|slot| Some((slot, view.patch_card(slot)?)))
        .map(|(slot, card)| {
            let info = model.assets.patch_card56(card.id);
            let effects = info.as_ref().map(|i| i.effects()).unwrap_or_default();
            let of = |abilities: bool| {
                let effects = effects.iter().filter(|e| e.is_ability == abilities);
                list(
                    effects
                        .map(|e| CardEffect {
                            text: e.name.clone().unwrap_or_else(|| "???".into()).into(),
                            bad: e.is_debuff,
                        })
                        .collect(),
                )
            };
            CardRow {
                place: format!("{:02}", slot + 1).into(),
                name: info
                    .as_ref()
                    .and_then(|i| i.name())
                    .unwrap_or_else(|| t!(lang, "build-patch-card-unknown", id = card.id as i64))
                    .into(),
                mb: format!("{}MB", info.as_ref().map(|i| i.mb()).unwrap_or(0)).into(),
                parameters: of(false),
                abilities: of(true),
                off: !card.enabled,
                over: over.contains(&slot),
                ..Default::default()
            }
        })
        .collect()
}

/// BN4's: one for each of six slots.
fn cards4(lang: &LanguageIdentifier, save: &bn4::save::Save, assets: &bn4::rom::Assets) -> Vec<CardRow> {
    let bad: HashSet<usize> = bn4::build::patch_card4_violations(save, assets)
        .into_iter()
        .map(|v| v.slot)
        .collect();
    CARD4_SLOTS
        .iter()
        .enumerate()
        .map(|(slot, label)| {
            let card = save.view_patch_card4s().patch_card(slot);
            CardRow {
                place: (*label).into(),
                name: match &card {
                    Some(card) => card4_name(assets, card.id).into(),
                    None => t!(lang, "patch-card4-none").into(),
                },
                off: !card.is_some_and(|c| c.enabled),
                over: bad.contains(&slot),
                ..Default::default()
            }
        })
        .collect()
}

pub fn card4_name(assets: &bn4::rom::Assets, id: usize) -> String {
    let name = assets.patch_card4(id).map(|i| i.name).filter(|n| !n.is_empty());
    name.map_or_else(|| format!("#{id}"), str::to_string)
}

fn cards_text(model: &SaveModel) -> String {
    let mut out = String::new();
    if let Some((save, assets)) = bn4_of(model) {
        for (slot, label) in CARD4_SLOTS.iter().enumerate() {
            let card = save.view_patch_card4s().patch_card(slot);
            if let Some(card) = card.filter(|c| c.enabled) {
                out.push_str(&format!("{label}\t{}\n", card4_name(assets, card.id)));
            }
        }
        return out;
    }
    let Some(view) = model.save.view_patch_card56s() else {
        return out;
    };
    for card in (0..view.count())
        .filter_map(|i| view.patch_card(i))
        .filter(|c| c.enabled)
    {
        let info = model.assets.patch_card56(card.id);
        let name = info.as_ref().and_then(|i| i.name());
        let name = name.unwrap_or_else(|| format!("#{}", card.id));
        out.push_str(&format!("{name}\t{}MB\n", info.as_ref().map(|i| i.mb()).unwrap_or(0)));
    }
    out
}

// ---- Auto Battle Data ----

/// A part of the deck: runs of one chip (or of nothing), each with how
/// many places it takes.
pub struct Section {
    pub title: String,
    pub runs: Vec<(Option<usize>, usize)>,
}

pub fn auto_battle_data(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<Section> {
    let Some(view) = model.save.view_auto_battle_data() else {
        return vec![];
    };
    let deck = GroupedAutoBattleData::materialize(view.as_ref(), model.assets.as_ref());
    let section = |title: String, runs| Section { title, runs };
    vec![
        section(
            t!(lang, "auto-battle-data-secondary-standard-chips"),
            deck.secondary_standard_chips,
        ),
        section(t!(lang, "auto-battle-data-standard-chips"), deck.standard_chips),
        section(t!(lang, "auto-battle-data-mega-chips"), deck.mega_chips),
        section(t!(lang, "auto-battle-data-giga-chip"), deck.giga_chip),
        section(t!(lang, "auto-battle-data-combos"), deck.combos),
        section(t!(lang, "auto-battle-data-program-advance"), deck.program_advance),
    ]
}

fn auto_battle_data_text(lang: &LanguageIdentifier, model: &SaveModel) -> String {
    let mut out = String::new();
    for section in auto_battle_data(lang, model) {
        out.push_str(&format!("[{}]\n", section.title));
        for (chip, count) in section.runs {
            let name = chip.map_or_else(|| "---".to_string(), |id| chip_name(lang, model, id));
            out.push_str(&format!("{count}\t{name}\n"));
        }
        out.push('\n');
    }
    out
}

// ---- Battle Chip Challenge's program deck ----

/// The triggers' slots, after the nine of the wired run.
pub const R_SLOT: usize = 9;

pub struct Deck {
    pub navi: Option<(usize, u16)>,
    /// Each slot's chip and what it costs.
    pub chips: Vec<Option<(usize, u16)>>,
    pub capacity: Option<u32>,
    pub slot_in: u32,
}

impl Deck {
    pub fn of(model: &SaveModel) -> Option<Deck> {
        let (save, assets) = bcc_of(model)?;
        let view = model.save.view_chips()?;
        let deck = view.equipped_folder_index();
        let chip = |slot| {
            let chip = view.chip(deck, slot)?;
            Some((chip.id, assets.chip_info(chip.id).map(|i| i.mb()).unwrap_or(0)))
        };
        let navi = chip(bcc::save::NAVI_SLOT);
        Some(Deck {
            navi,
            chips: (0..bcc::save::DECK_SLOTS).map(chip).collect(),
            capacity: navi.map(|(_, mb)| mb as u32 + save.mb_capacity_bonus(deck) as u32),
            slot_in: save.slot_in_max(deck),
        })
    }

    pub fn used(&self) -> u32 {
        self.chips[..R_SLOT].iter().flatten().map(|(_, mb)| *mb as u32).sum()
    }

    pub fn label(slot: usize) -> String {
        match slot {
            R_SLOT => "R".to_string(),
            slot if slot > R_SLOT => "L".to_string(),
            slot => (slot + 1).to_string(),
        }
    }
}

/// The deck's MB: what the run uses of what the navi allows, and what R
/// and L may each cost.
pub fn program_deck(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<BuildCount> {
    let Some(deck) = Deck::of(model) else {
        return vec![];
    };
    let used = deck.used();
    vec![
        BuildCount {
            text: match deck.capacity {
                Some(capacity) => t!(lang, "deck-mb", used = used as i64, capacity = capacity as i64),
                None => t!(lang, "deck-mb-uncapped", used = used as i64),
            }
            .into(),
            over: deck.capacity.is_some_and(|capacity| used > capacity),
        },
        BuildCount {
            text: t!(lang, "deck-slot-in", max = deck.slot_in as i64).into(),
            over: false,
        },
    ]
}

/// The deck's cards, for its board: the navi's, then the slots'. `picked`
/// is the slot being replaced.
pub fn deck_cards(lang: &LanguageIdentifier, model: &SaveModel, picked: Option<usize>) -> Vec<DeckCard> {
    let (Some((save, assets)), Some(deck)) = (bcc_of(model), Deck::of(model)) else {
        return vec![];
    };
    let bad: HashSet<usize> = bcc::build::violations(save, assets)
        .into_iter()
        .map(|v| match v {
            bcc::build::DeckViolation::MissingNavi => bcc::save::NAVI_SLOT,
            bcc::build::DeckViolation::Chip { slot, .. } => slot,
        })
        .collect();
    let slots = std::iter::once((bcc::save::NAVI_SLOT, deck.navi)).chain(deck.chips.iter().copied().enumerate());
    slots
        .map(|(slot, chip)| {
            let line = chip_line(lang, model, chip.map(|(id, _)| id));
            DeckCard {
                icon: line.icon,
                name: line.name,
                mb: chip.map(|(_, mb)| format!("{mb}MB")).unwrap_or_default().into(),
                kind: line.kind,
                empty: chip.is_none(),
                bad: bad.contains(&slot),
                picked: picked == Some(slot),
            }
        })
        .collect()
}

fn program_deck_text(lang: &LanguageIdentifier, model: &SaveModel) -> String {
    let Some(deck) = Deck::of(model) else {
        return String::new();
    };
    let mut out = String::new();
    if let Some((id, _)) = deck.navi {
        out.push_str(&format!("Navi\t{}\n", chip_name(lang, model, id)));
    }
    for (slot, chip) in deck.chips.iter().enumerate() {
        if let Some((id, mb)) = chip {
            out.push_str(&format!(
                "{}\t{}\t{mb}MB\n",
                Deck::label(slot),
                chip_name(lang, model, *id)
            ));
        }
    }
    match deck.capacity {
        Some(capacity) => out.push_str(&format!("\t\t{}/{capacity}MB\n", deck.used())),
        None => out.push_str(&format!("\t\t{}MB\n", deck.used())),
    }
    out.push_str(&format!("Slot-in\t\t{}MB\n", deck.slot_in));
    out
}

// ---- Double Team DS's party ----

pub fn navi_name(model: &SaveModel, navi: usize) -> String {
    let name = model.assets.navi(navi).and_then(|n| n.name());
    name.unwrap_or_else(|| format!("#{navi}"))
}

/// The party's `slot`: who it fields, and what they carry.
fn party(lang: &LanguageIdentifier, model: &SaveModel, slot: usize) -> Vec<BuildLine> {
    let Some((save, assets)) = bn5ds_of(model) else {
        return vec![];
    };
    let view = save.view_party();
    let Some(navi) = view.navi(slot) else {
        return vec![heading(t!(lang, "bn5ds-team-none"))];
    };
    let emblem = model.assets.navi(navi).map(|n| picture(&crop_emblem(n.emblem())));
    let stat = |label: String, value: u32| format!("{label} {value}");
    let stats = [
        stat(t!(lang, "navi-base-hp"), save.navi_hp(navi) as u32),
        stat(
            t!(lang, "navi-buster-attack"),
            save.partycust_bonus(navi).attack as u32 + 1,
        ),
        stat(
            t!(lang, "bn5ds-chip-attack"),
            save.navi_chip_attack(navi, assets) as u32,
        ),
    ];
    let mut lines = vec![
        BuildLine {
            icon: emblem.unwrap_or_default(),
            name: navi_name(model, navi).into(),
            note: stats.join("   ").into(),
            ..Default::default()
        },
        BuildLine {
            title: true,
            name: format!("{} / {}", view.cost(slot, assets), view.capacity(slot, assets)).into(),
            bad: view.cost(slot, assets) > view.capacity(slot, assets),
            ..Default::default()
        },
    ];
    let programs = view.programs(slot, assets);
    if programs.is_empty() {
        lines.push(BuildLine {
            name: t!(lang, "bn5ds-partycust-empty").into(),
            off: true,
            ..Default::default()
        });
    }
    lines.extend(programs.iter().enumerate().map(|(i, index)| {
        let program = assets.party_program(*index);
        BuildLine {
            place: (i + 1).to_string().into(),
            name: program_name(assets, *index).into(),
            note: program.map(|p| p.cost().to_string()).unwrap_or_default().into(),
            ..Default::default()
        }
    }));
    lines
}

fn program_name(assets: &bn5ds::rom::Assets, index: usize) -> String {
    let name = assets.party_program(index).and_then(|p| p.name());
    name.unwrap_or_else(|| format!("#{index}"))
}

fn party_text(model: &SaveModel) -> String {
    let Some((save, assets)) = bn5ds_of(model) else {
        return String::new();
    };
    let view = save.view_party();
    let lines = (0..bn5ds::save::NUM_TEAM_SLOTS).filter_map(|slot| {
        let navi = view.navi(slot)?;
        let programs = view.programs(slot, assets);
        let programs: Vec<String> = programs.iter().map(|i| program_name(assets, *i)).collect();
        Some(format!(
            "{}\t{}\t{}\t{}",
            navi_name(model, navi),
            save.navi_hp(navi),
            save.partycust_bonus(navi).attack + 1,
            programs.join(", ")
        ))
    });
    lines.collect::<Vec<_>>().join("\n")
}

// ---- Copying ----

/// What a tab is as text, and as rich text where it has that.
pub fn copied_text(
    lang: &LanguageIdentifier,
    model: &SaveModel,
    tab: usize,
    grouped: bool,
) -> Option<(String, Option<String>)> {
    Some(match tabs(model).get(tab)? {
        Tab::Navicust => (navicust_text(lang, model), None),
        Tab::Folder => (
            folder_text(lang, model, grouped),
            Some(folder_html(lang, model, grouped)),
        ),
        Tab::PatchCards => (cards_text(model), None),
        Tab::AutoBattleData => (auto_battle_data_text(lang, model), None),
        Tab::ProgramDeck => (program_deck_text(lang, model), None),
        Tab::Party => (party_text(model), None),
    })
}

/// A tab's picture: the NaviCust's, the one tab that has one.
pub fn copied_image(model: &SaveModel, tab: usize) -> Option<image::RgbaImage> {
    match tabs(model).get(tab)? {
        Tab::Navicust => navicust::Grid::of(model)?.picture(game_script(model)),
        _ => None,
    }
}

// ---- Who it is ----

/// The navi a save plays, for the line under its name.
#[derive(Default)]
pub struct Identity {
    pub name: String,
    pub emblem: Image,
    pub stats: Vec<(String, String)>,
}

pub fn identity(lang: &LanguageIdentifier, model: &SaveModel) -> Identity {
    let mut out = Identity::default();
    let assets = model.assets.as_ref();
    let Some(view) = model.save.view_navi() else { return out };
    // (Double Team DS's is always MegaMan: what it says is who he is
    // crossed with.)
    let navi = if bn5ds_of(model).is_some() { 0 } else { view.navi() };
    if let Some(navi) = assets.navi(navi) {
        out.name = navi.name().unwrap_or_default();
        out.emblem = picture(&crop_emblem(navi.emblem()));
    }
    if let Some((save, cart)) = bn5ds_of(model) {
        out.name = cart.cross_name(save.cross()).unwrap_or(out.name);
        out.stats
            .extend(cart.leader_name(save.team()).map(|n| (t!(lang, "bn5ds-leader"), n)));
    }
    let hp = view.max_hp(assets);
    if hp > 0 {
        out.stats.push((t!(lang, "navi-base-hp"), hp.to_string()));
    }
    if let Some(buster) = view.buster_stats(assets) {
        out.stats.extend([
            (t!(lang, "navi-buster-attack"), buster.attack.to_string()),
            (t!(lang, "navi-buster-rapid"), buster.speed.to_string()),
            (t!(lang, "navi-buster-charge"), buster.charge.to_string()),
        ]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup_in_a_name_is_text() {
        assert_eq!(
            escape(r#"A&B <C> "D" 'E'"#),
            "A&amp;B &lt;C&gt; &quot;D&quot; &#39;E&#39;"
        );
    }

    #[test]
    fn a_description_is_on_one_line() {
        assert_eq!(one_line("Attack\n+1  up"), "Attack +1 up");
    }

    #[test]
    fn marks_are_in_the_order_they_are_copied_in() {
        let row = FolderRow {
            regular: true,
            tags: [false, true],
            ..Default::default()
        };
        assert_eq!(marks(&row), "[REG][TAG2]");
    }
}
