//! The NaviCust: its squares for the screen, and the picture of it that
//! "Copy as image" puts on the clipboard.

use crate::fonts;
use crate::i18n::Script;
use image::RgbaImage;
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_dataview::rom::NavicustPartColor;
use tiny_skia::{Paint, PathBuilder, Pixmap, PixmapPaint, Rect, Transform};

type Rgba = [u8; 4];

/// A part's color, and the darker one its plus lines and the color bar
/// are in.
pub fn colors(color: &NavicustPartColor) -> (Rgba, Rgba) {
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
pub struct Cell {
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

pub struct Grid {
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

    /// The picture, at the size Tango has always copied it in. `script` is the
    /// game's, for the style's name.
    pub fn picture(&self, script: Script) -> Option<RgbaImage> {
        const SQUARE: f32 = 120.0;
        const BORDER: f32 = 12.0;
        const PADDING: f32 = 40.0;
        const EMPTY: Rgba = [0x20, 0x20, 0x20, 0xff];
        const BLACK: Rgba = [0, 0, 0, 0xff];
        const SHADE: Rgba = [0, 0, 0, 0x80];

        let body_w = self.columns as f32 * SQUARE + BORDER;
        let body_h = self.rows as f32 * SQUARE + BORDER;
        let bar_h = SQUARE / 2.0 + BORDER;
        let width = body_w + PADDING * 2.0;
        let height = body_h + PADDING * 3.0 + bar_h;
        let mut canvas = Canvas(Pixmap::new(width as u32, height as u32)?);
        canvas.fill(0.0, 0.0, width, height, self.background);

        // The color bar, at the right: four tiles, and past them whatever
        // more colors there are, which is what bugs a NaviCust. BN3's has
        // four narrow ones, and the style's name at its left.
        let top = PADDING + BORDER / 2.0;
        if let Some(style) = &self.style {
            let tile = SQUARE / 4.0;
            let left = PADDING + body_w - (tile * 4.0 + BORDER) + BORDER / 2.0;
            for (i, color) in self.bar.iter().enumerate() {
                let x = left + i as f32 * tile;
                canvas.fill(x, top, tile, SQUARE / 2.0, color.unwrap_or(EMPTY));
                canvas.frame(x, top, tile, SQUARE / 2.0, BORDER, BLACK);
            }
            let x = PADDING + BORDER + 4.0;
            let room = body_w - (SQUARE + BORDER) - (BORDER + 4.0) * 2.0;
            canvas.text(style, script, x, PADDING, bar_h, room);
        } else {
            let tile = SQUARE * 3.0 / 4.0;
            let tiles = self.bar.iter().take_while(|c| c.is_some()).count().max(4);
            let left = PADDING + body_w - (tile * tiles as f32 + BORDER * 2.0) + BORDER / 2.0;
            let mut inner = |x: f32, color: Rgba| {
                let (w, h) = (tile - BORDER, SQUARE / 2.0 - BORDER);
                canvas.fill(x + BORDER / 2.0, top + BORDER / 2.0, w, h, color);
            };
            for (i, color) in self.bar.iter().enumerate().skip(4) {
                if let Some(color) = color {
                    inner(left + i as f32 * tile + BORDER, *color);
                }
            }
            for i in 0..4 {
                let color = self.bar.get(i).copied().flatten().unwrap_or(EMPTY);
                inner(left + i as f32 * tile, color);
            }
            for i in 0..4 {
                canvas.frame(left + i as f32 * tile, top, tile, SQUARE / 2.0, BORDER, BLACK);
            }
        }

        let x0 = PADDING + BORDER / 2.0;
        let y0 = PADDING * 2.0 + bar_h + BORDER / 2.0;
        let squares: Vec<(Cell, f32, f32)> = (0..self.rows)
            .flat_map(|row| (0..self.columns).map(move |column| (column, row)))
            .map(|(column, row)| {
                (
                    self.cell(column, row),
                    x0 + column as f32 * SQUARE,
                    y0 + row as f32 * SQUARE,
                )
            })
            .collect();
        // The sides of a square at `x`, `y`, in the order of `Cell::ends`.
        let sides = |x: f32, y: f32| {
            [
                (x, y, x + SQUARE, y),
                (x, y, x, y + SQUARE),
                (x, y + SQUARE, x + SQUARE, y + SQUARE),
                (x + SQUARE, y, x + SQUARE, y + SQUARE),
            ]
        };
        for (cell, x, y) in squares.iter().filter(|(cell, ..)| !cell.hidden) {
            canvas.fill(*x, *y, SQUARE, SQUARE, EMPTY);
            for side in sides(*x, *y) {
                canvas.line(side, BORDER, BLACK);
            }
            debug_assert!(!cell.hidden);
        }
        for (cell, x, y) in &squares {
            if let Some((fill, ..)) = cell.part {
                canvas.fill(*x, *y, SQUARE, SQUARE, fill);
            }
        }
        for (cell, x, y) in &squares {
            let Some((_, line, solid)) = cell.part else { continue };
            for side in sides(*x, *y) {
                canvas.line(side, BORDER, line);
            }
            if !solid {
                let (cx, cy) = (x + SQUARE / 2.0, y + SQUARE / 2.0);
                canvas.line((cx, *y, cx, y + SQUARE), BORDER, line);
                canvas.line((*x, cy, x + SQUARE, cy), BORDER, line);
            }
        }
        for (cell, x, y) in squares.iter().filter(|(cell, ..)| cell.part.is_some()) {
            for (side, _) in sides(*x, *y).into_iter().zip(cell.ends).filter(|(_, ends)| *ends) {
                canvas.line(side, BORDER, BLACK);
            }
        }
        let command = y0 + self.command_line as f32 * SQUARE;
        for at in [0.25, 0.75] {
            let y = command + SQUARE * at;
            canvas.line((x0, y, x0 + self.columns as f32 * SQUARE, y), BORDER, BLACK);
        }
        if self.has_ring {
            let (left, above) = (x0 - BORDER / 2.0, y0 - BORDER / 2.0);
            let (right, below) = (
                left + (self.columns as f32 - 1.0) * SQUARE,
                above + (self.rows as f32 - 1.0) * SQUARE,
            );
            let band = SQUARE + BORDER;
            let (long_w, long_h) = (
                (self.columns as f32 - 2.0) * SQUARE + BORDER,
                (self.rows as f32 - 2.0) * SQUARE + BORDER,
            );
            canvas.fill(left, above + SQUARE, band, long_h, SHADE);
            canvas.fill(right, above + SQUARE, band, long_h, SHADE);
            canvas.fill(left + SQUARE, above, long_w, band, SHADE);
            canvas.fill(left + SQUARE, below, long_w, band, SHADE);
        }
        canvas.finish()
    }
}

struct Canvas(Pixmap);

impl Canvas {
    fn paint(color: Rgba) -> Paint<'static> {
        let [r, g, b, a] = color;
        let mut paint = Paint {
            anti_alias: true,
            ..Default::default()
        };
        paint.set_color_rgba8(r, g, b, a);
        paint
    }

    fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, color: Rgba) {
        if let Some(rect) = Rect::from_xywh(x, y, w, h) {
            self.0
                .fill_rect(rect, &Canvas::paint(color), Transform::identity(), None);
        }
    }

    /// A line along or up the picture, with square ends.
    fn line(&mut self, (x1, y1, x2, y2): (f32, f32, f32, f32), width: f32, color: Rgba) {
        let half = width / 2.0;
        self.fill(x1 - half, y1 - half, x2 - x1 + width, y2 - y1 + width, color);
    }

    fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, width: f32, color: Rgba) {
        self.line((x, y, x + w, y), width, color);
        self.line((x, y + h, x + w, y + h), width, color);
        self.line((x, y, x, y + h), width, color);
        self.line((x + w, y, x + w, y + h), width, color);
    }

    /// White text on one line, in a bar `h` tall at `y`, cut at `room`.
    fn text(&mut self, text: &str, script: Script, x: f32, y: f32, h: f32, room: f32) {
        let Ok(face) = ttf_parser::Face::parse(fonts::data(script), 0) else {
            return;
        };
        let scale = h * 0.72 / face.units_per_em() as f32;
        let (up, down) = (face.ascender() as f32 * scale, face.descender() as f32 * scale);
        let baseline = y + (h + up + down) / 2.0;
        let mut pen = x;
        for glyph in text.chars().map(|c| face.glyph_index(c).unwrap_or_default()) {
            let advance = face.glyph_hor_advance(glyph).unwrap_or(0) as f32 * scale;
            if pen + advance > x + room {
                return;
            }
            let mut outline = Outline(PathBuilder::new());
            face.outline_glyph(glyph, &mut outline);
            if let Some(path) = outline.0.finish() {
                let place = Transform::from_row(scale, 0.0, 0.0, -scale, pen, baseline);
                let white = Canvas::paint([0xff; 4]);
                self.0
                    .fill_path(&path, &white, tiny_skia::FillRule::Winding, place, None);
            }
            pen += advance;
        }
    }

    fn finish(self) -> Option<RgbaImage> {
        let (width, height) = (self.0.width(), self.0.height());
        // (It is opaque all over: the background is.)
        let mut opaque = Pixmap::new(width, height)?;
        opaque.fill(tiny_skia::Color::BLACK);
        opaque.draw_pixmap(
            0,
            0,
            self.0.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        RgbaImage::from_raw(width, height, opaque.take())
    }
}

struct Outline(PathBuilder);

impl ttf_parser::OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, y);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.0.quad_to(x1, y1, x, y);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.0.cubic_to(x1, y1, x2, y2, x, y);
    }

    fn close(&mut self) {
        self.0.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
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

    #[test]
    fn the_picture_is_its_usual_size_and_opaque() {
        let picture = grid().picture(Script::Latin).unwrap();
        // 7 squares of 120 and a border, the padding, and the bar above.
        assert_eq!(picture.dimensions(), (932, 1044));
        assert!(picture.pixels().all(|p| p.0[3] == 255));
        assert_eq!(picture.get_pixel(5, 5).0, [1, 2, 3, 255]);
        let (fill, _) = colors(&NavicustPartColor::Red);
        assert_eq!(picture.get_pixel(46 + 120 + 60, 158 + 120 + 60).0, fill);
    }
}
