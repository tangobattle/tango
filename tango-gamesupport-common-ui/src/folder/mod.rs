//! The folder: its chips, a row each (or, grouped, a row for each chip and
//! code), with the Regular chip and the Tag chips marked; how full it is and
//! how much of each limit it uses; and the folder as it is copied.

pub mod cards;
pub mod edit;

use crate::rows::{self, chip_line, chip_name, crop_icon};
use crate::{rules, BuildData, BuildLine, ChipCell, ChipMark, FolderCount, FolderCountKind};
use indexmap::IndexMap;
use tango_gamesupport_common_dataview::build::{BuildViolation, FolderUsage};
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_dataview::save::{Chip, FolderLimits};
use unic_langid::LanguageIdentifier;

pub(crate) fn show(data: &mut BuildData, lang: &LanguageIdentifier, model: &SaveModel, grouped: bool) {
    let mut left = lines(lang, model, grouped);
    let right = left.split_off(left.len().div_ceil(2));
    rows::lines(data, vec![], left, right);
    let (regular, tags) = model.save.view_chips().map_or((None, None), |view| {
        let folder = view.equipped_folder_index();
        let regular = view.regular_chip_index(folder).flatten();
        (regular, view.tag_chip_indexes(folder).flatten())
    });
    let memories = memories(model, regular, tags.as_ref().map_or(&[], |tags| &tags[..]));
    data.folder_counts = rows::list([counts(model), memories].concat());
}

/// What the save's navi lets its folder hold.
pub(crate) fn limits(model: &SaveModel) -> FolderLimits {
    let navi = model.save.view_navi();
    navi.map(|n| n.folder_limits(&*model.assets)).unwrap_or_default()
}

/// A row of the folder: one chip, or with the grouping on all of one chip
/// and code.
#[derive(Default)]
struct FolderRow {
    chip: Option<Chip>,
    slots: Vec<usize>,
    regular: bool,
    tags: [bool; 2],
}

impl FolderRow {
    /// What its chips are marked, and the word for each.
    fn marks(&self) -> Vec<(ChipMark, &'static str)> {
        let marks = [
            (self.regular, ChipMark::Regular, "REG"),
            (self.tags[0], ChipMark::Tag1, "TAG1"),
            (self.tags[1], ChipMark::Tag2, "TAG2"),
        ];
        let on = marks.into_iter().filter(|(on, ..)| *on);
        on.map(|(_, mark, word)| (mark, word)).collect()
    }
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

fn lines(lang: &LanguageIdentifier, model: &SaveModel, grouped: bool) -> Vec<BuildLine> {
    let wrong: Vec<(usize, bool)> = rules::violations(model)
        .iter()
        .filter_map(|v| match v {
            BuildViolation::Chip { slot, kind, .. } => Some((*slot, kind.blocks())),
            _ => None,
        })
        .collect();
    folder_rows(model, grouped)
        .into_iter()
        .map(|row| {
            // (A row of more than one chip can have more than one mark: the rest are said before it.)
            let mut marks = row.marks().into_iter();
            let line = chip_line(lang, model, row.chip.as_ref().map(|c| c.id));
            BuildLine {
                chip: ChipCell {
                    mark: marks.next().map(|(mark, _)| mark).unwrap_or(ChipMark::None),
                    code: row.chip.as_ref().map(|c| c.code.to_string()).unwrap_or_default().into(),
                    flagged: wrong.iter().any(|(slot, blocks)| *blocks && row.slots.contains(slot)),
                    warned: wrong.iter().any(|(slot, _)| row.slots.contains(slot)),
                    ..line.chip
                },
                place: match grouped {
                    true => String::new(),
                    false => format!("{:02}", row.slots[0] + 1),
                }
                .into(),
                count: if grouped { row.slots.len() as i32 } else { 0 },
                note: marks.map(|(_, word)| word).collect::<Vec<_>>().join(" ").into(),
                ..line
            }
        })
        .collect()
}

/// What a folder holds of what it is limited in, if it is: more than
/// `limit` is too many.
fn count(kind: FolderCountKind, value: usize, limit: Option<usize>) -> Option<FolderCount> {
    limit.map(|limit| FolderCount {
        kind,
        value: value as i32,
        limit: limit as i32,
        over: value > limit,
    })
}

/// How full the folder is, and how much of each class's limit it uses.
fn counts(model: &SaveModel) -> Vec<FolderCount> {
    let (save, assets) = (model.save.as_ref(), model.assets.as_ref());
    let Some(view) = save.view_chips() else { return vec![] };
    let folder = view.equipped_folder_index();
    let size = view.folder_size();
    let filled = (0..size).filter(|slot| view.chip(folder, *slot).is_some()).count();
    let usage = FolderUsage::scan(save, assets, folder);
    let limits = limits(model);
    let full = FolderCount {
        kind: FolderCountKind::Chips,
        value: filled as i32,
        limit: size as i32,
        over: filled != size,
    };
    let classes = [
        Some(full),
        count(FolderCountKind::Navi, usage.navi, limits.navi_limit),
        count(FolderCountKind::Mega, usage.mega, limits.mega_limit),
        count(FolderCountKind::Giga, usage.giga, limits.giga_limit),
        count(FolderCountKind::Dark, usage.dark, limits.dark_limit),
    ];
    classes.into_iter().flatten().collect()
}

/// The memory the Regular chip and the Tag chips take, of what they may.
fn memories(model: &SaveModel, regular: Option<usize>, tags: &[usize]) -> Vec<FolderCount> {
    let Some(view) = model.save.view_chips() else {
        return vec![];
    };
    let folder = view.equipped_folder_index();
    let mb = |&slot: &usize| Some(model.assets.chip(view.chip(folder, slot)?.id)?.mb() as usize);
    let limits = limits(model);
    let (regular, tags) = (regular.iter().filter_map(mb).sum(), tags.iter().filter_map(mb).sum());
    let memories = [
        count(FolderCountKind::Regular, regular, limits.reg_memory.map(usize::from)),
        count(
            FolderCountKind::Tag,
            tags,
            limits.tag_memory.map(|limit| limit as usize),
        ),
    ];
    memories.into_iter().flatten().collect()
}

/// What is written beside a chip that is the Regular one or a Tag one, as
/// it is copied.
fn marks(row: &FolderRow) -> String {
    row.marks().into_iter().map(|(_, word)| format!("[{word}]")).collect()
}

pub(crate) fn text(lang: &LanguageIdentifier, model: &SaveModel, grouped: bool) -> String {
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
pub(crate) fn html(lang: &LanguageIdentifier, model: &SaveModel, grouped: bool) -> String {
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
    fn marks_are_in_the_order_they_are_copied_in() {
        let row = FolderRow {
            regular: true,
            tags: [false, true],
            ..Default::default()
        };
        assert_eq!(marks(&row), "[REG][TAG2]");
    }
}
