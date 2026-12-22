//! The picture of a NaviCust that "Copy as image" puts on the clipboard.

use super::{Cell, Grid, Rgba};
use image::RgbaImage;
use tiny_skia::{Paint, PathBuilder, Pixmap, PixmapPaint, Rect, Transform};

impl Grid {
    /// The picture, at the size Tango has always copied it in. `font` is the
    /// face of the game's script, for the style's name.
    pub fn picture(&self, font: &[u8]) -> Option<RgbaImage> {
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
            canvas.text(style, font, x, PADDING, bar_h, room);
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
    fn text(&mut self, text: &str, font: &[u8], x: f32, y: f32, h: f32, room: f32) {
        let Ok(face) = ttf_parser::Face::parse(font, 0) else {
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
    use super::super::colors;
    use super::super::tests::grid;
    use tango_gamesupport_common_dataview::rom::NavicustPartColor;

    #[test]
    fn the_picture_is_its_usual_size_and_opaque() {
        let picture = grid().picture(tango_ui::fonts::LATIN).unwrap();
        // 7 squares of 120 and a border, the padding, and the bar above.
        assert_eq!(picture.dimensions(), (932, 1044));
        assert!(picture.pixels().all(|p| p.0[3] == 255));
        assert_eq!(picture.get_pixel(5, 5).0, [1, 2, 3, 255]);
        let (fill, _) = colors(&NavicustPartColor::Red);
        assert_eq!(picture.get_pixel(46 + 120 + 60, 158 + 120 + 60).0, fill);
    }
}
