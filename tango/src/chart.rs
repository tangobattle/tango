//! A match's HP over time, as the Replays screen draws it: round by round,
//! each a share of the width as long as it ran, both players' HP traced
//! across it, the custom screen's spells shaded, and the chips used
//! ticked under it.
//!
//! The traces are SVG path commands in a 1000 by 100 box (HP grows
//! upward); the shaded spans are fractions of the round.

use crate::t;
use tango_match::analysis::{BattleOutcome, MatchStats};
use tango_ui::{ChartRound, ChartSpan};
use unic_langid::LanguageIdentifier;

const WIDE: f32 = 1000.0;
const TALL: f32 = 100.0;

/// The match's rounds, drawn. `total` is the recording's length, which
/// fixes where the last round ends however much of the match is analyzed
/// yet.
pub fn rounds(lang: &LanguageIdentifier, stats: &MatchStats, total: Option<u32>) -> (Vec<ChartRound>, u16) {
    let max_hp = stats.hp.iter().map(|p| p.local.max(p.remote)).max().unwrap_or(0).max(1);
    let setup = stats.has_setup();
    let mut out = vec![];
    if setup {
        // (Before round 1: the setup, a section with nothing to trace.)
        let start = stats.rounds[0].start;
        out.push(ChartRound {
            weight: start as f32,
            title: t!(lang, "replays-export-setup").into(),
            ..Default::default()
        });
    }
    for i in 0..stats.rounds.len() {
        let title = t!(lang, "session-results-round", number = (i + 1) as i64);
        let outcome = match stats.rounds[i].outcome.map(|(_, o)| o) {
            None => 0,
            Some(BattleOutcome::Win) => 1,
            Some(BattleOutcome::Loss) => 2,
            Some(BattleOutcome::Draw) => 3,
        };
        let Some((start, end)) = stats.round_span(i, total) else {
            continue;
        };
        let span = (end - start).max(1) as f32;
        let x_of = |tick: u32| (tick.saturating_sub(start) as f32 / span).clamp(0.0, 1.0);
        // (The analysis runs past the recording's end; the last round
        // keeps what follows its start, pinned to its right edge.)
        let last = i + 1 == stats.rounds.len();
        let within = |tick: u32| tick >= start && (tick < end || last);
        let points: Vec<(f32, f32, f32)> = stats
            .hp
            .iter()
            .filter(|p| within(p.tick))
            .map(|p| {
                (
                    x_of(p.tick),
                    p.local as f32 / max_hp as f32,
                    p.remote as f32 / max_hp as f32,
                )
            })
            .collect();
        let customs = stats
            .custom
            .iter()
            .filter(|&&(a, _)| within(a))
            .map(|&(a, b)| {
                let x = x_of(a);
                ChartSpan {
                    x,
                    w: (x_of(b) - x).max(0.0),
                }
            })
            .collect();
        let uses = |side: usize| {
            ticks(
                stats.chip_uses[side]
                    .iter()
                    .filter(|&&(tick, _)| within(tick))
                    .map(|&(tick, _)| x_of(tick)),
            )
        };
        out.push(ChartRound {
            weight: span,
            title: title.into(),
            outcome,
            you: trace(points.iter().map(|&(x, you, _)| (x, you))).into(),
            them: trace(points.iter().map(|&(x, _, them)| (x, them))).into(),
            you_uses: uses(0).into(),
            them_uses: uses(1).into(),
            customs: crate::build_view::list(customs),
        });
    }
    (out, max_hp)
}

/// What the chart has at `x` (a fraction) across its `at`th section, as
/// [`rounds`] lays them out: the time into the match, and both players'
/// HP as last read there.
pub fn readout(lang: &LanguageIdentifier, stats: &MatchStats, total: Option<u32>, at: usize, x: f32) -> Option<String> {
    let i = at.checked_sub(stats.has_setup() as usize)?;
    let (start, end) = stats.round_span(i, total)?;
    let tick = start + ((end - start) as f32 * x.clamp(0.0, 1.0)) as u32;
    let point = stats.hp.iter().take_while(|p| p.tick <= tick).last()?;
    let secs = tick / 60;
    Some(format!(
        "{}:{:02}   {} {}   {} {}",
        secs / 60,
        secs % 60,
        t!(lang, "play-you"),
        point.local,
        t!(lang, "play-opponent"),
        point.remote
    ))
}

/// HP held between readings and stepping at each: a stair, as SVG.
/// Readings closer together than the box can show are one.
fn trace(points: impl Iterator<Item = (f32, f32)>) -> String {
    let mut out = String::new();
    let mut last: Option<(f32, f32)> = None;
    let mut count = 0;
    for (x, hp) in points {
        count += 1;
        let (x, y) = (
            (x * WIDE * 10.0).round() / 10.0,
            ((1.0 - hp) * TALL * 10.0).round() / 10.0,
        );
        match last {
            None => out.push_str(&format!("M {x} {y}")),
            Some((_, ly)) if ly == y => {
                last = Some((x, y));
                continue;
            }
            Some(_) => out.push_str(&format!(" H {x} V {y}")),
        }
        last = Some((x, y));
    }
    // (The trace runs on to the last reading's place.)
    if let Some((x, _)) = last {
        out.push_str(&format!(" H {x}"));
    }
    // (One reading draws nothing worth drawing.)
    if count < 2 {
        return String::new();
    }
    out
}

/// A tick at each place, as SVG, in a box 1000 wide and 10 tall.
fn ticks(places: impl Iterator<Item = f32>) -> String {
    places
        .map(|x| format!("M {} 0 V 10", (x * WIDE * 10.0).round() / 10.0))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::Model as _;
    use tango_match::analysis::{HpPoint, Round};

    #[test]
    fn rounds_share_the_width_by_length_and_trace_steps() {
        let lang: LanguageIdentifier = "en-US".parse().unwrap();
        let stats = MatchStats {
            hp: vec![
                HpPoint {
                    tick: 0,
                    local: 100,
                    remote: 100,
                },
                HpPoint {
                    tick: 50,
                    local: 60,
                    remote: 100,
                },
                HpPoint {
                    tick: 100,
                    local: 60,
                    remote: 0,
                },
                HpPoint {
                    tick: 100,
                    local: 100,
                    remote: 100,
                },
                HpPoint {
                    tick: 300,
                    local: 0,
                    remote: 100,
                },
            ],
            custom: vec![(0, 10)],
            chip_uses: [vec![(40, 1)], vec![]],
            rounds: vec![
                Round {
                    start: 0,
                    outcome: Some((100, BattleOutcome::Win)),
                },
                Round {
                    start: 100,
                    outcome: Some((300, BattleOutcome::Loss)),
                },
            ],
        };
        let (rounds, max) = super::rounds(&lang, &stats, Some(300));
        assert_eq!(max, 100);
        assert_eq!(rounds.len(), 2);
        assert_eq!((rounds[0].weight, rounds[1].weight), (100.0, 200.0));
        assert_eq!((rounds[0].outcome, rounds[1].outcome), (1, 2));
        assert_eq!(rounds[0].you.as_str(), "M 0 0 H 500 V 40 H 500");
        assert_eq!(rounds[0].you_uses.as_str(), "M 400 0 V 10");
        assert_eq!(rounds[0].customs.iter().next().map(|s| s.w), Some(0.1));
    }
}
