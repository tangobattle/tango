//! A replay's bar by the pointer (a press goes there, a drag runs through
//! it, the pointer resting on it shows the picture there), its rounds by
//! the keys, the clip marked on it, and each side's buttons shown over it.

use super::running::Playing;
use super::App;
use crate::session::image_of;
use slint::ComponentHandle;
use tango_session::replay::ReplaySession;
use tango_window::Game;

/// What the pointer is doing with a replay's bar, and the clip marked.
#[derive(Default)]
pub(super) struct Scrub {
    /// Dragged to, and whether the replay played before the press.
    drag: Option<u32>,
    resume: bool,
    /// The drag's picture has gone to the nearest keyframes.
    blitted: bool,
    /// Where the pointer rests on the bar, and the keyframe shown there.
    hover: Option<u32>,
    thumb: Option<u32>,
    pub(super) clip_in: Option<u32>,
    pub(super) clip_out: Option<u32>,
}

/// An end of the clip.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mark {
    In,
    Out,
}

impl Scrub {
    /// A drag is on that the replay plays on from.
    pub(super) fn resumes(&self) -> bool {
        self.drag.is_some() && self.resume
    }
}

impl Playing {
    fn replay(&self) -> Option<&ReplaySession> {
        self.running.as_replay()
    }
}

impl App {
    /// The pointer on a replay's bar: `kind` as `Game.scrub` says it.
    pub(super) fn scrub(&mut self, kind: i32, at: f32) {
        let Some(playing) = &mut self.playing else { return };
        let Some(replay) = playing.running.as_replay() else {
            return;
        };
        if replay.is_booting() {
            return;
        }
        let total = replay.total_ticks();
        // (Only as far as can be gone to yet.)
        let tick = ((at.clamp(0.0, 1.0) * total as f32).round() as u32).min(replay.prefetch_progress());
        let scrub = &mut playing.scrub;
        match kind {
            0 => scrub.hover = Some(tick),
            1 | 2 => {
                let press = scrub.drag.is_none();
                if press {
                    scrub.resume = !replay.is_paused() || replay.seek_will_resume();
                    replay.set_paused(true);
                }
                scrub.drag = Some(tick);
                scrub.hover = None;
                // (A press shows the very frame, or none; a drag the
                // nearest it has.)
                let blitted = match press {
                    true => replay.scrub_preview_exact(tick),
                    false => replay.scrub_preview(tick, scrub.blitted),
                };
                scrub.blitted |= blitted;
            }
            3 => {
                if scrub.drag.take().is_some() {
                    replay.seek_to(tick, scrub.resume);
                }
                scrub.resume = false;
                scrub.blitted = false;
                scrub.hover = Some(tick);
            }
            _ => scrub.hover = None,
        }
        self.show_thumb();
        self.show_bar();
    }

    /// The picture where the pointer rests on the bar.
    fn show_thumb(&mut self) {
        let Some(playing) = &mut self.playing else { return };
        let ui = self.ui.global::<Game>();
        let Some(hover) = playing.scrub.hover else {
            ui.set_hover(-1.0);
            return;
        };
        let Some(replay) = playing.running.as_replay() else {
            return;
        };
        let total = replay.total_ticks().max(1);
        ui.set_hover(hover as f32 / total as f32);
        ui.set_hover_time(super::replays::format_tick(hover).into());
        let Some(snap) = replay.nearest_snapshot(hover) else {
            return;
        };
        if playing.scrub.thumb == Some(snap.frame_index()) {
            return;
        }
        let (width, height) = tango_session::Session::frame_size(replay);
        if let Some(image) = image_of(snap.local_framebuffer(), width, height) {
            ui.set_thumb(image);
            playing.scrub.thumb = Some(snap.frame_index());
        }
    }

    /// The round before the one playing (or its start), or the next.
    pub(super) fn jump_round(&mut self, forward: bool) {
        let Some(replay) = self.playing.as_ref().and_then(|p| p.replay()) else {
            return;
        };
        if replay.is_booting() {
            return;
        }
        let now = replay.pending_seek_target().unwrap_or(replay.current_tick());
        let rounds = replay.round_boundaries();
        let target = match forward {
            true => rounds
                .iter()
                .copied()
                .find(|&tick| tick > now && tick <= replay.prefetch_progress()),
            false => {
                // (A moment into a round goes back to its start; at its
                // start, to the one before.)
                let passed: Vec<u32> = rounds.iter().copied().filter(|&tick| tick <= now).collect();
                match passed.as_slice() {
                    [] => (now > 0).then_some(0),
                    [.., last] if now - last > 60 => Some(*last),
                    [.., before, _] => Some(*before),
                    [_] => Some(0),
                }
            }
        };
        if let Some(target) = target {
            replay.seek_to(target, !replay.is_paused() || replay.seek_will_resume());
        }
        self.show_bar();
    }

    /// Mark where the clip starts or ends: where the replay is.
    pub(super) fn mark_clip(&mut self, mark: Mark) {
        let Some(playing) = &mut self.playing else { return };
        let Some(replay) = playing.running.as_replay() else {
            return;
        };
        let now = replay.pending_seek_target().unwrap_or(replay.current_tick());
        let scrub = &mut playing.scrub;
        match mark {
            Mark::In => {
                scrub.clip_in = Some(now);
                if scrub.clip_out.is_some_and(|end| end <= now) {
                    scrub.clip_out = None;
                }
            }
            Mark::Out => {
                scrub.clip_out = Some(now);
                if scrub.clip_in.is_some_and(|start| start >= now) {
                    scrub.clip_in = None;
                }
            }
        }
        self.show_clip();
        self.show_bar();
    }

    pub(super) fn clear_clip(&mut self) {
        let Some(playing) = &mut self.playing else { return };
        playing.scrub.clip_in = None;
        playing.scrub.clip_out = None;
        self.show_clip();
    }

    pub(super) fn show_clip(&self) {
        let Some(playing) = &self.playing else { return };
        let Some(replay) = playing.replay() else { return };
        let total = replay.total_ticks().max(1) as f32;
        let ui = self.ui.global::<Game>();
        let at = |tick: Option<u32>| tick.map_or(-1.0, |tick| tick as f32 / total);
        ui.set_clip_in(at(playing.scrub.clip_in));
        ui.set_clip_out(at(playing.scrub.clip_out));
    }

    /// The clip marked, to render: the replay's file, the span, the
    /// picture to start it from, its rounds, and whose side shows.
    pub(super) fn clip(&self) -> Option<super::replays::ClipSpan> {
        let playing = self.playing.as_ref()?;
        let replay = playing.replay()?;
        let (start, end) = (playing.scrub.clip_in?, playing.scrub.clip_out?);
        Some(super::replays::ClipSpan {
            replay: playing.path.clone()?,
            start,
            end,
            snapshot: replay.clip_start_capture(start),
            round_marks: replay.round_boundaries(),
            swap_sides: replay.swap_perspective(),
        })
    }

    /// The buttons each side holds, shown over a replay or not.
    pub(super) fn toggle_inputs(&mut self) {
        self.config.host.show_replay_inputs ^= true;
        self.config.changed("show_replay_inputs");
        self.config.save(&crate::library::STORAGE);
        self.show_inputs();
    }

    /// 2× while either side's custom screen is open, or not.
    pub(super) fn toggle_speedup(&mut self) {
        self.config.host.replay_custom_screen_speedup ^= true;
        self.config.changed("replay_custom_screen_speedup");
        self.config.save(&crate::library::STORAGE);
        let on = self.config.host.replay_custom_screen_speedup;
        if let Some(replay) = self.playing.as_ref().and_then(|p| p.replay()) {
            replay.set_custom_screen_speedup(on);
        }
        self.ui.global::<Game>().set_speedup(on);
    }

    /// Each side's buttons at the frame shown, over the replay.
    pub(super) fn show_inputs(&self) {
        let ui = self.ui.global::<Game>();
        let shown = self.config.host.show_replay_inputs;
        ui.set_inputs(shown);
        if !shown {
            return;
        }
        let Some(playing) = &self.playing else { return };
        let Some(replay) = playing.replay() else { return };
        let now = playing
            .scrub
            .drag
            .or(replay.pending_seek_target())
            .unwrap_or(replay.current_tick());
        let (mut left, mut right) = replay.input_at(now);
        let (mut left_name, mut right_name) = replay.nicknames();
        if replay.swap_perspective() {
            std::mem::swap(&mut left, &mut right);
            std::mem::swap(&mut left_name, &mut right_name);
        }
        let bits = |keys: u16| -> Vec<bool> { (0..13).map(|bit| keys & (1 << bit) != 0).collect() };
        let same = |model: slint::ModelRc<bool>, keys: &[bool]| {
            use slint::Model;
            model.row_count() == keys.len() && model.iter().zip(keys).all(|(a, b)| a == *b)
        };
        let (left, right) = (bits(left), bits(right));
        if !same(ui.get_keys_left(), &left) {
            ui.set_keys_left(crate::build_view::list(left));
        }
        if !same(ui.get_keys_right(), &right) {
            ui.set_keys_right(crate::build_view::list(right));
        }
        ui.set_name_left(left_name.into());
        ui.set_name_right(right_name.into());
        let ds = tango_session::Session::local_game(replay).pvp.keys_mask()
            & (tango_match::keys::X | tango_match::keys::Y)
            != 0;
        ui.set_inputs_ds(ds);
    }

    /// The pointer moved over a replay: its bar comes up.
    pub(super) fn replay_pointer(&mut self) {
        if self
            .playing
            .as_ref()
            .is_some_and(|p| p.replay().is_some() && !p.menu_open())
        {
            self.show_bar();
        }
    }

    /// A replay's bar is going: unless the pointer or the keys are on it.
    pub(super) fn bar_may_hide(&self) -> bool {
        self.playing
            .as_ref()
            .is_none_or(|p| p.scrub.hover.is_none() && p.scrub.drag.is_none() && !p.bar_in_use())
    }
}
