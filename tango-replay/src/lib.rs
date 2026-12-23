//! Tango's replay file format, in two layers kept deliberately
//! distinct:
//!
//! - the *container* (this crate's root): the file framing — magic,
//!   schema version, perspective byte, metadata proto, rng seed, SRAM
//!   frames — everything needed to boot a pair of cores into the
//!   recorded match.
//!
//! - the *stream* ([`stream`]): the per-tick input-pair codec that
//!   makes up the rest of the file. It knows nothing about the framing.
//!
//! A recording is the inputs and the state they act on, and nothing
//! else. It used to also carry round boundaries, stamped in as the
//! match played; rounds are a fact about what the games did with those
//! inputs, which the games' own telemetry reports on re-simulation, so
//! the file no longer has an opinion about them.

mod protos;
pub mod stream;

use byteorder::ReadBytesExt;
use byteorder::WriteBytesExt;
use prost::Message;
use std::io::{Read, Write};
use tango_version::SimVersion;

pub use protos::replay11::metadata;
pub type Metadata = protos::replay11::Metadata;

impl From<SimVersion> for metadata::game_info::SimVersion {
    fn from(SimVersion { backend, game }: SimVersion) -> Self {
        Self { backend, game }
    }
}

impl From<metadata::game_info::SimVersion> for SimVersion {
    fn from(metadata::game_info::SimVersion { backend, game }: metadata::game_info::SimVersion) -> Self {
        Self { backend, game }
    }
}

pub const HEADER: &[u8] = b"TOOT";

/// The file extension recordings carry, without the dot. Named here
/// rather than spelled out at each site so a recorder and a scanner
/// can't disagree about it.
pub const EXTENSION: &str = "tangoreplay";
/// SIO-engine replays. The input stream is one continuous run of pair
/// ticks from session start, replayed by rebooting and re-priming a
/// link and feeding it the (p1, p2) stream verbatim. Trap-engine
/// recordings (schema 0x1B and older) and the perspective-ordered 0x1C
/// are not supported.
///
/// Layout: magic, schema byte ([`SCHEMA`]), local_player_index, version
/// (u8 length + string), metadata (u32 length + proto), rng seed, two zstd SRAM frames, then a [`stream`]-encoded
/// input stream. Everything but `local_player_index` is in absolute
/// player order — sides, SRAM frames, input columns — so the recorder's
/// seat is the file's ONE perspective-dependent byte: overwriting byte 5
/// yields the other player's recording of the same match.
///
/// 0x1E widened the stream's rows to the DS's inputs (12-bit pad plus
/// the stylus). Older stream revisions are not supported.
///
/// Dropping the round marks did NOT bump this. A mark was a tag bit
/// with no bytes of its own, so a recording made while they were live
/// decodes byte-for-byte identically now that the bit is ignored, and a
/// recording made since reads on an older build as a match with one
/// round. A bump would instead have [`read_metadata`] reject every
/// replay already on disk.
///
/// The version is this crate's; files of its line are read
/// ([`tango_version::compatible`]), and so are those of [`LEGACY_SCHEMA`].
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Stands where the version was while it was a byte, and says that it is
/// a string now, after the perspective byte. It never changes again.
const SCHEMA: u8 = 0x1F;

/// The last schema whose version was the byte itself. It has no version
/// string, and its sides' simulation versions are numbers; the rest is laid
/// out as version 0.1 is.
const LEGACY_SCHEMA: u8 = 0x1E;

pub struct Writer {
    /// Everything after the header framing is the shared stream
    /// encoding.
    stream: stream::Writer<Box<dyn Write + Send>>,
}

#[derive(Clone)]
pub struct Replay {
    pub is_complete: bool,
    pub metadata: Metadata,
    /// The recorder's player slot — the file's one perspective bit.
    /// Everything else is absolute player order.
    pub local_player_index: u8,
    pub rng_seed: [u8; 16],
    /// Each player's SRAM dump as
    /// the save's `to_sram_dump` produces it — ready
    /// to hand to `mgba::core::Core::load_save` without further
    /// conversion.
    pub srams: [Vec<u8>; 2],
    /// One continuous run of (p1, p2) input pair ticks from session
    /// start — the stream as recorded, and the whole of what a
    /// recording says happened. Where the rounds fall in it is the
    /// telemetry's answer, arrived at by re-simulating these inputs.
    pub inputs: Vec<[stream::Input; 2]>,
}

impl Metadata {
    /// The side seated in the given player slot (0 = player 1).
    pub fn side(&self, player_index: u8) -> Option<&metadata::Side> {
        match player_index {
            0 => self.p1_side.as_ref(),
            _ => self.p2_side.as_ref(),
        }
    }
}

/// Ceiling on the declared metadata length. The proto is two sides'
/// nicknames plus their game info — hundreds of bytes, not megabytes —
/// so a length past this is a corrupt header rather than a big match,
/// and reading it as one would mean allocating whatever the file says.
const MAX_METADATA_LEN: u32 = 1024 * 1024;

/// Why a recording didn't decode. Format problems are told apart from
/// I/O failures so a host can say "recorded by another version" rather
/// than "couldn't read the file".
#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// Not a recording at all: the magic doesn't match.
    #[error("invalid header")]
    InvalidHeader,
    /// A recording in a schema this build doesn't read (see [`VERSION`]).
    #[error("unsupported replay version: {0}")]
    UnsupportedVersion(String),
    /// The header declares more metadata than any real match carries.
    #[error("metadata length {0} exceeds the {MAX_METADATA_LEN}-byte limit")]
    MetadataTooLong(u32),
    #[error(transparent)]
    Metadata(#[from] prost::DecodeError),
}

/// The cheap header read for listings: everything before the SRAM
/// frames. Returns (local_player_index, metadata).
pub fn read_metadata(r: &mut impl std::io::Read) -> Result<(u8, Metadata), DecodeError> {
    let mut header = [0u8; 4];
    r.read_exact(&mut header)?;
    if header != HEADER {
        return Err(DecodeError::InvalidHeader);
    }

    let schema = r.read_u8()?;
    // Everything past this byte is laid out per the schema, so it has
    // to be settled before any of it is read — not after, on the
    // decoded metadata. Pre-0x1D files carry no perspective byte, which
    // slides the length field by one: read anyway, it picks up the
    // proto's leading field tag as its high byte and asks for ~128 MiB
    // per file, which is what made scanning a library carried across
    // the 0x1D bump take minutes.
    if !matches!(schema, SCHEMA | LEGACY_SCHEMA) {
        return Err(DecodeError::UnsupportedVersion(format!("{schema:02x}")));
    }
    let local_player_index = r.read_u8()?;
    if schema == SCHEMA {
        let mut version = vec![0u8; r.read_u8()? as usize];
        r.read_exact(&mut version)?;
        let version = String::from_utf8_lossy(&version).into_owned();
        if !tango_version::compatible(&version, VERSION) {
            return Err(DecodeError::UnsupportedVersion(version));
        }
    }
    let metadata_len = r.read_u32::<byteorder::LittleEndian>()?;
    if metadata_len > MAX_METADATA_LEN {
        return Err(DecodeError::MetadataTooLong(metadata_len));
    }
    let mut raw = vec![0u8; metadata_len as usize];
    r.read_exact(&mut raw[..])?;
    let mut metadata = Metadata::decode(&raw[..])?;
    if schema == LEGACY_SCHEMA {
        let sides = [&mut metadata.p1_side, &mut metadata.p2_side];
        for info in sides.into_iter().flatten().filter_map(|side| side.game_info.as_mut()) {
            let packed = std::mem::take(&mut info.legacy_sim_version);
            info.sim_version = Some(SimVersion::from_legacy(packed).into());
        }
    }
    Ok((local_player_index, metadata))
}

// The two SRAM dumps are stored as two zstd frames concatenated
// directly in the stream — no length prefixes. `single_frame` +
// BufRead's exact-consumption semantics leave the reader positioned
// right after the frame's end marker, so the next zstd frame (and the
// joyflag records that follow it) are read straight from the same
// reader.
fn read_zstd_frame(r: &mut impl std::io::BufRead) -> std::io::Result<Vec<u8>> {
    let mut decoder = zstd::stream::read::Decoder::with_buffer(r)?.single_frame();
    let mut out = Vec::new();
    decoder.read_to_end(&mut out)?;
    Ok(out)
}

fn write_zstd_frame(w: impl Write, data: &[u8]) -> std::io::Result<()> {
    let mut encoder = zstd::stream::write::Encoder::new(w, 3)?;
    encoder.write_all(data)?;
    encoder.finish()?;
    Ok(())
}

impl Replay {
    /// The cart-RTC time playback cores must be pinned to (via
    /// `Core::set_rtc_fixed`, before `reset()`): the match clock in
    /// `metadata.ts`, milliseconds since the unix epoch. Live PvP pins every
    /// core to the negotiated match clock and records that same value as
    /// `metadata.ts`, so playback reproduces the live match's RTC reads
    /// exactly — without the pin, RTC-reading games (exe45) diverge.
    pub fn rtc_time(&self) -> std::time::SystemTime {
        std::time::UNIX_EPOCH + std::time::Duration::from_millis(self.metadata.ts)
    }

    /// The recorder's side of the metadata.
    pub fn local_side(&self) -> Option<&metadata::Side> {
        self.metadata.side(self.local_player_index)
    }

    /// The recorder's opponent's side of the metadata.
    pub fn remote_side(&self) -> Option<&metadata::Side> {
        self.metadata.side(1 - self.local_player_index)
    }

    pub fn decode(r: impl std::io::Read) -> Result<Self, DecodeError> {
        let mut r = std::io::BufReader::new(r);
        // Rejects any schema this build doesn't read.
        let (local_player_index, metadata) = read_metadata(&mut r)?;

        let mut rng_seed = [0u8; 16];
        r.read_exact(&mut rng_seed)?;

        let srams = [read_zstd_frame(&mut r)?, read_zstd_frame(&mut r)?];

        // The rest of the file is the shared stream encoding; a
        // truncated tail comes back as is_complete = false with the
        // partial record dropped.
        let stream = stream::Stream::read(&mut r)?;
        Ok(Self {
            is_complete: stream.is_complete,
            metadata,
            local_player_index,
            rng_seed,
            srams,
            inputs: stream.inputs,
        })
    }
}

impl Writer {
    /// Arguments follow the file layout;
    /// `metadata` sides and `srams` are in absolute player order.
    pub fn new(
        mut writer: impl Write + Send + 'static,
        local_player_index: u8,
        metadata: Metadata,
        rng_seed: [u8; 16],
        srams: [&[u8]; 2],
    ) -> std::io::Result<Self> {
        writer.write_all(HEADER)?;
        writer.write_u8(SCHEMA)?;
        writer.write_u8(local_player_index)?;
        writer.write_u8(VERSION.len() as u8)?;
        writer.write_all(VERSION.as_bytes())?;
        let raw_metadata = metadata.encode_to_vec();
        writer.write_u32::<byteorder::LittleEndian>(raw_metadata.len() as u32)?;
        writer.write_all(&raw_metadata[..])?;

        let mut writer = Box::new(writer) as Box<dyn Write + Send>;
        writer.write_all(&rng_seed)?;
        for sram in srams {
            write_zstd_frame(&mut *writer, sram)?;
        }
        writer.flush()?;
        Ok(Writer {
            stream: stream::Writer::new(writer),
        })
    }

    /// Append one confirmed tick's (p1, p2) input pair — absolute
    /// player order, same as [`Replay::inputs`] comes back.
    pub fn write_input(&mut self, inputs: [stream::Input; 2]) -> std::io::Result<()> {
        self.stream.push(inputs)
    }

    pub fn finish(self) -> std::io::Result<()> {
        self.stream.finish()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `Writer::new` wants ownership of an `impl Write + Send + 'static`,
    /// so a plain `Vec` can't be inspected afterwards; share the buffer.
    struct SharedVec(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
    impl std::io::Write for SharedVec {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    fn side(nickname: &str) -> Option<metadata::Side> {
        Some(metadata::Side {
            nickname: nickname.to_owned(),
            game_info: Some(metadata::GameInfo {
                rom_family: "bn6".to_owned(),
                sim_version: Some(SimVersion::new("0.1.0", "0.8.0").into()),
                ..Default::default()
            }),
            ..Default::default()
        })
    }

    fn write_replay(local_player_index: u8) -> Vec<u8> {
        // Keys with high bits set exercise the explicit form, a stylus
        // sample the touch bytes, the repeated pair the previous-tick
        // default.
        let keys = stream::Input::keys;
        let ticks: Vec<[stream::Input; 2]> = vec![
            [keys(0), keys(0)],
            [keys(0x041), keys(0x082)],
            [keys(0x041), keys(0x082)],
            [
                keys(0xfff),
                stream::Input {
                    keys: 0x155,
                    touch: Some((128, 96)),
                },
            ],
            [keys(0), keys(0x300)],
        ];
        let buf = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut w = Writer::new(
            SharedVec(buf.clone()),
            local_player_index,
            Metadata {
                ts: 1_752_000_000_000,
                p1_side: side("alice"),
                p2_side: side("bob"),
                ..Default::default()
            },
            [7u8; 16],
            [&[1, 2, 3], &[4, 5]],
        )
        .unwrap();
        for &keys in ticks.iter() {
            w.write_input(keys).unwrap();
        }
        w.finish().unwrap();
        let bytes = buf.lock().unwrap().clone();
        bytes
    }

    #[test]
    fn roundtrips_inputs_and_header() {
        let replay = Replay::decode(&write_replay(1)[..]).unwrap();
        assert!(replay.is_complete);
        assert_eq!(replay.local_player_index, 1);
        assert_eq!(replay.rng_seed, [7u8; 16]);
        assert_eq!(replay.srams, [vec![1, 2, 3], vec![4, 5]]);
        assert_eq!(replay.metadata.ts, 1_752_000_000_000);
        let keys = stream::Input::keys;
        assert_eq!(
            replay.inputs,
            vec![
                [keys(0), keys(0)],
                [keys(0x041), keys(0x082)],
                [keys(0x041), keys(0x082)],
                [
                    keys(0xfff),
                    stream::Input {
                        keys: 0x155,
                        touch: Some((128, 96)),
                    },
                ],
                [keys(0), keys(0x300)],
            ]
        );
        assert_eq!(replay.local_side().unwrap().nickname, "bob");
        assert_eq!(replay.remote_side().unwrap().nickname, "alice");
        assert_eq!(
            replay.local_side().unwrap().game_info.as_ref().unwrap().sim_version,
            Some(SimVersion::new("0.1.0", "0.8.0").into())
        );
    }

    /// Recordings from before versions were strings still read, their
    /// simulation numbers as the versions they became.
    #[test]
    fn legacy_schema_is_read() {
        let current = write_replay(1);
        let mut metadata = Replay::decode(&current[..]).unwrap().metadata;
        for side in [&mut metadata.p1_side, &mut metadata.p2_side] {
            let info = side.as_mut().unwrap().game_info.as_mut().unwrap();
            info.sim_version = None;
            info.legacy_sim_version = 5 << 16 | 9;
        }
        let raw = metadata.encode_to_vec();

        let version_end = 7 + VERSION.len();
        let current_len = u32::from_le_bytes(current[version_end..version_end + 4].try_into().unwrap()) as usize;
        let mut old = HEADER.to_vec();
        old.extend_from_slice(&[0x1E, 1]);
        old.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        old.extend_from_slice(&raw);
        old.extend_from_slice(&current[version_end + 4 + current_len..]);

        let replay = Replay::decode(&old[..]).unwrap();
        assert!(replay.is_complete);
        assert_eq!(replay.local_player_index, 1);
        assert_eq!(replay.srams, [vec![1, 2, 3], vec![4, 5]]);
        assert_eq!(replay.inputs.len(), 5);
        assert_eq!(
            replay.local_side().unwrap().game_info.as_ref().unwrap().sim_version,
            Some(SimVersion::new("0.6.0", "0.10.0").into())
        );
    }

    #[test]
    fn another_line_is_rejected() {
        let mut bytes = write_replay(0);
        // The major version's digit.
        bytes[7] = b'9';
        let err = Replay::decode(&bytes[..]).err().unwrap();
        assert!(
            matches!(&err, DecodeError::UnsupportedVersion(v) if v.starts_with('9')),
            "{err}"
        );
    }

    #[test]
    fn v1_schema_is_rejected() {
        let mut bytes = write_replay(0);
        bytes[4] = 0x1D;

        let err = Replay::decode(&bytes[..]).err().unwrap();
        assert!(matches!(&err, DecodeError::UnsupportedVersion(v) if v == "1d"), "{err}");
        assert!(err.to_string().contains("unsupported replay version: 1d"), "{err}");
    }

    #[test]
    fn perspective_flips_with_one_byte() {
        // The design invariant the layout exists for: byte 5 is the
        // file's only perspective-dependent content, so overwriting it
        // yields the other player's recording of the same match.
        let mut bytes = write_replay(0);
        let a = Replay::decode(&bytes[..]).unwrap();
        assert_eq!(bytes[5], 0);
        bytes[5] = 1;
        let b = Replay::decode(&bytes[..]).unwrap();

        assert_eq!(b.local_player_index, 1);
        assert_eq!(a.metadata, b.metadata);
        assert_eq!(a.srams, b.srams);
        assert_eq!(a.inputs, b.inputs);
        assert_eq!(a.local_side(), b.remote_side());
        assert_eq!(a.remote_side(), b.local_side());
    }

    /// A pre-0x1D file has no perspective byte, so its metadata length
    /// sits where ours reads `local_player_index` + the low three bytes
    /// of the length. Reading the length before checking the version
    /// picks up the proto's leading tag as its high byte — here 0x08,
    /// `ts`'s field tag, for a demand of 128 MiB out of a 20-byte file.
    /// The version check has to come first, and the whole header has to
    /// be rejected from the bytes alone.
    #[test]
    fn old_schema_is_rejected_before_the_length_is_trusted() {
        let metadata = Metadata {
            ts: 1_752_000_000_000,
            ..Default::default()
        }
        .encode_to_vec();
        assert_eq!(metadata[0], 0x08, "test rests on ts being the leading field");

        let mut old = Vec::new();
        old.extend_from_slice(HEADER);
        old.push(0x1C); // trap-era schema: version, then straight to the length
        old.extend_from_slice(&(metadata.len() as u32).to_le_bytes());
        old.extend_from_slice(&metadata);

        // The length the unchecked read would have believed.
        let would_have_read = u32::from_le_bytes(old[6..10].try_into().unwrap());
        assert!(would_have_read > 100 * 1024 * 1024, "{would_have_read}");

        let err = read_metadata(&mut &old[..]).unwrap_err();
        assert!(matches!(&err, DecodeError::UnsupportedVersion(v) if v == "1c"), "{err}");
        assert!(err.to_string().contains("unsupported replay version: 1c"), "{err}");
    }
}
