//! The archival copy: every frame's RGB and the consoles' own PCM, as
//! they are, in Matroska.
//!
//! Written straight to the output, a cluster at a time:
//!
//! ```text
//!   EBML head
//!   Segment      its size filled in at the close
//!     SeekHead   reserved, filled in at the close
//!     Info       its duration filled in at the close
//!     Tracks
//!     Cluster...
//!     Cues
//!     Chapters
//! ```

use std::io::{Seek, SeekFrom, Write};

use num_rational::Ratio;
use num_traits::ToPrimitive;

use crate::Chapter;

/// Timestamps are in milliseconds: what players expect, and what keeps a
/// block's 16-bit time within its cluster small.
const TIMESTAMP_NS: u64 = 1_000_000;

/// Frames in a cluster, each of which a player can seek to.
const CLUSTER_FRAMES: u64 = 30;

/// The room kept for the SeekHead.
const SEEK_ROOM: usize = 128;

mod id {
    pub const EBML: &[u8] = &[0x1a, 0x45, 0xdf, 0xa3];
    pub const SEGMENT: &[u8] = &[0x18, 0x53, 0x80, 0x67];
    pub const SEEK_HEAD: &[u8] = &[0x11, 0x4d, 0x9b, 0x74];
    pub const INFO: &[u8] = &[0x15, 0x49, 0xa9, 0x66];
    pub const TRACKS: &[u8] = &[0x16, 0x54, 0xae, 0x6b];
    pub const CLUSTER: &[u8] = &[0x1f, 0x43, 0xb6, 0x75];
    pub const CUES: &[u8] = &[0x1c, 0x53, 0xbb, 0x6b];
    pub const CHAPTERS: &[u8] = &[0x10, 0x43, 0xa7, 0x70];
    pub const VOID: &[u8] = &[0xec];
}

/// What a raw render's picture and sound are.
pub(crate) struct Format {
    pub width: u32,
    pub height: u32,
    /// Frames a second.
    pub tps: Ratio<u32>,
    pub audio_sample_rate: Ratio<u32>,
    pub audio_tracks: usize,
}

pub(crate) struct Raw<W> {
    output: W,
    format: Format,
    /// Where the segment's contents start: what every position inside it
    /// counts from.
    segment: u64,
    duration: u64,
    info: u64,
    tracks: u64,
    /// The cluster being filled, and its time.
    cluster: Vec<u8>,
    cluster_ms: u64,
    /// Each cluster's time and position.
    cues: Vec<(u64, u64)>,
    frames: u64,
    /// Samples each track has had.
    samples: Vec<u64>,
}

impl<W: Write + Seek> Raw<W> {
    pub(crate) fn open(mut output: W, format: Format) -> std::io::Result<Self> {
        let head = element(
            id::EBML,
            &[
                uint(&[0x42, 0x86], 1),
                uint(&[0x42, 0xf7], 1),
                uint(&[0x42, 0xf2], 4),
                uint(&[0x42, 0xf3], 8),
                element(&[0x42, 0x82], b"matroska"),
                uint(&[0x42, 0x87], 4),
                uint(&[0x42, 0x85], 2),
            ]
            .concat(),
        );
        output.write_all(&head)?;
        output.write_all(id::SEGMENT)?;
        // (Every bit set: a size not known, so that a file cut short is
        // still one.)
        output.write_all(&[0x01, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff])?;
        let segment = output.stream_position()?;
        output.write_all(&void(SEEK_ROOM))?;

        let info = output.stream_position()?;
        let times = element(
            id::INFO,
            &[
                uint(&[0x2a, 0xd7, 0xb1], TIMESTAMP_NS),
                element(&[0x4d, 0x80], b"Tango"),
                element(&[0x57, 0x41], b"Tango"),
                float(&[0x44, 0x89], 0.0),
            ]
            .concat(),
        );
        output.write_all(&times)?;
        // (The duration is the last of it.)
        let duration = output.stream_position()? - 8;

        let tracks = output.stream_position()?;
        output.write_all(&described(&format))?;
        Ok(Self {
            output,
            segment,
            duration,
            info,
            tracks,
            cluster: vec![],
            cluster_ms: 0,
            cues: vec![],
            frames: 0,
            samples: vec![0; format.audio_tracks],
            format,
        })
    }

    pub(crate) fn write_audio(&mut self, track: usize, samples: &[i16]) {
        let start = Ratio::from_integer(self.samples[track]) / widened(self.format.audio_sample_rate);
        self.samples[track] += (samples.len() / crate::AUDIO_CHANNELS) as u64;
        let ms = milliseconds(start);
        self.block(track as u8 + 2, ms, samples.iter().flat_map(|s| s.to_le_bytes()));
    }

    /// The composed RGBA8 frame. (Its alpha is nothing's.)
    pub(crate) fn write_video(&mut self, rgba: &[u8]) -> std::io::Result<()> {
        let ms = milliseconds(Ratio::from_integer(self.frames) / widened(self.format.tps));
        self.block(1, ms, rgba.as_chunks().0.iter().flat_map(|&[r, g, b, _]| [r, g, b]));
        self.frames += 1;
        if self.frames.is_multiple_of(CLUSTER_FRAMES) {
            self.end_cluster()?;
        }
        Ok(())
    }

    fn block(&mut self, track: u8, ms: u64, data: impl Iterator<Item = u8>) {
        if self.cluster.is_empty() {
            self.cluster_ms = ms;
        }
        let relative = (ms as i64 - self.cluster_ms as i64).clamp(i16::MIN.into(), i16::MAX.into()) as i16;
        let [high, low] = relative.to_be_bytes();
        let mut body = vec![0x80 | track, high, low, 0x80];
        body.extend(data);
        self.cluster.extend(size(&[0xa3], body.len()));
        self.cluster.append(&mut body);
    }

    fn end_cluster(&mut self) -> std::io::Result<()> {
        if self.cluster.is_empty() {
            return Ok(());
        }
        let position = self.output.stream_position()? - self.segment;
        self.cues.push((self.cluster_ms, position));
        let time = uint(&[0xe7], self.cluster_ms);
        self.output
            .write_all(&size(id::CLUSTER, time.len() + self.cluster.len()))?;
        self.output.write_all(&time)?;
        self.output.write_all(&self.cluster)?;
        self.cluster.clear();
        Ok(())
    }

    pub(crate) fn finish(mut self, chapters: &[Chapter]) -> std::io::Result<W> {
        self.end_cluster()?;
        let mut places = vec![
            (id::INFO, self.info - self.segment),
            (id::TRACKS, self.tracks - self.segment),
        ];
        if !self.cues.is_empty() {
            places.push((id::CUES, self.output.stream_position()? - self.segment));
            let points: Vec<u8> = self
                .cues
                .iter()
                .flat_map(|&(ms, position)| {
                    let place = [uint(&[0xf7], 1), uint(&[0xf1], position)].concat();
                    element(&[0xbb], &[uint(&[0xb3], ms), element(&[0xb7], &place)].concat())
                })
                .collect();
            self.output.write_all(&element(id::CUES, &points))?;
        }
        if !chapters.is_empty() {
            places.push((id::CHAPTERS, self.output.stream_position()? - self.segment));
            let atoms: Vec<u8> = chapters
                .iter()
                .enumerate()
                .flat_map(|(i, chapter)| {
                    let at = |frame: u64| {
                        let seconds = Ratio::from_integer(u128::from(frame)) / wider(self.format.tps);
                        (seconds * 1_000_000_000).to_integer() as u64
                    };
                    let title = [
                        element(&[0x85], chapter.title.as_bytes()),
                        element(&[0x43, 0x7c], b"und"),
                    ];
                    element(
                        &[0xb6],
                        &[
                            uint(&[0x73, 0xc4], i as u64 + 1),
                            uint(&[0x91], at(chapter.start_frame)),
                            uint(&[0x92], at(chapter.end_frame)),
                            element(&[0x80], &title.concat()),
                        ]
                        .concat(),
                    )
                })
                .collect();
            let edition = [uint(&[0x45, 0xbc], 1), uint(&[0x45, 0xdb], 1), atoms].concat();
            self.output
                .write_all(&element(id::CHAPTERS, &element(&[0x45, 0xb9], &edition)))?;
        }

        let end = self.output.stream_position()?;
        let mut whole = (end - self.segment).to_be_bytes();
        // (A size eight bytes long says so in its first.)
        whole[0] = 0x01;
        self.output.seek(SeekFrom::Start(self.segment - 8))?;
        self.output.write_all(&whole)?;
        let seeks: Vec<u8> = places
            .iter()
            .flat_map(|(id, position)| {
                let place = [element(&[0x53, 0xab], id), uint(&[0x53, 0xac], *position)].concat();
                element(&[0x4d, 0xbb], &place)
            })
            .collect();
        let mut seek_head = element(id::SEEK_HEAD, &seeks);
        seek_head.extend(void(SEEK_ROOM - seek_head.len()));
        self.output.write_all(&seek_head)?;
        let duration = (Ratio::from_integer(self.frames) / widened(self.format.tps))
            .to_f64()
            .unwrap_or_default();
        self.output.seek(SeekFrom::Start(self.duration))?;
        self.output.write_all(&(duration * 1000.0).to_be_bytes())?;
        self.output.seek(SeekFrom::Start(end))?;
        self.output.flush()?;
        Ok(self.output)
    }
}

/// The tracks: the picture, then each seat's sound.
fn described(format: &Format) -> Vec<u8> {
    let frame_ns = (Ratio::from_integer(1_000_000_000u64) / widened(format.tps)).to_integer();
    // sRGB, whole-range RGB.
    let color = [
        uint(&[0x55, 0xb1], 0),
        uint(&[0x55, 0xb9], 2),
        uint(&[0x55, 0xba], 13),
        uint(&[0x55, 0xbb], 1),
    ];
    let picture = [
        uint(&[0x9a], 2),
        uint(&[0xb0], format.width.into()),
        uint(&[0xba], format.height.into()),
        // ffmpeg's tag for packed RGB, eight bits each.
        element(&[0x2e, 0xb5, 0x24], &[b'R', b'G', b'B', 24]),
        element(&[0x55, 0xb0], &color.concat()),
    ];
    let mut tracks = element(
        &[0xae],
        &[
            uint(&[0xd7], 1),
            uint(&[0x73, 0xc5], 1),
            uint(&[0x83], 1),
            uint(&[0x9c], 0),
            element(&[0x86], b"V_UNCOMPRESSED"),
            uint(&[0x23, 0xe3, 0x83], frame_ns),
            element(&[0xe0], &picture.concat()),
        ]
        .concat(),
    );
    let sound = [
        float(&[0xb5], format.audio_sample_rate.to_f64().unwrap_or_default()),
        uint(&[0x9f], crate::AUDIO_CHANNELS as u64),
        uint(&[0x62, 0x64], 16),
    ]
    .concat();
    for number in (2..).take(format.audio_tracks) {
        tracks.extend(element(
            &[0xae],
            &[
                uint(&[0xd7], number),
                uint(&[0x73, 0xc5], number),
                uint(&[0x83], 2),
                uint(&[0x9c], 0),
                element(&[0x86], b"A_PCM/INT/LIT"),
                element(&[0xe1], &sound),
            ]
            .concat(),
        ));
    }
    element(id::TRACKS, &tracks)
}

fn widened(ratio: Ratio<u32>) -> Ratio<u64> {
    Ratio::new_raw((*ratio.numer()).into(), (*ratio.denom()).into())
}

fn wider(ratio: Ratio<u32>) -> Ratio<u128> {
    Ratio::new_raw((*ratio.numer()).into(), (*ratio.denom()).into())
}

fn milliseconds(seconds: Ratio<u64>) -> u64 {
    (Ratio::new_raw(u128::from(*seconds.numer()), u128::from(*seconds.denom())) * 1000).to_integer() as u64
}

/// An element's id and the size of what it holds.
fn size(id: &[u8], length: usize) -> Vec<u8> {
    // (All ones says a size isn't known, so the last of each width goes
    // to the next.)
    let width = (1..=8).find(|w| (length as u64) < (1 << (7 * w)) - 1).unwrap_or(8);
    let marked = length as u64 | 1 << (7 * width);
    [id, &marked.to_be_bytes()[8 - width..]].concat()
}

fn element(id: &[u8], holds: &[u8]) -> Vec<u8> {
    [&size(id, holds.len()), holds].concat()
}

fn uint(id: &[u8], value: u64) -> Vec<u8> {
    let bytes = value.to_be_bytes();
    let from = (value.leading_zeros() as usize / 8).min(7);
    element(id, &bytes[from..])
}

fn float(id: &[u8], value: f64) -> Vec<u8> {
    element(id, &value.to_be_bytes())
}

/// Padding, `length` bytes of it all told (of up to 128).
fn void(length: usize) -> Vec<u8> {
    element(id::VOID, &vec![0; length - 2])
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORMAT: Format = Format {
        width: 8,
        height: 4,
        tps: Ratio::new_raw(16_777_216, 280_896),
        // The DS's, which is no whole number.
        audio_sample_rate: Ratio::new_raw(33_513_982, 1_024),
        audio_tracks: 2,
    };

    /// A demuxer nobody here wrote gives back every frame and sample.
    #[test]
    fn a_demuxer_reads_it_back() {
        let mut raw = Raw::open(std::io::Cursor::new(vec![]), FORMAT).unwrap();
        let frame = |n: u8| [n, 2, 3, 0xff].repeat(32);
        for n in 0..70u8 {
            for track in 0..2 {
                raw.write_audio(track, &[n as i16, -(track as i16), 300, -300]);
            }
            raw.write_video(&frame(n)).unwrap();
        }
        let chapter = |title: &str, start_frame, end_frame| Chapter {
            title: title.into(),
            start_frame,
            end_frame,
        };
        let file = raw
            .finish(&[chapter("Round 1", 0, 5), chapter("Runde 2 ü", 5, 70)])
            .unwrap();
        let file = std::io::Cursor::new(file.into_inner());
        let mut file = matroska_demuxer::MatroskaFile::open(file).unwrap();

        let tracks = file.tracks();
        assert_eq!(tracks.len(), 3);
        let picture = tracks[0].video().unwrap();
        assert_eq!((picture.pixel_width().get(), picture.pixel_height().get()), (8, 4));
        assert_eq!(tracks[2].audio().unwrap().sampling_frequency(), 33_513_982.0 / 1_024.0);
        assert_eq!(file.info().duration().unwrap(), 70.0 * 280_896.0 / 16_777.216);

        let atoms = file.chapters().unwrap()[0].chapter_atoms();
        assert_eq!(atoms.len(), 2);
        assert_eq!(atoms[1].displays()[0].string(), "Runde 2 ü");
        // Five frames of 280896/16777216 s.
        assert_eq!(atoms[1].time_start(), 83_713_531);

        let mut read = matroska_demuxer::Frame::default();
        let (mut frames, mut sounds) = (0u8, 0);
        while file.next_frame(&mut read).unwrap() {
            if read.track == 1 {
                assert_eq!(read.data, [frames, 2, 3].repeat(32));
                assert_eq!(read.timestamp, u64::from(frames) * 280_896 * 1000 / 16_777_216);
                frames += 1;
            } else {
                assert_eq!(read.data.len(), 8);
                sounds += 1;
            }
        }
        assert_eq!((frames, sounds), (70, 140));
    }

    #[test]
    fn padding_is_as_long_as_asked() {
        for length in 2..=SEEK_ROOM {
            assert_eq!(void(length).len(), length);
        }
    }
}
