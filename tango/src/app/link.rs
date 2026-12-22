//! A match's link, as nettai shows its own: in a corner of the game for
//! the whole match, its bars and the round trip; and, opened from there,
//! its panel: the round trip's last ten seconds as a graph, and the link's
//! and the match's figures, with the frame
//! delay to change or have suggested.

use super::App;
use slint::ComponentHandle;
use std::collections::VecDeque;
use std::time::Duration;
use tango_session::pvp::PvpSession;
use tango_window::{Game, LinkFigures};
use web_time::Instant;

/// How often the link is sampled, and how many samples the graph shows:
/// ten seconds of them.
const EVERY: Duration = Duration::from_millis(100);
const KEPT: usize = 100;

/// How unsteady the round trip is goes by its last three seconds.
const JITTER_OF: usize = 30;

/// The least round trip at the graph's top, in ms, and the step its top
/// goes up by when a sample is above it.
const GRAPH_TOP: u64 = 100;
const GRAPH_STEP: u64 = 50;

/// The slowest round trip plus twice its jitter, in ms, of a link of four
/// bars, three and two (about two, four and six ticks each way); a slower
/// one has one.
const EXCELLENT_MS: f64 = 70.0;
const GOOD_MS: f64 = 135.0;
const FAIR_MS: f64 = 200.0;

#[derive(Clone, Copy)]
struct Sample {
    tps: f32,
    fps_target: f32,
    ping_ms: Option<u64>,
    skew: i32,
    lead: i32,
    depth: u32,
}

impl Sample {
    fn of(fight: &PvpSession) -> Sample {
        let round = fight.round_stats();
        Sample {
            tps: fight.tps(),
            fps_target: fight.fps_target(),
            ping_ms: fight.latency_raw().map(|d| d.as_millis() as u64),
            skew: round.as_ref().map_or(0, |r| r.skew),
            lead: round.as_ref().map_or(0, |r| r.lead),
            depth: round.as_ref().map_or(0, |r| r.depth),
        }
    }
}

/// The link's recent past.
#[derive(Default)]
pub(super) struct Link {
    /// The newest last.
    samples: VecDeque<Sample>,
    taken: Option<Instant>,
}

impl Link {
    /// How unsteady the round trip has been lately: how far its samples are
    /// from their mean, on the mean.
    fn jitter(&self) -> Option<f64> {
        let recent: Vec<f64> = self
            .samples
            .iter()
            .rev()
            .take(JITTER_OF)
            .filter_map(|s| s.ping_ms)
            .map(|ms| ms as f64)
            .collect();
        if recent.len() < 2 {
            return None;
        }
        let mean = recent.iter().sum::<f64>() / recent.len() as f64;
        Some(recent.iter().map(|ms| (ms - mean).abs()).sum::<f64>() / recent.len() as f64)
    }

    /// The graph, as paths in a box 99 wide and 100 tall: its line, the
    /// area under it, and the round trip at its top. The newest sample is
    /// at the right edge, so the graph comes in from the right until it's
    /// full; a run of samples between gaps (no round trip yet) is a line
    /// and an area of its own.
    fn graph(&self) -> (String, String, u64) {
        let pings = || self.samples.iter().map(|s| s.ping_ms);
        let top = pings()
            .flatten()
            .max()
            .map_or(GRAPH_TOP, |max| max.div_ceil(GRAPH_STEP) * GRAPH_STEP)
            .max(GRAPH_TOP);
        let skip = KEPT - self.samples.len();
        let point = |i: usize, ms: u64| ((skip + i) as f64, 100.0 - ms.min(top) as f64 * 100.0 / top as f64);
        let (mut line, mut area) = (String::new(), String::new());
        let mut run: Vec<(f64, f64)> = vec![];
        let mut close = |run: &mut Vec<(f64, f64)>| {
            if let (Some(&(x0, _)), Some(&(x1, _))) = (run.first(), run.last()) {
                for (n, (x, y)) in run.iter().enumerate() {
                    line.push_str(&format!("{} {x} {y:.1} ", if n == 0 { 'M' } else { 'L' }));
                }
                area.push_str(&format!("M {x0} 100 "));
                for (x, y) in run.iter() {
                    area.push_str(&format!("L {x} {y:.1} "));
                }
                area.push_str(&format!("L {x1} 100 Z "));
            }
            run.clear();
        };
        for (i, ping) in pings().enumerate() {
            match ping {
                Some(ms) => run.push(point(i, ms)),
                None => close(&mut run),
            }
        }
        close(&mut run);
        (line.trim_end().to_string(), area.trim_end().to_string(), top)
    }
}

/// How many of four bars a link with this round trip and jitter lights.
fn level(ping_ms: f64, jitter_ms: f64) -> i32 {
    let slow = ping_ms + 2.0 * jitter_ms;
    if slow <= EXCELLENT_MS {
        4
    } else if slow <= GOOD_MS {
        3
    } else if slow <= FAIR_MS {
        2
    } else {
        1
    }
}

impl App {
    /// A match's frame is in: a sample, now and then, and the corner.
    pub(super) fn sample_link(&mut self) {
        let Some(playing) = &mut self.playing else { return };
        let Some(sample) = playing.running_fight().map(Sample::of) else {
            return;
        };
        let now = Instant::now();
        let link = &mut playing.link;
        if link.taken.is_some_and(|at| now - at < EVERY) {
            return;
        }
        link.taken = Some(now);
        link.samples.push_back(sample);
        while link.samples.len() > KEPT {
            link.samples.pop_front();
        }
        self.show_link();
    }

    fn show_link(&self) {
        let Some(playing) = &self.playing else { return };
        let Some(fight) = playing.running_fight() else { return };
        let ui = self.ui.global::<Game>();
        ui.set_link_shown(true);
        ui.set_link_open(self.link_open);
        ui.set_can_suggest(fight.latency_raw().is_some());
        ui.set_frame_delay(fight.frame_delay() as i32);
        let link = &playing.link;
        let Some(last) = link.samples.back().copied() else {
            return;
        };
        let jitter = link.jitter();
        let (graph, graph_area, top) = link.graph();
        // (This side's seat, and its color: red is the first seat, unless
        // the game colors this side red.)
        let first = fight.local_player_index() == 0;
        let by_seat = tango_session::Session::local_game(fight).family.players_colored_by_seat;
        ui.set_link(LinkFigures {
            level: last.ping_ms.map_or(0, |ms| level(ms as f64, jitter.unwrap_or(0.0))),
            ping: last.ping_ms.map_or(-1, |ms| ms as i32),
            jitter: jitter.map_or(-1, |ms| ms.round() as i32),
            skew: last.skew,
            lead: last.lead,
            depth: last.depth as i32,
            tps: format!("{:.1}/{:.0}", last.tps, last.fps_target).into(),
            tps_tone: match last.fps_target > 0.0 {
                false => 0,
                true if last.tps >= last.fps_target - 1.0 => 1,
                true if last.tps >= last.fps_target - 5.0 => 2,
                true => 3,
            },
            graph: graph.into(),
            graph_area: graph_area.into(),
            graph_top: top as i32,
            seat: if first { "P1" } else { "P2" }.into(),
            seat_red: first || !by_seat,
        });
    }

    /// The link's panel opens, or closes.
    pub(super) fn toggle_link(&mut self) {
        self.link_open = !self.link_open;
        self.show_link();
    }

    /// The match's frame delay suggested from its ping.
    pub(super) fn suggest_delay(&mut self) {
        let Some(rtt) = self
            .playing
            .as_ref()
            .and_then(|p| p.running_fight())
            .and_then(|f| f.latency_raw())
        else {
            return;
        };
        self.set_frame_delay(tango_session::pvp::suggest_frame_delay(rtt));
        self.ui
            .global::<Game>()
            .set_frame_delay(self.config.host.frame_delay as i32);
    }
}
