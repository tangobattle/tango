//! The filters the picture can be scaled up through, done on the CPU
//! before the frame is made an image. hq2x/3x/4x come from the `hqx` crate, MMPX from the
//! `mmpx` crate, and the LCD grille is a small one of our own. A GBA frame
//! is 240 by 160, so even hq4x is well under a millisecond.

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Filter {
    #[default]
    None,
    Hq2x,
    Hq3x,
    Hq4x,
    Mmpx,
    Lcd,
}

impl Filter {
    /// In the order the setting lists them.
    pub const ALL: [Filter; 6] = [
        Filter::None,
        Filter::Hq2x,
        Filter::Hq3x,
        Filter::Hq4x,
        Filter::Mmpx,
        Filter::Lcd,
    ];

    /// The filter kept under `key` in the settings; anything unknown is
    /// none.
    pub fn from_key(key: &str) -> Filter {
        Filter::ALL.into_iter().find(|f| f.key() == key).unwrap_or_default()
    }

    /// What the settings keep it under.
    pub fn key(self) -> &'static str {
        match self {
            Filter::None => "",
            Filter::Hq2x => "hq2x",
            Filter::Hq3x => "hq3x",
            Filter::Hq4x => "hq4x",
            Filter::Mmpx => "mmpx",
            Filter::Lcd => "lcd",
        }
    }

    /// Its name, which is the same in every language.
    pub fn name(self) -> &'static str {
        match self {
            Filter::None => "—",
            Filter::Hq2x => "hq2x",
            Filter::Hq3x => "hq3x",
            Filter::Hq4x => "hq4x",
            Filter::Mmpx => "MMPX",
            Filter::Lcd => "LCD",
        }
    }

    /// An RGBA frame through the filter, and its size after; with none, as
    /// it was.
    pub fn apply(self, rgba: Vec<u8>, width: u32, height: u32) -> (Vec<u8>, u32, u32) {
        if rgba.len() != (width * height * 4) as usize {
            return (rgba, width, height);
        }
        match self {
            Filter::None => (rgba, width, height),
            Filter::Hq2x => hqx_scale(&rgba, width, height, 2),
            Filter::Hq3x => hqx_scale(&rgba, width, height, 3),
            Filter::Hq4x => hqx_scale(&rgba, width, height, 4),
            Filter::Mmpx => match image::RgbaImage::from_raw(width, height, rgba) {
                Some(frame) => {
                    let out = mmpx::magnify(&frame);
                    let (w, h) = out.dimensions();
                    (out.into_raw(), w, h)
                }
                None => (vec![], 0, 0),
            },
            Filter::Lcd => lcd_scale(&rgba, width, height),
        }
    }
}

/// hq2x, hq3x or hq4x. The crate takes 0xAARRGGBB words, so the bytes are
/// put into that order and back by hand, not by casting.
fn hqx_scale(rgba: &[u8], width: u32, height: u32, factor: u32) -> (Vec<u8>, u32, u32) {
    let src: Vec<u32> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| ((p[3] as u32) << 24) | ((p[0] as u32) << 16) | ((p[1] as u32) << 8) | p[2] as u32)
        .collect();
    let (w, h) = (width * factor, height * factor);
    let mut dst = vec![0u32; (w * h) as usize];
    match factor {
        2 => hqx::hq2x(&src, &mut dst, width, height),
        3 => hqx::hq3x(&src, &mut dst, width, height),
        _ => hqx::hq4x(&src, &mut dst, width, height),
    }
    let mut out = Vec::with_capacity(dst.len() * 4);
    for p in dst {
        out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8]);
    }
    (out, w, h)
}

/// An LCD's grille at three times the size: each pixel's three columns
/// lean red, green and blue, and its bottom row is dimmed as the seam.
fn lcd_scale(rgba: &[u8], width: u32, height: u32) -> (Vec<u8>, u32, u32) {
    const SUB: [[u32; 3]; 3] = [[256, 96, 96], [96, 256, 96], [96, 96, 256]];
    const ROW: [u32; 3] = [256, 256, 176];
    let (w, h) = (width * 3, height * 3);
    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let s = ((y * width + x) * 4) as usize;
            let (r, g, b, a) = (rgba[s] as u32, rgba[s + 1] as u32, rgba[s + 2] as u32, rgba[s + 3]);
            for dy in 0..3u32 {
                let row = ROW[dy as usize];
                for dx in 0..3u32 {
                    let sub = SUB[dx as usize];
                    let d = (((y * 3 + dy) * w + x * 3 + dx) * 4) as usize;
                    out[d] = ((r * sub[0] * row) >> 16).min(255) as u8;
                    out[d + 1] = ((g * sub[1] * row) >> 16).min(255) as u8;
                    out[d + 2] = ((b * sub[2] * row) >> 16).min(255) as u8;
                    out[d + 3] = a;
                }
            }
        }
    }
    (out, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each filter scales a frame by its factor, keeping its colors where
    /// it is flat.
    #[test]
    fn each_filter_scales_by_its_factor() {
        let (width, height) = (8, 6);
        let frame: Vec<u8> = (0..width * height).flat_map(|_| [200, 40, 10, 255]).collect();
        for (filter, factor) in [
            (Filter::None, 1),
            (Filter::Hq2x, 2),
            (Filter::Hq3x, 3),
            (Filter::Hq4x, 4),
            (Filter::Mmpx, 2),
            (Filter::Lcd, 3),
        ] {
            let (out, w, h) = filter.apply(frame.clone(), width, height);
            assert_eq!((w, h), (width * factor, height * factor), "{filter:?}");
            assert_eq!(out.len(), (w * h * 4) as usize, "{filter:?}");
            if filter != Filter::Lcd {
                assert_eq!(&out[..4], &[200, 40, 10, 255], "{filter:?}");
            }
        }
    }

    #[test]
    fn keys_go_both_ways() {
        for filter in Filter::ALL {
            assert_eq!(Filter::from_key(filter.key()), filter);
        }
        assert_eq!(Filter::from_key("nonsense"), Filter::None);
    }
}
