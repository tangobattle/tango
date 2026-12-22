//! The NaviCust: its board, square by square, with the parts placed on it
//! and the color bar above; the parts, listed; and the picture of it that
//! "Copy as image" puts on the clipboard.

pub(crate) mod edit;
mod picture;

use crate::rows::{color, list, one_line};
use crate::{BuildData, BuildPage, GridCell, GridPart};
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_dataview::rom::NavicustPartColor;
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

pub(crate) type Rgba = [u8; 4];

/// A part's color, and the darker one its plus lines and the color bar
/// are in.
pub(crate) fn colors(color: &NavicustPartColor) -> (Rgba, Rgba) {
    match color {
        NavicustPartColor::Red => ([0xde, 0x10, 0x00, 0xff], [0xbd, 0x00, 0x00, 0xff]),
        NavicustPartColor::Pink => ([0xde, 0x8c, 0xc6, 0xff], [0xbd, 0x6b, 0xa5, 0xff]),
        NavicustPartColor::Yellow => ([0xde, 0xde, 0x00, 0xff], [0xbd, 0xbd, 0x00, 0xff]),
        NavicustPartColor::Green => ([0x18, 0xc6, 0x00, 0xff], [0x00, 0xa5, 0x00, 0xff]),
        NavicustPartColor::Blue => ([0x29, 0x84, 0xde, 0xff], [0x08, 0x60, 0xb8, 0xff]),
        NavicustPartColor::White => ([0xde, 0xde, 0xde, 0xff], [0xbd, 0xbd, 0xbd, 0xff]),
        NavicustPartColor::Orange => ([0xde, 0x7b, 0x00, 0xff], [0xbd, 0x5a, 0x00, 0xff]),
        NavicustPartColor::Purple => ([0x94, 0x00, 0xce, 0xff], [0x73, 0x00, 0xad, 0xff]),
        NavicustPartColor::Gray => ([0x84, 0x84, 0x84, 0xff], [0x63, 0x63, 0x63, 0xff]),
    }
}

#[derive(Clone, Copy)]
struct Style {
    fill: Rgba,
    line: Rgba,
    solid: bool,
}

/// One square, by what is in it and where that ends.
#[derive(Clone, Copy)]
pub(crate) struct Cell {
    /// Outside the board's cut corners.
    pub hidden: bool,
    /// In the ring around the board.
    pub outside: bool,
    /// The part in it: its colors, and whether it is a solid one.
    pub part: Option<(Rgba, Rgba, bool)>,
    /// Whether the part ends at each side: top, left, bottom, right.
    pub ends: [bool; 4],
    /// Whether the four squares that meet at its lower right corner are all
    /// its part's.
    pub corner: bool,
}

pub(crate) struct Grid {
    pub columns: usize,
    pub rows: usize,
    pub command_line: usize,
    /// The color of each part placed, in the order the save lists them.
    pub bar: Vec<Option<Rgba>>,
    /// A BN3 save's style.
    pub style: Option<String>,
    background: Rgba,
    has_ring: bool,
    /// The part in each square, row by row: its slot.
    slots: Vec<Option<usize>>,
    styles: Vec<Option<Style>>,
}

impl Grid {
    pub fn of(model: &SaveModel) -> Option<Grid> {
        let view = model.save.view_navicust()?;
        let layout = model.assets.navicust_layout()?;
        let materialized = view.materialized();
        let (rows, columns) = materialized.dim();
        let styles = (0..view.count())
            .map(|i| {
                let part = view.navicust_part(i)?;
                let info = model.assets.navicust_part(part.id)?;
                let (fill, line) = colors(&info.color()?);
                Some(Style {
                    fill,
                    line,
                    solid: info.is_solid(),
                })
            })
            .collect();
        let bar = view.navicust_color_bar();
        Some(Grid {
            columns,
            rows,
            command_line: layout.command_line,
            bar: bar.iter().map(|c| c.as_ref().map(|c| colors(c).1)).collect(),
            style: view.style().and_then(|id| model.assets.style_name(id)),
            background: layout.background.0,
            has_ring: layout.has_out_of_bounds,
            slots: materialized.iter().copied().collect(),
            styles,
        })
    }

    /// Whether the board has a ring around it a part may hang over.
    pub fn has_ring(&self) -> bool {
        self.has_ring
    }

    /// The slot of the part at a square, which may be off the board.
    pub fn slot(&self, column: isize, row: isize) -> Option<usize> {
        let on = (0..self.columns as isize).contains(&column) && (0..self.rows as isize).contains(&row);
        on.then(|| self.slots[row as usize * self.columns + column as usize])?
    }

    pub fn cell(&self, column: usize, row: usize) -> Cell {
        let edge = |at: usize, of: usize| at == 0 || at + 1 == of;
        let (side, end) = (edge(column, self.columns), edge(row, self.rows));
        let (c, r) = (column as isize, row as isize);
        let slot = self.slot(c, r);
        let style = slot.and_then(|slot| self.styles.get(slot).copied().flatten());
        Cell {
            hidden: self.has_ring && side && end,
            outside: self.has_ring && (side || end),
            part: style.map(|s| (s.fill, s.line, s.solid)),
            ends: [(c, r - 1), (c - 1, r), (c, r + 1), (c + 1, r)].map(|(c, r)| self.slot(c, r) != slot),
            corner: slot.is_some()
                && [(c + 1, r), (c, r + 1), (c + 1, r + 1)]
                    .iter()
                    .all(|&(c, r)| self.slot(c, r) == slot),
        }
    }
}

/// The NaviCust's squares, as the view draws them.
pub(crate) fn grid_cells(grid: &Grid) -> Vec<GridCell> {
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

pub(crate) fn show(data: &mut BuildData, lang: &LanguageIdentifier, model: &SaveModel) {
    let Some((grid, view)) = Grid::of(model).zip(model.save.view_navicust()) else {
        return;
    };
    let parts = (0..view.count()).filter_map(|i| {
        let part = view.navicust_part(i)?;
        let info = model.assets.navicust_part(part.id)?;
        Some(GridPart {
            color: info.color().map(|c| color(colors(&c).0)).unwrap_or_default(),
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

pub(crate) fn text(lang: &LanguageIdentifier, model: &SaveModel) -> String {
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

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn grid() -> Grid {
        let style = |color| {
            let (fill, line) = colors(&color);
            Some(Style {
                fill,
                line,
                solid: true,
            })
        };
        let mut slots = vec![None; 49];
        (slots[8], slots[9], slots[16]) = (Some(0), Some(0), Some(1));
        Grid {
            columns: 7,
            rows: 7,
            command_line: 3,
            bar: vec![Some(colors(&NavicustPartColor::Red).1)],
            style: None,
            background: [1, 2, 3, 255],
            has_ring: true,
            slots,
            styles: vec![style(NavicustPartColor::Red), style(NavicustPartColor::Blue)],
        }
    }

    #[test]
    fn a_part_ends_where_another_begins() {
        let grid = grid();
        assert!(grid.cell(0, 0).hidden && !grid.cell(1, 0).hidden);
        assert!(grid.cell(1, 0).outside && !grid.cell(1, 1).outside);
        // Two squares of one part, the right one above another part.
        assert_eq!(grid.cell(1, 1).ends, [true, true, true, false]);
        assert_eq!(grid.cell(2, 1).ends, [true, false, true, true]);
        assert!(grid.cell(3, 3).part.is_none());
    }
}
