//! The default output device, which `audial` keeps open whatever becomes of
//! it.
//!
//! Sessions always produce stereo i16 at [`audio::MIX_SAMPLE_RATE`]; here
//! that stable mix is converted to the device's sample rate. This keeps a
//! live session valid when the OS moves the default route to a device with a
//! different native rate.

use crate::audio;

/// Play `source` on the default device, or on one that comes.
pub fn open(source: audio::LateBinder) -> std::io::Result<audial::Output> {
    audial::Output::open(Some(audio::SAMPLES as u32), move |rate| {
        let mut resampler = Resampler::new(source.clone(), rate);
        move |frames: &mut [[f32; audio::NUM_CHANNELS]]| resampler.fill(frames)
    })
}

struct Resampler<S> {
    source: S,
    source_buf: Vec<[i16; audio::NUM_CHANNELS]>,
    source_index: usize,
    current: [f32; audio::NUM_CHANNELS],
    next: [f32; audio::NUM_CHANNELS],
    phase: f64,
    source_step: f64,
    initialized: bool,
}

impl<S: audio::Source> Resampler<S> {
    fn new(source: S, output_sample_rate: u32) -> Self {
        Self {
            source,
            source_buf: Vec::new(),
            source_index: 0,
            current: [0.0; audio::NUM_CHANNELS],
            next: [0.0; audio::NUM_CHANNELS],
            phase: 0.0,
            source_step: audio::MIX_SAMPLE_RATE as f64 / output_sample_rate as f64,
            initialized: false,
        }
    }

    fn pull_source_frame(&mut self) -> [f32; audio::NUM_CHANNELS] {
        if self.source_index >= self.source_buf.len() {
            self.source_buf.resize(audio::SAMPLES, [0; audio::NUM_CHANNELS]);
            let filled = self.source.fill(&mut self.source_buf).min(self.source_buf.len());
            self.source_buf[filled..].fill([0; audio::NUM_CHANNELS]);
            self.source_index = 0;
        }

        let frame = self.source_buf[self.source_index];
        self.source_index += 1;
        [frame[0] as f32 / 32768.0, frame[1] as f32 / 32768.0]
    }

    /// Linear conversion is intentionally stateful across callbacks:
    /// callback quantum changes do not introduce a phase discontinuity.
    fn next_output_frame(&mut self) -> [f32; audio::NUM_CHANNELS] {
        if !self.initialized {
            self.current = self.pull_source_frame();
            self.next = self.pull_source_frame();
            self.initialized = true;
        }

        let phase = self.phase as f32;
        let frame = [
            self.current[0] + (self.next[0] - self.current[0]) * phase,
            self.current[1] + (self.next[1] - self.current[1]) * phase,
        ];

        self.phase += self.source_step;
        while self.phase >= 1.0 {
            self.current = self.next;
            self.next = self.pull_source_frame();
            self.phase -= 1.0;
        }

        frame
    }

    fn fill(&mut self, frames: &mut [[f32; audio::NUM_CHANNELS]]) {
        for frame in frames {
            *frame = self.next_output_frame();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Ramp {
        next: i16,
    }

    impl audio::Source for Ramp {
        fn fill(&mut self, buf: &mut [[i16; audio::NUM_CHANNELS]]) -> usize {
            for frame in buf.iter_mut() {
                *frame = [self.next, -self.next];
                self.next = self.next.saturating_add(1_000);
            }
            buf.len()
        }
    }

    #[test]
    fn resampling_phase_is_continuous_across_callbacks() {
        let mut resampler = Resampler::new(Ramp { next: 0 }, 96_000);
        let mut first = [[0.0_f32; 2]; 3];
        let mut second = [[0.0_f32; 2]; 2];
        resampler.fill(&mut first);
        resampler.fill(&mut second);

        let expected = [0.0, 500.0, 1_000.0, 1_500.0, 2_000.0].map(|sample| sample / 32768.0);
        for (actual, expected) in first.iter().chain(&second).zip(expected) {
            assert!((actual[0] - expected).abs() < 1.0e-6);
        }
    }
}
