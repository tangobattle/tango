//! The folder: its chips, a row each (or, grouped, a row for each chip and
//! code), with the Regular chip and the Tag chips marked; how full it is and
//! how much of each limit it uses; and the folder as it is copied.

pub(crate) mod edit;

use crate::rows::{self, chip_line, chip_name, crop_icon};
use crate::{rules, BuildCount, BuildData, BuildLine};
use indexmap::IndexMap;
use std::collections::HashSet;
use tango_gamesupport_common_dataview::build::{BuildViolation, FolderUsage};
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_dataview::save::{Chip, FolderLimits};
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

pub(crate) fn show(data: &mut BuildData, lang: &LanguageIdentifier, model: &SaveModel, grouped: bool) {
    let mut left = lines(lang, model, grouped);
    let right = left.split_off(left.len().div_ceil(2));
    rows::lines(data, counts(lang, model), left, right);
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
    let bad: HashSet<usize> = rules::violations(model)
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
fn counts(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<BuildCount> {
    let (save, assets) = (model.save.as_ref(), model.assets.as_ref());
    let Some(view) = save.view_chips() else { return vec![] };
    let folder = view.equipped_folder_index();
    let size = view.folder_size();
    let filled = (0..size).filter(|slot| view.chip(folder, *slot).is_some()).count();
    let usage = FolderUsage::scan(save, assets, folder);
    let limits = limits(model);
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
