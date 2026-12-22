//! The shareable MP4: H.264 and AAC by the platform's own codecs, all of
//! it [`vidja`]'s.

use std::io::{Read, Seek, SeekFrom, Write};

use num_rational::Ratio;

use crate::{Chapter, Result};

/// How much of the media is moved at a time to make room for its index.
const MOVED: usize = 1 << 20;

/// What an MP4's picture and sound are. Its sound is 48 kHz.
pub(crate) struct Format {
    pub width: u32,
    pub height: u32,
    pub scale: u32,
    /// Frames a second.
    pub tps: Ratio<u32>,
    pub audio_tracks: usize,
}

pub(crate) struct Mp4<W> {
    /// Its samples collect here between frames, on their way to
    /// `output`.
    encoder: vidja::Encoder<Vec<u8>>,
    output: W,
    /// Where the video starts in `output`.
    start: u64,
    /// Each track's samples since the last frame.
    sound: Vec<Vec<[f32; 2]>>,
    scaler: Scaler,
    /// The next frame's buffer, handed back by the encoder.
    nv12: Vec<u8>,
}

impl<W: Read + Write + Seek> Mp4<W> {
    /// Start the encoder, then open what it writes to, so that one that
    /// doesn't start can't truncate a file it will never fill.
    pub(crate) fn open(format: Format, open_output: impl FnOnce() -> std::io::Result<W>) -> Result<Self> {
        let settings = vidja::Settings {
            video: vidja::Video {
                width: format.width * format.scale,
                height: format.height * format.scale,
                frame_time: (*format.tps.denom(), *format.tps.numer()),
            },
            audio: Some(vidja::Audio {
                sample_rate: vidja::RATE,
                tracks: format.audio_tracks,
            }),
            info: vidja::Info {
                name: "Tango".to_owned(),
                ..Default::default()
            },
            ffmpeg: None,
        };
        #[cfg(not(target_arch = "wasm32"))]
        let encoder = vidja::Encoder::start(settings, vec![])?;
        // (In the page's own turns, which a render leaves it: it asks
        // `has_room` and `poll_finish`, and never waits.)
        #[cfg(target_arch = "wasm32")]
        let encoder = vidja::Encoder::start(settings, vec![], |_, work| {
            wasm_bindgen_futures::spawn_local(work());
            Ok(())
        })?;
        let mut output = open_output()?;
        Ok(Self {
            encoder,
            start: output.stream_position()?,
            output,
            sound: vec![vec![]; format.audio_tracks],
            scaler: Scaler::new(format.width as usize, format.height as usize, format.scale as usize),
            nv12: vec![],
        })
    }

    pub(crate) fn has_room(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        return self.encoder.has_room();
        // (Elsewhere a frame waits for its room.)
        #[cfg(not(target_arch = "wasm32"))]
        true
    }

    pub(crate) fn write_audio(&mut self, track: usize, samples: &[i16]) {
        let level = |s: i16| f32::from(s) / 32_768.0;
        self.sound[track].extend(samples.as_chunks().0.iter().map(|&[l, r]| [level(l), level(r)]));
    }

    pub(crate) fn write_video(&mut self, rgba: &[u8]) -> Result<()> {
        let mut nv12 = std::mem::take(&mut self.nv12);
        self.scaler.nv12(rgba, &mut nv12);
        let sound: Vec<&[[f32; 2]]> = self.sound.iter().map(Vec::as_slice).collect();
        self.nv12 = self.encoder.frame(nv12, &sound)?;
        self.sound.iter_mut().for_each(Vec::clear);
        self.drain()
    }

    /// Pass what the encoder has finished on to the file, so memory stays
    /// flat however long the replay is.
    fn drain(&mut self) -> Result<()> {
        self.output.write_all(self.encoder.writer_mut())?;
        self.encoder.writer_mut().clear();
        Ok(())
    }

    /// The finished file, or this again while the codecs still work.
    pub(crate) fn finish(mut self, chapters: &[Chapter]) -> Result<std::result::Result<W, Self>> {
        let chapters = chapters.iter().map(|c| vidja::Chapter {
            start: c.start_frame,
            frames: c.end_frame - c.start_frame,
            title: c.title.clone(),
        });
        self.encoder.set_chapters(chapters.collect());
        #[cfg(not(target_arch = "wasm32"))]
        let made = self.encoder.finish()?;
        #[cfg(target_arch = "wasm32")]
        let Some(made) = self.encoder.poll_finish()?
        else {
            self.drain()?;
            return Ok(Err(self));
        };
        self.output.write_all(&made.body)?;
        // The index goes in front of the media, so a player reading the
        // file in order can start before it has all of it.
        insert(&mut self.output, self.start, &made.head)?;
        self.output.flush()?;
        Ok(Ok(self.output))
    }
}

/// Put `bytes` at `position`, what follows moved along: a piece at a
/// time from the end, so none is written over before it is read.
fn insert(output: &mut (impl Read + Write + Seek), position: u64, bytes: &[u8]) -> std::io::Result<()> {
    let end = output.seek(SeekFrom::End(0))?;
    let mut piece = vec![0; MOVED];
    let mut left = end - position;
    while left > 0 {
        let piece = &mut piece[..(left as usize).min(MOVED)];
        left -= piece.len() as u64;
        output.seek(SeekFrom::Start(position + left))?;
        output.read_exact(piece)?;
        output.seek(SeekFrom::Start(position + left + bytes.len() as u64))?;
        output.write_all(piece)?;
    }
    output.seek(SeekFrom::Start(position))?;
    output.write_all(bytes)?;
    output.seek(SeekFrom::End(0))?;
    Ok(())
}

/// Frames made what the codecs take: an exact whole-number upscale,
/// as NV12 (BT.709, video range).
///
/// The colors are worked out once a source pixel and then repeated,
/// rather than once a pixel of the output, which is up to a hundred
/// times as many.
pub(crate) struct Scaler {
    width: usize,
    height: usize,
    scale: usize,
    /// Each source pixel's luma, and its chroma before rounding.
    luma: Vec<u8>,
    chroma: Vec<[f32; 2]>,
}

impl Scaler {
    fn new(width: usize, height: usize, scale: usize) -> Self {
        Self {
            width,
            height,
            scale,
            luma: vec![0; width * height],
            chroma: vec![[0.0; 2]; width * height],
        }
    }

    fn nv12(&mut self, rgba: &[u8], out: &mut Vec<u8>) {
        const KR: f32 = 0.2126;
        const KB: f32 = 0.0722;
        const KG: f32 = 1.0 - KR - KB;
        let (width, height, scale) = (self.width, self.height, self.scale);
        for ((&[r, g, b, _], luma), chroma) in rgba.as_chunks().0.iter().zip(&mut self.luma).zip(&mut self.chroma) {
            let [r, g, b] = [r, g, b].map(f32::from);
            let y = KR * r + KG * g + KB * b;
            *luma = (16.5 + 219.0 / 255.0 * y) as u8;
            *chroma = [
                224.0 / 255.0 * (b - y) / (2.0 * (1.0 - KB)),
                224.0 / 255.0 * (r - y) / (2.0 * (1.0 - KR)),
            ];
        }

        let across = width * scale;
        out.resize(across * height * scale * 3 / 2, 0);
        let (luma, chroma) = out.split_at_mut(across * height * scale);
        for (rows, from) in luma.chunks_exact_mut(across * scale).zip(self.luma.chunks_exact(width)) {
            let (first, rest) = rows.split_at_mut(across);
            for (to, &y) in first.chunks_exact_mut(scale).zip(from) {
                to.fill(y);
            }
            for row in rest.chunks_exact_mut(across) {
                row.copy_from_slice(first);
            }
        }

        // A chroma sample covers two by two output pixels, which at an
        // even scale are all of one source pixel, and at an odd one
        // may straddle its neighbors.
        let covers = |at: usize| (2 * at / scale, (2 * at + 1) / scale);
        for at in 0..height * scale / 2 {
            let rows = covers(at);
            if at > 0 && covers(at - 1) == rows {
                chroma.copy_within((at - 1) * across..at * across, at * across);
                continue;
            }
            let (top, bottom) = (&self.chroma[rows.0 * width..], &self.chroma[rows.1 * width..]);
            for (x, to) in chroma[at * across..][..across].chunks_exact_mut(2).enumerate() {
                let (left, right) = covers(x);
                let four = [top[left], top[right], bottom[left], bottom[right]];
                for (channel, to) in to.iter_mut().enumerate() {
                    let mean = four.iter().map(|c| c[channel]).sum::<f32>() / 4.0;
                    *to = (128.5 + mean) as u8;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is moved is longer than a piece, and no whole number of them.
    #[test]
    fn an_insert_moves_the_rest_along() {
        let rest: Vec<u8> = (0..MOVED * 2 + 12_345).map(|i| (i % 251) as u8).collect();
        let mut file = std::io::Cursor::new([b"HEAD".as_slice(), &rest].concat());
        insert(&mut file, 4, &[0xaa; 4096]).unwrap();
        assert!(file.into_inner() == [b"HEAD".as_slice(), &[0xaa; 4096], &rest].concat());
    }

    /// The frame upscaled pixel by pixel and then converted by vidja
    /// is the same picture, at even scales and at odd ones (to the
    /// rounding: the means are taken in another order).
    #[test]
    fn the_scaler_agrees_with_vidja() {
        let (width, height) = (16usize, 8usize);
        let rgba: Vec<u8> = (0..width * height)
            .flat_map(|i| [(i * 37) as u8, (i * 91 + 13) as u8, (i * 151 + 7) as u8, 0xff])
            .collect();
        for scale in 1..=10 {
            let (w, h) = (width * scale, height * scale);
            let pixels: Vec<u32> = (0..w * h)
                .map(|i| {
                    let at = (i / w / scale * width + i % w / scale) * 4;
                    u32::from_be_bytes([0, rgba[at], rgba[at + 1], rgba[at + 2]])
                })
                .collect();
            let (mut ours, mut theirs) = (vec![], vec![]);
            Scaler::new(width, height, scale).nv12(&rgba, &mut ours);
            vidja::nv12(&[&pixels], w, h, &mut theirs);
            assert_eq!(ours.len(), theirs.len());
            assert!(
                ours.iter().zip(&theirs).all(|(a, b)| a.abs_diff(*b) <= 1),
                "at {scale}x"
            );
        }
    }
}
