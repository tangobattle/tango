//! When a game's ticks are due.
//!
//! A desktop gives a game a thread, which sleeps from one tick to the next
//! ([`Pacer`]). A page has one thread and is called once a frame of the
//! screen's, to run the ticks that have fallen due by it ([`Cadence`]).

#[cfg(not(target_arch = "wasm32"))]
pub use thread::Pacer;

#[cfg(not(target_arch = "wasm32"))]
mod thread {
    use std::time::{Duration, Instant};

    /// The pace of a thread that runs a game: a frame each `1/fps`, by
    /// deadlines that don't drift. Fallen far behind (a debugger, a
    /// laptop's lid), it starts again from now rather than run to catch up.
    pub struct Pacer {
        next: Instant,
    }

    impl Pacer {
        const RESYNC_AFTER: Duration = Duration::from_millis(250);

        /// For the thread it is made on.
        pub fn new() -> Pacer {
            #[cfg(target_os = "macos")]
            if let Err(code) = crate::platform::wake_on_time() {
                log::warn!("the game's thread may wake late: {code}");
            }
            Pacer { next: Instant::now() }
        }

        pub fn wait(&mut self, fps: f32) {
            let fps = if fps > 0.0 { fps } else { 60.0 };
            self.next += Duration::from_secs_f64(1.0 / fps as f64);
            let now = Instant::now();
            if self.next > now {
                std::thread::sleep(self.next - now);
            } else if now - self.next > Pacer::RESYNC_AFTER {
                self.next = now;
            }
        }
    }
}

/// How many ticks are due at each of the screen's frames.
///
/// A game's rate is never quite the screen's: at 59.73 a second on a screen
/// of 60, a frame in 218 has none, and its picture stays for two. Around
/// that frame a tick falls due just as a frame comes, and the least
/// unevenness in when the frames are told would have it miss one frame and
/// be the second of the next, over and over: pictures held too long and
/// pictures never seen, several to a second. So the tick a frame usually
/// has may come a little early, one more than usual may not; and once a
/// frame has gone without, it is a whole tick from the edge again.
#[cfg(any(target_arch = "wasm32", test))]
pub struct Cadence {
    last_ms: f64,
    /// Ticks owed.
    owed: f64,
    /// How long a frame is, evened out; and what that comes to in ticks.
    interval_ms: f64,
    step: f64,
    /// Ticks run in this frame, and frames since the last that had one.
    run: u32,
    since: u32,
}

#[cfg(any(target_arch = "wasm32", test))]
impl Cadence {
    /// How early a frame's usual tick may be, in ticks: more than the
    /// frames' times are ever off by.
    const EARLY: f64 = 0.2;
    /// How much lost time is made up: a stall longer than this is dropped,
    /// not raced through.
    const MAX_CATCHUP_MS: f64 = 250.0;
    /// The most a frame is, and not a stall.
    const LONGEST_MS: f64 = 100.0;

    pub fn new(now_ms: f64) -> Cadence {
        Cadence {
            last_ms: now_ms,
            owed: 0.0,
            interval_ms: 1000.0 / 60.0,
            step: 0.0,
            run: 0,
            since: 0,
        }
    }

    /// A frame at `at_ms`, of a game at `fps`: the time since the last one.
    pub fn frame(&mut self, at_ms: f64, fps: f64) -> f64 {
        // (A frame's own time can be a little before a call that came
        // between two.)
        let elapsed = (at_ms - self.last_ms).clamp(0.0, Cadence::MAX_CATCHUP_MS);
        self.last_ms = self.last_ms.max(at_ms);
        // (What couldn't be run isn't owed forever: one long stall would
        // be a fast-forward for good.)
        self.owed = self.owed.min(1.0);
        self.owed += elapsed * fps / 1000.0;
        if elapsed < Cadence::LONGEST_MS {
            self.interval_ms += (elapsed - self.interval_ms) / 16.0;
        }
        self.step = self.interval_ms * fps / 1000.0;
        self.run = 0;
        self.since += 1;
        elapsed
    }

    /// Whether there is one more tick for this frame. It is taken as run.
    pub fn take(&mut self) -> bool {
        // The usual: so many ticks to a frame, or a tick each so many
        // frames.
        let usual = if self.run > 0 {
            f64::from(self.run) < self.step.round()
        } else {
            f64::from(self.since) * self.step >= 1.0 - self.step / 2.0
        };
        if self.owed < if usual { 1.0 - Cadence::EARLY } else { 1.0 } {
            return false;
        }
        self.owed -= 1.0;
        self.run += 1;
        self.since = 0;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Cadence;
    use std::collections::BTreeMap;

    const FPS: f64 = 59.7275;

    /// A minute of a game on a screen of `hz`, whose frames are told up to
    /// `noise` of a frame late: how many frames each picture stayed for, how many
    /// ticks ran in a frame that had one already, and the ticks in all.
    fn minute(hz: f64, noise: f64) -> (BTreeMap<u32, u32>, u32, u32) {
        let mut cadence = Cadence::new(0.0);
        let (mut held, mut unseen, mut ticks, mut stayed) = (BTreeMap::new(), 0, 0, 0);
        let mut random = 1u32;
        for frame in 1..=(hz * 60.0) as u32 {
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            let late = f64::from(random >> 16) / 65536.0 * noise * 1000.0 / hz;
            cadence.frame(f64::from(frame) * 1000.0 / hz + late, FPS);
            stayed += 1;
            let mut run = 0;
            while cadence.take() {
                run += 1;
            }
            if run > 0 {
                *held.entry(stayed).or_default() += 1;
                stayed = 0;
                unseen += run - 1;
                ticks += run;
            }
        }
        (held, unseen, ticks)
    }

    /// Every picture is seen, for one frame of the screen's (or two, at
    /// 120), and one in each beat of the two rates for one frame more.
    #[test]
    fn pictures_come_evenly_on_a_faster_screen() {
        for (hz, usual) in [(60.0, 1), (59.94, 1), (120.0, 2), (240.0, 4)] {
            for noise in [0.0, 0.05, 0.2] {
                let (held, unseen, ticks) = minute(hz, noise);
                let over: u32 = held.iter().filter(|(&f, _)| f != usual).map(|(_, n)| n).sum();
                let beats = (60.0 * (hz - FPS * f64::from(usual)).abs()).ceil() as u32;
                assert!(
                    held.keys().all(|&f| f == usual || f == usual + 1),
                    "{hz} Hz, {noise} late: {held:?}"
                );
                assert!(over <= beats + 1, "{hz} Hz, {noise} late: {held:?}, {beats} beats");
                assert_eq!(unseen, 0, "{hz} Hz, {noise} late");
                assert!((3582..=3585).contains(&ticks), "{hz} Hz, {noise} late: {ticks} ticks");
            }
        }
    }

    /// On any screen the game keeps its own time.
    #[test]
    fn a_minute_is_a_minute_on_any_screen() {
        for hz in [24.0, 30.0, 50.0, 75.0, 90.0, 144.0, 165.0, 360.0] {
            let (_, _, ticks) = minute(hz, 0.1);
            assert!((3581..=3585).contains(&ticks), "{hz} Hz: {ticks} ticks");
        }
    }

    /// A long stall is dropped, but for what one frame makes up.
    #[test]
    fn a_stall_is_not_raced_through() {
        let mut cadence = Cadence::new(0.0);
        cadence.frame(10_000.0, FPS);
        let mut run = 0;
        while cadence.take() {
            run += 1;
        }
        assert_eq!(run, 14);
        // Stopped partway, the rest is let go of.
        cadence.frame(20_000.0, FPS);
        assert!(cadence.take());
        cadence.frame(20_016.7, FPS);
        assert!(cadence.take() && !cadence.take());
    }
}
