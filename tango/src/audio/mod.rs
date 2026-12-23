//! Application-side audio: the output device that plays the active
//! session's stream (`audial` holds the one playing), which stays as
//! sessions come and go.

pub mod output;

pub use tango_session::audio::{Source, Stream, NUM_CHANNELS, SAMPLES};

/// Stable session-facing mix rate. Device-native rate changes are
/// handled at the output device, so a hotplug never invalidates a
/// running session's resampler.
pub const MIX_SAMPLE_RATE: u32 = 48_000;
