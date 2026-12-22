//! A game running, or a replay: starting it, its pictures, the keys and
//! pads that play it (or move through it), and Tango's menu over it.

use super::{with, App, Ask, Over, Pick};
use crate::bindings::{self, Button, Held, PadButton};
use crate::build_view;
use crate::config::{DsPrimaryScreen, DsScreenStacking, OpponentView};
use crate::nav::Key;
use crate::session::{self, Kind, Presentation, Running};
use crate::t;
use i_slint_backend_winit::winit;
use slint::{ComponentHandle, Image, Model};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use tango_match::screens::{Arrangement, Stacking};
use tango_session::Priming;
use tango_ui::Part;
use tango_ui::{Control, PickRow, Screen, Shell, Theme};
use tango_window::Game;
use web_time::Instant;

/// How long the word on reaching the menu stays as a game starts.
const TIP_FOR: Duration = Duration::from_secs(4);

/// How much faster the speed-up runs a game.
const FAST: f32 = 4.0;

/// The least time from one picture of the game made for the window to the
/// next: sped up, a game makes frames faster than a screen shows them.
const PICTURE_GAP: Duration = Duration::from_micros(8_333);

/// The least pause after a picture is made, for the window to draw it.
/// Sped up, a DS game's frames came one after another, which left the
/// window no turn to draw: the picture stuck while the game ran on.
const DRAW_ROOM: Duration = Duration::from_millis(4);

/// A replay's speeds, and how far a jump goes in it (5 seconds).
const SPEEDS: [f32; 4] = [0.5, 1.0, 2.0, 4.0];
const JUMP: u32 = 300;

/// How long a replay's bar stays after it was last used, playing.
const BAR_FOR: Duration = Duration::from_secs(3);

/// How long the app stays, quitting from a lobby: its connection says that
/// it closes once the other side has what it was sent, a round trip and a
/// little more.
const LOBBY_CLOSES: Duration = Duration::from_millis(400);

/// The height of training's bar (`TrainingBar`), which the pictures go
/// above.
const TRAINING_BAR: f32 = 48.0;

/// What a key of training's does.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Does {
    /// What this control of the bar does.
    Press(Control),
    /// A step of the speed, down (-1) or up.
    Speed(i32),
}

/// Training's keys: each one's name on its cap and what it does, unless it
/// is one that plays the game.
const TRAINING_KEYS: [(&str, &str, Does); 6] = [
    ("KeyP", "P", Does::Press(Control::BarPlay)),
    ("Period", ".", Does::Press(Control::BarStep)),
    ("Minus", "-", Does::Speed(-1)),
    ("Equal", "=", Does::Speed(1)),
    ("Tab", "Tab", Does::Press(Control::BarSwap)),
    ("KeyV", "V", Does::Press(Control::BarView)),
];

/// A game being played.
pub(super) struct Playing {
    pub(super) running: Running,
    /// Which of the games begun it is: a wake from one gone is let go.
    seq: u64,
    held: Held,
    menu: bool,
    fast: bool,
    /// The pointer over a DS's touch screen: where (kept inside it), and
    /// whether it is truly over it; and whether it is pressed on it.
    hover: Option<((u16, u16), bool)>,
    touching: bool,
    tip: slint::Timer,
    /// The picture's place in the window's units, and the frame's size.
    placed: (f32, f32),
    native: (u32, u32),
    /// The speed of a replay or of training, as a place in `SPEEDS`; and
    /// what hides a replay's bar.
    speed: usize,
    bar: slint::Timer,
    /// A replay was playing, as last seen: one that stops at its end has
    /// run out.
    was_playing: bool,
    /// A match's builds beside it, 0 mine and 1 the opponent's: which
    /// show, and the tab each is on; and the drawer the keys went to, if
    /// they went to the drawers rather than the game.
    shown: [bool; 2],
    pub(super) setup_tabs: [Option<crate::build_view::Tab>; 2],
    setup: Option<usize>,
    /// A replay: its bar by the pointer and its clip; and its file.
    pub(super) scrub: super::scrub::Scrub,
    pub(super) path: Option<std::path::PathBuf>,
    /// A match's measures, as they went.
    pub(super) link: super::link::Link,
    /// The priming walk holding the game up and when it was first seen;
    /// and what counts its seconds while it does.
    prime: Option<(Priming, Instant)>,
    prime_clock: slint::Timer,
    /// The keys walk the controls on the bar of a replay or of training;
    /// and the pointer is on a replay's.
    on_bar: bool,
    pointed: bool,
}

impl Playing {
    pub(super) fn menu_open(&self) -> bool {
        self.menu
    }

    /// Whether a replay's bar is in use: the pointer or the keys on it.
    pub(super) fn bar_in_use(&self) -> bool {
        self.on_bar || self.pointed
    }

    /// Whether it has a bar along the bottom to run it from.
    fn has_bar(&self) -> bool {
        matches!(self.running.kind, Kind::Replay | Kind::Training)
    }

    /// Its speed, as a place in `SPEEDS`.
    pub(super) fn speed(&self) -> usize {
        self.speed
    }

    pub(super) fn set_speed(&mut self, speed: usize) {
        self.speed = speed.min(SPEEDS.len() - 1);
        self.push_speed();
    }

    /// Run at the speed set, or at the speed-up's while that is held.
    fn push_speed(&self) {
        let speed = if self.fast { FAST } else { SPEEDS[self.speed] };
        self.running.session().set_speed(speed);
    }

    /// The match being fought, if it is one.
    #[cfg(desktop)]
    pub(super) fn kind(&self) -> Kind {
        self.running.kind
    }

    pub(super) fn running_fight(&self) -> Option<&tango_session::pvp::PvpSession> {
        self.running.as_fight()
    }
}

impl App {
    /// Start a game with the save chosen.
    pub(super) fn play(&mut self, kind: Kind) {
        if self.playing.is_some() || !matches!(self.over, Over::Nothing) {
            return;
        }
        let Some(model) = &self.library.model else { return };
        let library = &self.library;
        let started = match kind {
            Kind::Solo => session::solo(&library.catalog, &self.config.library, &self.audio, &library.selection),
            Kind::Replay | Kind::Fight => return,
            Kind::Training => {
                // (The save as it is read, its checksums made right: what a
                // fight would send.)
                let snapshot = tango_gamesupport_common_dataview::model::session_sram(model.save.as_ref());
                session::training(
                    &library.catalog,
                    &self.config.library,
                    &self.audio,
                    &library.selection,
                    &snapshot,
                    self.config.host.opponent_view != OpponentView::Off,
                )
            }
        };
        match started {
            Ok(running) => self.begin(running),
            Err(e) => {
                log::error!("the game didn't start: {e}");
                let lang = &self.config.language;
                let title = t!(lang, "session-failed");
                self.tell(title, e.to_string());
            }
        }
    }

    pub(super) fn begin(&mut self, running: Running) {
        self.games_begun += 1;
        let seq = self.games_begun;
        let session = running.session();
        let wake = session.wake();
        let lang = &self.config.language;
        let ui = self.ui.global::<Game>();
        let game = session.local_game();
        ui.set_title(tango_library::game::display_name(lang, game).into());
        ui.set_training(running.kind == Kind::Training);
        ui.set_replay(running.kind == Kind::Replay);
        ui.set_fight(running.kind == Kind::Fight);
        ui.set_paused(false);
        ui.set_booting(session.priming().is_some());
        ui.set_waiting(false);
        ui.set_reconnecting(false);
        ui.set_frame_delay(self.config.host.frame_delay as i32);
        ui.set_marks(Default::default());
        ui.set_hover(-1.0);
        ui.set_clip_in(-1.0);
        ui.set_clip_out(-1.0);
        ui.set_speedup(self.config.host.replay_custom_screen_speedup);
        if let Some(replay) = running.as_replay() {
            replay.set_custom_screen_speedup(self.config.host.replay_custom_screen_speedup);
        }
        ui.set_swapped(false);
        ui.set_link_shown(false);
        ui.set_link(Default::default());
        ui.set_menu(false);
        ui.set_fast(false);
        ui.set_picture(Image::default());
        ui.set_other(Image::default());
        let backdrop = match self.config.host.hide_emulator_border {
            true => None,
            false => session::backdrop(game),
        };
        ui.set_backdrop(backdrop.unwrap_or_default());
        session.set_displayed_screens(arrangement(&self.config).presented_mask(&session.screen_layout()));
        let tip = slint::Timer::default();
        let me = self.me.clone();
        tip.start(slint::TimerMode::SingleShot, TIP_FOR, move || {
            with(&me, |app| app.ui.global::<Game>().set_tip(false));
        });
        ui.set_tip_keys(crate::build_view::list(
            self.menu_keys().into_iter().map(Into::into).collect(),
        ));
        // (The bar of a replay or of training says how to reach the menu.)
        // (Nor is there a key to say where the pad on the screen has a
        // button for it; and that pad has the room training's bar takes.)
        let touch = crate::pad::wanted();
        #[cfg(phone)]
        crate::phone::keep_awake(true);
        ui.set_tip(matches!(running.kind, Kind::Solo | Kind::Fight) && !touch);
        ui.set_training_bar(running.kind == Kind::Training && !touch);
        ui.set_touch(touch);
        self.playing = Some(Playing {
            running,
            seq,
            held: Held::default(),
            menu: false,
            fast: false,
            hover: None,
            touching: false,
            tip,
            placed: (0.0, 0.0),
            native: (1, 1),
            speed: 1,
            bar: slint::Timer::default(),
            was_playing: false,
            shown: [false; 2],
            setup_tabs: [None; 2],
            setup: None,
            scrub: Default::default(),
            path: None,
            link: Default::default(),
            prime: None,
            prime_clock: slint::Timer::default(),
            on_bar: false,
            pointed: false,
        });
        self.close();
        self.screen = Screen::Game;
        self.ui.global::<Shell>().set_screen(Screen::Game);
        self.nav.enter(Screen::Game, Control::MenuResume);
        self.ui.global::<Game>().set_on_bar(false);
        self.show_opponent_view();
        self.show_queue_next();
        self.place_pictures();
        self.show_hints();
        self.show_bar();
        self.show_priming();
        self.push_input();

        // A frame each time the session says there is one, and then a
        // pause, for the window to draw it.
        let me = self.me.clone();
        let pump = async move {
            loop {
                wake.notified().await;
                let began = Instant::now();
                let alive = Rc::new(Cell::new(true));
                let still = alive.clone();
                with(&me, move |app| still.set(app.next_frame(seq)));
                if !alive.get() {
                    break;
                }
                let took = began.elapsed();
                pause(PICTURE_GAP.saturating_sub(took).max(DRAW_ROOM)).await;
            }
        };
        if let Err(e) = slint::spawn_local(pump) {
            log::error!("nothing shows the game: {e}");
        }
    }

    /// The keys that open the menu, said as the game starts.
    fn menu_keys(&self) -> Vec<&'static str> {
        match self.nav.pad() {
            true => vec!["SELECT", "START"],
            false => vec!["Esc"],
        }
    }

    /// The app is closing: the game ends, or the lobby is left. What ends
    /// once the opponent, if there is one, has been told.
    pub fn quit(&mut self) -> Option<impl std::future::Future<Output = ()>> {
        // (The window's size, as it was left.)
        self.config.save(&crate::library::STORAGE);
        let lobby = self.in_lobby();
        self.fight.state.disconnect();
        let said = self
            .playing
            .take()
            .and_then(|p| p.running_fight().map(|f| f.supervisor_done()));
        (lobby || said.is_some()).then(|| async move {
            if let Some(said) = said {
                said.cancelled().await;
            }
            if lobby {
                tango_platform::sleep(LOBBY_CLOSES).await;
            }
        })
    }

    /// The game ends: its session closes, and Play is back.
    pub(super) fn end_game(&mut self) {
        if let Some(playing) = &mut self.playing {
            playing.shown = [false; 2];
            playing.setup = None;
            self.nav.close(Part::Setup);
            self.show_setup();
        }
        let Some(playing) = self.playing.take() else { return };
        crate::pad::show(&self.ui, None);
        #[cfg(phone)]
        crate::phone::keep_awake(false);
        self.ui.global::<Shell>().set_in_game(false);
        self.fight.setups = Default::default();
        self.fight.opponent_broken.clear();
        self.show_warnings();
        let kind = playing.running.kind;
        // (A match's results, read before it is let go.)
        let results = playing.running_fight().and_then(super::fight::Results::of);
        // (Its save is written and its threads joined as it goes.)
        drop(playing);
        self.ui.global::<Game>().set_menu(false);
        if kind == Kind::Replay {
            self.go_to(Screen::Replays);
            self.focus_replay();
        } else {
            self.go_to(Screen::Play);
            self.focus_save();
        }
        // (The lobby the match came from is gone.)
        self.show_lobby();
        self.show_hints();
        if let Some(results) = results {
            self.show_results(results);
        }
    }

    /// The session's frame is in. Whether the game is still on.
    fn next_frame(&mut self, seq: u64) -> bool {
        let Some(playing) = &mut self.playing else { return false };
        if playing.seq != seq {
            return false;
        }
        if playing.running.session().is_ended() {
            self.end_game();
            return false;
        }
        if let Some(Priming::Failed(error)) = playing.running.session().priming() {
            self.end_game();
            let title = t!(&self.config.language, "session-failed");
            self.tell(title, error);
            return false;
        }
        let Some(playing) = &mut self.playing else { return false };
        playing.running.autosave();
        self.draw_pictures();
        self.show_replay_state();
        self.show_inputs();
        self.show_fight_state();
        self.show_training();
        self.show_priming();
        self.sample_link();
        if self.replay_ran_out() && self.config.host.replay_autoplay_queue && !self.replays.queue.is_empty() {
            // (Once this frame is done with.)
            let me = self.me.clone();
            slint::Timer::single_shot(std::time::Duration::ZERO, move || with(&me, |app| app.watch_next()));
        }
        true
    }

    /// The game's frame, and the opponent's where it shows, as the settings
    /// lay them out.
    pub(super) fn draw_pictures(&self) {
        let Some(playing) = &self.playing else { return };
        let presentation = Presentation {
            arrangement: arrangement(&self.config),
            filter: crate::video::Filter::from_key(&self.config.host.video_filter),
        };
        let session = playing.running.session();
        let ui = self.ui.global::<Game>();
        if let Some(image) = presentation.image(session, session.frame()) {
            ui.set_picture(image);
            // (Slint asks a page for a redraw on a timer of its own, which comes
            // round late there: a third of the pictures weren't drawn. The
            // browser's next frame draws this one.)
            #[cfg(target_arch = "wasm32")]
            {
                use i_slint_backend_winit::WinitWindowAccessor;
                self.ui.window().with_winit_window(|window| window.request_redraw());
            }
        }
        if ui.get_other_shown() {
            // (Its room is the size the settings lay a frame out to, as the
            // first's is.)
            if let Some(image) = session
                .pip_frame()
                .and_then(|pixels| presentation.image(session, pixels))
            {
                ui.set_other(image);
            }
        }
    }

    /// Whether the replay playing has just run out: it was playing, and
    /// stopped at its end.
    fn replay_ran_out(&mut self) -> bool {
        let Some(playing) = &mut self.playing else { return false };
        let Some(replay) = playing.running.as_replay() else {
            return false;
        };
        let now = !replay.is_paused();
        let at_end = replay.pending_seek_target().is_none() && replay.current_tick() >= replay.total_ticks();
        std::mem::replace(&mut playing.was_playing, now) && at_end
    }

    /// The priming walk holding the game up, if one is: which, and its
    /// seconds from when it was first seen (from zero, so nothing appears
    /// partway through), counted while it lasts.
    fn show_priming(&mut self) {
        let Some(playing) = &mut self.playing else { return };
        let wait = playing.running.session().priming().filter(|p| p.in_progress());
        playing.prime = match (wait, playing.prime.take()) {
            (None, _) => None,
            (Some(wait), Some((was, at))) if was == wait => Some((wait, at)),
            (Some(wait), _) => Some((wait, Instant::now())),
        };
        let ui = self.ui.global::<Game>();
        let Some((_, at)) = &playing.prime else {
            playing.prime_clock.stop();
            ui.set_booting_for("".into());
            return;
        };
        let secs = at.elapsed().as_secs() as i64;
        ui.set_booting_for(t!(&self.config.language, "playback-priming-elapsed", secs = secs).into());
        if !playing.prime_clock.running() {
            let me = self.me.clone();
            playing
                .prime_clock
                .start(slint::TimerMode::Repeated, Duration::from_millis(250), move || {
                    with(&me, |app| app.show_priming())
                });
        }
    }

    /// A match's state: starting, waiting on the opponent, reconnecting.
    fn show_fight_state(&self) {
        let Some(fight) = self.playing.as_ref().and_then(|p| p.running_fight()) else {
            return;
        };
        let ui = self.ui.global::<Game>();
        ui.set_booting(fight.is_booting());
        ui.set_waiting(fight.waiting_for_peer());
        ui.set_reconnecting(fight.is_reconnecting());
    }

    /// Put the pictures in the window: the frame at the largest whole
    /// multiple of its pixels that fits (or the largest, with fractional
    /// scaling set), in the window's middle; in training the opponent's
    /// beside it, under it or in its corner, as the settings say.
    pub(super) fn place_pictures(&mut self) {
        let Some(playing) = &mut self.playing else { return };
        let window = self.ui.window();
        let factor = window.scale_factor();
        let size = window.size();
        let (mut w, h) = (size.width as f32, size.height as f32);
        // (The build drawers take the sides of the window: the game goes
        // between them, as the window draws them. Two leave the game more
        // room than one does; and on a phone held upright they are over it.)
        let theme = self.ui.global::<Theme>();
        let over = theme.get_phone() && !theme.get_split();
        let most = if playing.shown == [true; 2] { 0.35 } else { 0.45 };
        let drawer = |width: f32| width.max(280.0).min(w / factor * most) * factor;
        let [mine, theirs] = self.config.host.pvp_setup_pane_widths;
        let left = if playing.shown[0] && !over { drawer(mine) } else { 0.0 };
        if playing.shown[1] && !over {
            w -= drawer(theirs);
        }
        w -= left;
        let session = playing.running.session();
        let presentation = Presentation {
            arrangement: arrangement(&self.config),
            filter: crate::video::Filter::from_key(&self.config.host.video_filter),
        };
        let native = presentation.size(session);
        let fractional = self.config.host.fractional_scaling;
        // (Training's bar takes the bottom, whether its menu is open or not.)
        let bar = self.ui.global::<Game>().get_training_bar();
        let whole = h;
        let h = if bar { h - (TRAINING_BAR * factor).round() } else { h };
        // (The pad on the screen, where there is one; under the picture, on
        // a phone held upright. A replay has none.)
        let pad = (crate::pad::wanted() && playing.running.kind != Kind::Replay).then(|| crate::pad::room(&self.ui));
        let (top, h) = match pad {
            Some((top, foot)) if foot > 0.0 => (top, h - top - foot),
            _ => (0.0, h),
        };
        let view = match playing.running.kind {
            Kind::Training | Kind::Replay => self.config.host.opponent_view,
            Kind::Solo | Kind::Fight => OpponentView::Off,
        };
        // (Where that would leave a picture that could be twice its size, or
        // its own, at less, it is as large as there is room for instead.)
        let (columns, rows) = match view {
            OpponentView::StackHorizontally => (2.0, 1.0),
            OpponentView::StackVertically => (1.0, 2.0),
            OpponentView::Off | OpponentView::PictureInPicture => (1.0, 1.0),
        };
        let steps = |h: f32| (w / columns / native.0 as f32).min(h / rows / native.1 as f32).floor();
        let fractional = fractional || (steps(h) < 2.0 && steps(h) < steps(whole));
        let (main, other) = match view {
            OpponentView::Off => (fit((left, top, w, h), native, fractional, (0.5, 0.5)), None),
            OpponentView::StackHorizontally => (
                fit((0.0, top, w / 2.0, h), native, fractional, (1.0, 0.5)),
                Some(fit((w / 2.0, top, w / 2.0, h), native, fractional, (0.0, 0.5))),
            ),
            OpponentView::StackVertically => (
                fit((0.0, top, w, h / 2.0), native, fractional, (0.5, 1.0)),
                Some(fit((0.0, top + h / 2.0, w, h / 2.0), native, fractional, (0.5, 0.0))),
            ),
            OpponentView::PictureInPicture => {
                let main = fit((0.0, top, w, h), native, fractional, (0.5, 0.5));
                let scale = main.2 / native.0 as f32 / 3.0;
                let scale = if fractional { scale } else { scale.floor().max(1.0) };
                let (pw, ph) = (native.0 as f32 * scale, native.1 as f32 * scale);
                let margin = (16.0 * factor).round();
                // (A replay's bar and buttons are along the bottom, and so is
                // most of the pad on the screen.)
                let y = match (playing.running.kind, pad) {
                    (Kind::Replay, _) => margin,
                    (_, Some((top, _))) => (top + margin).round(),
                    (_, None) => (h - ph - margin).round(),
                };
                (main, Some(((w - pw - margin).round(), y, pw, ph)))
            }
        };
        let ui = self.ui.global::<Game>();
        let logical = |px: f32| px / factor;
        ui.set_picture_x(logical(main.0));
        ui.set_picture_y(logical(main.1));
        ui.set_picture_width(logical(main.2));
        ui.set_picture_height(logical(main.3));
        ui.set_other_shown(other.is_some());
        if let Some(other) = other {
            ui.set_other_x(logical(other.0));
            ui.set_other_y(logical(other.1));
            ui.set_other_width(logical(other.2));
            ui.set_other_height(logical(other.3));
        }
        playing.placed = (logical(main.2), logical(main.3));
        playing.native = native;
    }

    /// Whether something is open over the game with no menu under it (a
    /// clip's render, a question): the keys are its.
    fn game_covered(&self) -> bool {
        self.replays.render.open || !matches!(self.over, super::Over::Nothing)
    }

    /// A key, while the game runs. Whether it was the game's.
    pub(super) fn game_key(&mut self, event: &winit::event::KeyEvent) -> bool {
        use winit::keyboard::{KeyCode, PhysicalKey};
        let covered = self.game_covered();
        let Some(playing) = &mut self.playing else { return false };
        if playing.menu || covered {
            return false;
        }
        let pressed = event.state.is_pressed();
        let modified = self.modifiers.alt_key() || self.modifiers.control_key() || self.modifiers.super_key();
        if playing.on_bar && !modified {
            // (On its bar the arrows, Enter and Esc are the focus's; the
            // rest do what they always do.)
            let walks = matches!(
                event.physical_key,
                PhysicalKey::Code(
                    KeyCode::ArrowLeft
                        | KeyCode::ArrowRight
                        | KeyCode::ArrowUp
                        | KeyCode::ArrowDown
                        | KeyCode::Enter
                        | KeyCode::NumpadEnter
                        | KeyCode::Escape
                        | KeyCode::Tab
                )
            );
            if walks {
                return false;
            }
        }
        if playing.running.kind == Kind::Replay {
            if pressed {
                self.replay_key(&event.physical_key);
            }
            return true;
        }
        let escape = event.logical_key == winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape);
        if escape && pressed && !event.repeat {
            self.nav.used_keys(false);
            self.open_menu();
            return true;
        }
        let name = bindings::key_name(&event.physical_key);
        if pressed && playing.running.kind == Kind::Training && self.training_key(&name, event.repeat) {
            return true;
        }
        let Some(playing) = &mut self.playing else { return false };
        playing.held.key(name, pressed);
        self.push_input();
        true
    }

    /// What the pads did, while the game runs. Whether it was the game's.
    pub(super) fn game_pads(&mut self, events: &[anypad::Event]) -> bool {
        let covered = self.game_covered();
        let Some(playing) = &mut self.playing else { return false };
        if playing.menu || playing.on_bar || covered {
            return false;
        }
        if playing.running.kind == Kind::Replay {
            self.replay_pads(events);
            return true;
        }
        for event in events {
            playing.held.pad(event);
            let anypad::EventKind::Pressed(button) = event.kind else {
                continue;
            };
            // Select and Start together, or the pad's own button: the menu.
            let chord = match PadButton::of(button) {
                PadButton::Start => playing.held.pad_button(PadButton::Select),
                PadButton::Select => playing.held.pad_button(PadButton::Start),
                PadButton::Mode => true,
                _ => false,
            };
            if chord {
                // (Training's menu is on its bar, with the rest that a pad
                // has no buttons left for.)
                if playing.running.kind == Kind::Training {
                    self.enter_bar(true);
                } else {
                    self.nav.used_keys(true);
                    self.open_menu();
                }
                return true;
            }
        }
        if !events.is_empty() {
            self.push_input();
        }
        true
    }

    /// The pointer over the picture: a DS's stylus.
    pub(super) fn game_pointer(&mut self, kind: i32, x: f32, y: f32) {
        let Some(playing) = &mut self.playing else { return };
        // (A press on a replay's picture plays it or pauses it.)
        if playing.running.kind == Kind::Replay {
            if kind == 1 {
                self.toggle_paused();
            }
            return;
        }
        let presentation = Presentation {
            arrangement: arrangement(&self.config),
            filter: crate::video::Filter::from_key(&self.config.host.video_filter),
        };
        let Some(((ox, oy), screen)) = presentation.touch_screen(playing.running.session()) else {
            return;
        };
        let (width, height) = playing.placed;
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let nx = x / width * playing.native.0 as f32 - ox;
        let ny = y / height * playing.native.1 as f32 - oy;
        let inside = (0.0..screen.width as f32).contains(&nx) && (0.0..screen.height as f32).contains(&ny);
        let clamp = |v: f32, most: u32| v.clamp(0.0, most.saturating_sub(1) as f32) as u16;
        playing.hover = Some(((clamp(nx, screen.width), clamp(ny, screen.height)), inside));
        match kind {
            1 => playing.touching = inside,
            2 => playing.touching = false,
            _ => {}
        }
        self.push_input();
    }

    /// Tell the session what is held, and run it faster while the
    /// speed-up is.
    pub(super) fn push_input(&mut self) {
        let Some(playing) = &mut self.playing else { return };
        // (A replay plays what was recorded.)
        if playing.running.kind == Kind::Replay {
            return;
        }
        let mapping = &self.config.host.input_mapping;
        let playing_now = !playing.menu && !playing.on_bar && self.in_front;
        crate::pad::show(
            &self.ui,
            (!playing.menu).then(|| playing.running.session().local_game().pvp.keys_mask()),
        );
        let keys = if playing_now {
            mapping.joyflags(&playing.held) | crate::pad::held()
        } else {
            0
        };
        // (A match runs at the pace both sides keep.)
        let fast = playing_now && playing.running.kind != Kind::Fight && mapping.held(Button::SpeedUp, &playing.held);
        let touch = match (playing_now && playing.touching, playing.hover) {
            (true, Some((at, _))) => Some(at),
            _ => None,
        };
        let session = playing.running.session();
        session.set_input(tango_session::HostInput { keys, touch });
        if fast != playing.fast {
            playing.fast = fast;
            playing.push_speed();
            self.ui.global::<Game>().set_fast(fast);
        }
    }

    /// The window went to the back or came to the front: what was held is
    /// let go.
    pub(super) fn game_front(&mut self) {
        if let Some(playing) = &mut self.playing {
            playing.held.clear();
            playing.touching = false;
        }
        self.push_input();
    }

    /// Whether the game's menu has the keys (not the settings opened
    /// from it, nor a build drawer beside it).
    pub(super) fn menu_open(&self) -> bool {
        self.screen == Screen::Game && self.playing.as_ref().is_some_and(|p| p.menu && p.setup.is_none())
    }

    /// The build drawer the keys are in, if they are in one: the one the
    /// focus is in.
    pub(super) fn setup_open(&self) -> Option<usize> {
        let playing = self.playing.as_ref()?;
        let held = playing.setup?;
        Some(self.nav.focused().and_then(|k| k.id.side()).unwrap_or(held))
    }

    /// Show `side`'s build beside the match, the keys in its drawer until
    /// it closes or the game is resumed.
    pub(super) fn open_setup(&mut self, side: usize) {
        let side = side.min(1);
        let was_menu = self.ui.global::<Game>().get_menu();
        let Some(playing) = &mut self.playing else { return };
        let had = playing.setup.is_some();
        playing.menu = true;
        // (On a phone there is room for one at a time.)
        if self.ui.global::<Theme>().get_phone() {
            playing.shown = [false; 2];
        }
        playing.shown[side] = true;
        playing.setup = Some(side);
        playing.held.clear();
        if was_menu {
            self.nav.close(Part::Menu);
            self.ui.global::<Game>().set_menu(false);
        }
        self.push_input();
        let main = match (&self.fight.setups[side], side) {
            (Some(_), 0) => Control::SetupMineTab,
            (Some(_), _) => Control::SetupTheirsTab,
            (None, 0) => Control::SetupMineResume,
            (None, _) => Control::SetupTheirsResume,
        };
        let at = match (
            &self.fight.setups[side],
            self.playing.as_ref().and_then(|p| p.setup_tabs[side]),
        ) {
            (Some(model), Some(tab)) => build_view::tabs(model).iter().position(|t| *t == tab).unwrap_or(0),
            _ => 0,
        };
        if had {
            self.nav.focus(main, at as i32);
        } else {
            self.nav.open(Part::Setup, Key::new(main, at as i32));
        }
        self.place_pictures();
        self.show_setup();
    }

    /// Back to the game, the drawers left showing beside it.
    pub(super) fn resume_beside_setups(&mut self) {
        let Some(playing) = &mut self.playing else { return };
        if playing.setup.take().is_none() {
            return;
        }
        playing.menu = false;
        playing.held.clear();
        self.nav.close(Part::Setup);
        self.push_input();
        self.show_setup();
    }

    /// `side`'s drawer goes; if the keys were in the drawers, they go back
    /// to the game.
    pub(super) fn close_drawer(&mut self, side: usize) {
        let Some(playing) = &mut self.playing else { return };
        playing.shown[side.min(1)] = false;
        if playing.setup.take().is_some() {
            playing.menu = false;
            playing.held.clear();
            self.nav.close(Part::Setup);
            self.push_input();
        }
        self.place_pictures();
        self.show_setup();
    }

    /// Esc in a drawer: it closes.
    pub(super) fn close_setup(&mut self) {
        if let Some(side) = self.setup_open() {
            self.close_drawer(side);
        }
    }

    /// A control of a drawer, by click or by key.
    pub(super) fn activate_drawer(&mut self, id: Control, at: usize) {
        use Control as C;
        let Some(side) = id.side() else { return };
        match id {
            // (On a phone held upright it is over the game.)
            C::SetupMineResume | C::SetupTheirsResume if !self.on_phone() || self.ui.global::<Theme>().get_split() => {
                self.resume_beside_setups()
            }
            C::SetupMineResume | C::SetupTheirsResume | C::SetupMineClose | C::SetupTheirsClose => {
                self.close_drawer(side)
            }
            C::SetupMineTab | C::SetupTheirsTab => {
                let Some(model) = &self.fight.setups[side] else { return };
                let tab = build_view::tabs(model).get(at).copied();
                if let Some(playing) = &mut self.playing {
                    playing.setup_tabs[side] = tab;
                }
                self.show_setup();
            }
            C::SetupMineGroup | C::SetupTheirsGroup => {
                self.grouped = !self.grouped;
                self.show_setup();
            }
            C::SetupMineCopy | C::SetupTheirsCopy => self.copy_setup(side, false),
            C::SetupMineCopyImage | C::SetupTheirsCopyImage => self.copy_setup(side, true),
            _ => {}
        }
    }

    /// The drawer the keys are in: its next tab or the one before.
    pub(super) fn step_setup_tab(&mut self, side: usize, by: i32) {
        let Some(model) = &self.fight.setups[side] else { return };
        let tabs = build_view::tabs(model);
        let Some(playing) = &mut self.playing else { return };
        let at = tabs
            .iter()
            .position(|t| Some(*t) == playing.setup_tabs[side])
            .unwrap_or(0);
        if tabs.len() > 1 {
            let at = (at as i32 + by).rem_euclid(tabs.len() as i32) as usize;
            playing.setup_tabs[side] = Some(tabs[at]);
            let name = if side == 0 {
                Control::SetupMineTab
            } else {
                Control::SetupTheirsTab
            };
            if self.nav.focused().is_some_and(|k| k.id == name) {
                self.nav.focus(name, at as i32);
            }
        }
        self.show_setup();
    }

    /// The drawers: which show, which has the keys, and the builds in them.
    pub(super) fn show_setup(&self) {
        let Some(playing) = &self.playing else { return };
        let lang = &self.config.language;
        let ui = self.ui.global::<Game>();
        ui.set_mine_shown(playing.shown[0]);
        ui.set_theirs_shown(playing.shown[1]);
        ui.set_setup_focus(self.setup_open().map_or(-1, |side| side as i32));
        let [mine, theirs] = self.config.host.pvp_setup_pane_widths;
        ui.set_mine_width(mine);
        ui.set_theirs_width(theirs);
        let fight = playing.running_fight();
        ui.set_setup_them(fight.map(|f| f.remote_nickname.clone()).unwrap_or_default().into());
        ui.set_theirs_note(match self.fight.setups[1] {
            None => t!(lang, "lobby-blind-peer-on").into(),
            Some(_) => Default::default(),
        });
        for side in 0..2 {
            let Some(model) = self.fight.setups[side].as_ref().filter(|_| playing.shown[side]) else {
                continue;
            };
            let at = build_view::tabs(model)
                .iter()
                .position(|t| Some(*t) == playing.setup_tabs[side])
                .unwrap_or(0);
            let mut data = build_view::data(lang, model, at, self.grouped);
            if side == 0 {
                data.copied = ui.get_mine().copied;
                ui.set_mine(data);
            } else {
                data.copied = ui.get_theirs().copied;
                ui.set_theirs(data);
            }
        }
        self.show_hints();
    }

    /// A drawer dragged to `width`: the game moves over as it goes, and
    /// the width is kept once let go.
    pub(super) fn resize_drawer(&mut self, side: usize, width: f32, done: bool) {
        let width = width.clamp(280.0, 1600.0);
        self.config.host.pvp_setup_pane_widths[side.min(1)] = width;
        self.place_pictures();
        if done {
            self.config.changed("pvp_setup_pane_widths");
            self.config.save(&crate::library::STORAGE);
        }
    }

    /// The settings, from the game's menu: the game runs on under them
    /// (a match can't wait), and they go back to it.
    fn settings_in_game(&mut self) {
        if self.playing.is_none() {
            return;
        }
        self.screen = Screen::Settings;
        let shell = self.ui.global::<Shell>();
        shell.set_screen(Screen::Settings);
        shell.set_in_game(true);
        self.nav.enter(Screen::Settings, Control::Sections);
        self.show_settings();
        self.show_hints();
    }

    /// Back from the settings to the game, its menu open as it was left.
    pub(super) fn back_to_game(&mut self) {
        self.close();
        let shell = self.ui.global::<Shell>();
        shell.set_in_game(false);
        if self.playing.is_none() {
            return;
        }
        self.screen = Screen::Game;
        shell.set_screen(Screen::Game);
        self.nav.enter(Screen::Game, Control::MenuResume);
        self.nav.open(Part::Menu, Key::new(Control::MenuSettings, 0));
        self.place_pictures();
        self.show_setup();
        // (Its keys may be others now.)
        self.show_bar();
        self.show_hints();
    }

    pub(super) fn open_menu(&mut self) {
        self.leave_bar();
        let Some(playing) = &mut self.playing else { return };
        playing.menu = true;
        playing.held.clear();
        playing.touching = false;
        playing.tip.stop();
        self.push_input();
        let ui = self.ui.global::<Game>();
        ui.set_tip(false);
        ui.set_menu(true);
        self.show_opponent_view();
        self.nav.open(Part::Menu, Key::new(Control::MenuResume, 0));
        self.show_hints();
    }

    /// A replay's bar: what is queued after it, and whether it follows.
    fn show_queue_next(&self) {
        let lang = &self.config.language;
        let ui = self.ui.global::<Game>();
        let queued = self.replays.queue.len();
        ui.set_up_next(if queued > 0 {
            t!(lang, "replays-queue-up-next", n = queued as i64).into()
        } else {
            Default::default()
        });
        ui.set_autoplay(self.config.host.replay_autoplay_queue);
    }

    pub(super) fn close_menu(&mut self) {
        let Some(playing) = &mut self.playing else { return };
        playing.menu = false;
        playing.held.clear();
        self.close();
        self.nav.close(Part::Menu);
        self.ui.global::<Game>().set_menu(false);
        self.push_input();
        self.show_hints();
    }

    /// A control of the menu.
    pub(super) fn activate_menu(&mut self, id: Control, at: usize) {
        match id {
            Control::MenuResume => self.close_menu(),
            Control::MenuSettings => self.settings_in_game(),
            Control::MenuQuit if self.playing.as_ref().is_some_and(|p| p.running_fight().is_some()) => {
                self.ask_disconnect()
            }
            Control::MenuQuit => self.end_game(),
            // (Asked already: the link went, and it is waited for.)
            Control::ReconnectQuit => self.end_game(),
            Control::MenuDelay => self.step_menu_delay(1),
            Control::MenuSwap => self.swap_sides(),
            Control::MenuLink => self.toggle_link(),
            Control::MenuSetup => {
                // (Shown already: it goes.)
                let side = at.min(1);
                if self.playing.as_ref().is_some_and(|p| p.shown[side]) {
                    self.close_drawer(side);
                } else {
                    self.open_setup(side);
                }
            }
            Control::MenuView => {
                let lang = &self.config.language;
                let chosen = self.config.host.opponent_view;
                let rows = OpponentView::ALL
                    .iter()
                    .map(|view| PickRow {
                        text: opponent_view_name(lang, *view).into(),
                        on: *view == chosen,
                        enabled: true,
                        ..Default::default()
                    })
                    .collect();
                let on = OpponentView::ALL.iter().position(|v| *v == chosen).unwrap_or(0);
                self.open_pick(Pick::OpponentView, rows, on);
            }
            _ => {}
        }
    }

    /// A control on the bar of a replay, or of training.
    pub(super) fn activate_bar(&mut self, id: Control) {
        use super::scrub::Mark;
        match id {
            Control::BarPlay => self.toggle_paused(),
            Control::BarStep => self.step_training(),
            Control::BarSwap => self.swap_sides(),
            Control::BarView => self.next_opponent_view(),
            Control::BarInputs => self.toggle_inputs(),
            Control::BarSpeedup => self.toggle_speedup(),
            Control::BarClipIn => self.mark_clip(Mark::In),
            Control::BarClipOut => self.mark_clip(Mark::Out),
            Control::BarClipClear => self.clear_clip(),
            Control::BarClipExport => self.export_clip(),
            Control::BarNext => return self.watch_next(),
            Control::BarAutoplay => {
                self.config.host.replay_autoplay_queue ^= true;
                self.config.changed("replay_autoplay_queue");
                self.config.save(&crate::library::STORAGE);
                self.show_queue_next();
            }
            Control::BarMenu => return self.open_menu(),
            _ => {}
        }
        self.show_bar();
    }

    /// The clip marked, to a video: the replay waits meanwhile.
    fn export_clip(&mut self) {
        if self.clip().is_none() {
            return;
        }
        if let Some(replay) = self.playing.as_ref().and_then(|p| p.running.as_replay()) {
            replay.set_paused(true);
        }
        self.leave_bar();
        self.open_clip_render();
    }

    /// The opponent's picture, shown the next way there is.
    fn next_opponent_view(&mut self) {
        let chosen = self.config.host.opponent_view;
        let at = OpponentView::ALL.iter().position(|v| *v == chosen).unwrap_or(0);
        self.pick_opponent_view((at + 1) % OpponentView::ALL.len());
    }

    /// Whether the keys walk the controls on the bar.
    pub(super) fn on_bar(&self) -> bool {
        self.screen == Screen::Game && self.playing.as_ref().is_some_and(|p| p.on_bar)
    }

    /// The keys to the bar.
    fn enter_bar(&mut self, pad: bool) {
        let Some(playing) = &mut self.playing else { return };
        playing.on_bar = true;
        playing.held.clear();
        self.push_input();
        self.ui.global::<Game>().set_on_bar(true);
        self.show_bar();
        self.nav.used_keys(pad);
        self.nav.open(Part::Bar, Key::new(Control::BarPlay, 0));
        self.settle();
    }

    /// The keys back to the replay, or to the game.
    pub(super) fn leave_bar(&mut self) {
        let Some(playing) = &mut self.playing else { return };
        if !std::mem::take(&mut playing.on_bar) {
            return;
        }
        self.ui.global::<Game>().set_on_bar(false);
        self.nav.close(Part::Bar);
        self.show_bar();
    }

    /// The pointer came onto a replay's bar, or left it.
    pub(super) fn bar_hovered(&mut self, on: bool) {
        let Some(playing) = &mut self.playing else { return };
        playing.pointed = on;
        self.show_bar();
    }

    /// Whether to leave the match: it ends for both sides.
    fn ask_disconnect(&mut self) {
        let lang = &self.config.language;
        let shell = self.ui.global::<Shell>();
        shell.set_ask_title(t!(lang, "playback-disconnect-prompt").into());
        shell.set_ask_body(t!(lang, "playback-disconnect-detail").into());
        shell.set_ask_confirm(t!(lang, "playback-disconnect").into());
        shell.set_ask_cancel(t!(lang, "playback-cancel").into());
        shell.set_ask_danger(true);
        shell.set_ask_field(false);
        shell.set_ask_ready(true);
        shell.set_ask_error("".into());
        shell.set_asking(true);
        self.over = Over::Ask(Ask::Disconnect);
        self.nav.open(Part::Dialog, Key::new(Control::DialogCancel, 0));
        self.show_hints();
    }

    /// The frame delay, changed from the menu of a match.
    pub(super) fn step_menu_delay(&mut self, by: i32) {
        let delay = (self.config.host.frame_delay as i32 + by).clamp(
            tango_session::pvp::MIN_FRAME_DELAY as i32,
            tango_session::pvp::MAX_FRAME_DELAY as i32,
        );
        self.set_frame_delay(delay as u32);
        self.ui
            .global::<Game>()
            .set_frame_delay(self.config.host.frame_delay as i32);
    }

    /// How the opponent shows in training, chosen: kept in the settings.
    pub(super) fn pick_opponent_view(&mut self, at: usize) {
        let Some(view) = OpponentView::ALL.get(at).copied() else {
            return;
        };
        self.config.host.opponent_view = view;
        self.config.changed("opponent_view");
        self.config.save(&crate::library::STORAGE);
        if let Some(running) = self.playing.as_ref().map(|p| &p.running) {
            if let Some(training) = running.as_training() {
                training.set_opponent_visible(view != OpponentView::Off);
            }
            if let Some(replay) = running.as_replay() {
                replay.set_opponent_visible(view != OpponentView::Off);
            }
        }
        self.show_opponent_view();
        self.place_pictures();
    }

    fn show_opponent_view(&self) {
        let lang = &self.config.language;
        let label = opponent_view_name(lang, self.config.host.opponent_view);
        self.ui.global::<Game>().set_opponent_view(label.into());
    }

    /// Show the other side: in training, play it; in a replay, see it.
    fn swap_sides(&mut self) {
        let Some(running) = self.playing.as_ref().map(|p| &p.running) else {
            return;
        };
        let swapped = if let Some(training) = running.as_training() {
            training.toggle_swap();
            training.is_swapped()
        } else if let Some(replay) = running.as_replay() {
            replay.toggle_swap_perspective();
            replay.swap_perspective()
        } else {
            return;
        };
        self.ui.global::<Game>().set_swapped(swapped);
    }

    // ---- Training ----

    /// A key pressed in training: one of its own, unless it plays the game.
    /// Whether it was.
    fn training_key(&mut self, name: &str, again: bool) -> bool {
        if self.modifiers.control_key() || self.modifiers.super_key() || self.modifiers.alt_key() {
            return false;
        }
        let Some((_, _, does)) = TRAINING_KEYS.iter().find(|(key, _, _)| *key == name) else {
            return false;
        };
        if self.config.host.input_mapping.uses_key(name) {
            return false;
        }
        // (Held, it goes on frame by frame; the rest are done once.)
        if !again || *does == Does::Press(Control::BarStep) {
            match *does {
                Does::Press(control) => self.activate_bar(control),
                Does::Speed(by) => self.step_speed(by),
            }
        }
        true
    }

    /// The battle on by one frame, stopping it first.
    fn step_training(&mut self) {
        let Some(training) = self.playing.as_ref().and_then(|p| p.running.as_training()) else {
            return;
        };
        if training.is_paused() {
            training.step();
        } else {
            training.set_paused(true);
        }
    }

    /// How training runs, on its bar, and the keys that change it.
    fn show_training(&self) {
        let Some(playing) = &self.playing else { return };
        let Some(training) = playing.running.as_training() else {
            return;
        };
        let ui = self.ui.global::<Game>();
        ui.set_booting(training.is_booting());
        ui.set_paused(training.is_paused());
        ui.set_speed(format!("{}×", SPEEDS[playing.speed]).into());
        let key = |does: Does| {
            let (name, cap, _) = TRAINING_KEYS.iter().find(|(_, _, d)| *d == does)?;
            (!self.config.host.input_mapping.uses_key(name)).then(|| (*cap).into())
        };
        ui.set_training_keys(tango_window::TrainingKeys {
            play: key(Does::Press(Control::BarPlay)).unwrap_or_default(),
            step: key(Does::Press(Control::BarStep)).unwrap_or_default(),
            slower: key(Does::Speed(-1)).unwrap_or_default(),
            faster: key(Does::Speed(1)).unwrap_or_default(),
            swap: key(Does::Press(Control::BarSwap)).unwrap_or_default(),
            view: key(Does::Press(Control::BarView)).unwrap_or_default(),
        });
    }

    // ---- A replay ----

    /// A key, watching a replay.
    fn replay_key(&mut self, key: &winit::keyboard::PhysicalKey) {
        use super::scrub::Mark;
        use winit::keyboard::{KeyCode, PhysicalKey};
        let PhysicalKey::Code(code) = key else { return };
        let held = self.modifiers;
        if held.alt_key() {
            let view = match code {
                KeyCode::ArrowLeft => return self.jump_round(false),
                KeyCode::ArrowRight => return self.jump_round(true),
                KeyCode::Digit1 => OpponentView::Off,
                KeyCode::Digit2 => OpponentView::PictureInPicture,
                KeyCode::Digit3 => OpponentView::StackHorizontally,
                KeyCode::Digit4 => OpponentView::StackVertically,
                _ => return,
            };
            if let Some(at) = OpponentView::ALL.iter().position(|v| *v == view) {
                self.pick_opponent_view(at);
            }
            return;
        }
        if held.super_key() && *code == KeyCode::ArrowLeft {
            return self.jump(i64::MIN / 2);
        }
        if held.shift_key() {
            match code {
                KeyCode::Comma => self.step_speed(-1),
                KeyCode::Period => self.step_speed(1),
                _ => {}
            }
            return;
        }
        match code {
            KeyCode::KeyI => self.activate_bar(Control::BarInputs),
            KeyCode::KeyV => self.activate_bar(Control::BarView),
            KeyCode::KeyC => self.activate_bar(Control::BarSpeedup),
            KeyCode::KeyE => self.activate_bar(Control::BarClipExport),
            KeyCode::KeyX => self.activate_bar(Control::BarClipClear),
            KeyCode::KeyN => self.activate_bar(Control::BarNext),
            KeyCode::BracketLeft => self.mark_clip(Mark::In),
            KeyCode::BracketRight => self.mark_clip(Mark::Out),
            KeyCode::Escape => {
                self.nav.used_keys(false);
                self.open_menu();
            }
            KeyCode::Space => self.toggle_paused(),
            KeyCode::Enter | KeyCode::NumpadEnter => self.enter_bar(false),
            KeyCode::ArrowLeft => self.jump(-(JUMP as i64)),
            KeyCode::ArrowRight => self.jump(JUMP as i64),
            KeyCode::Comma => self.jump(-1),
            KeyCode::Period => self.jump(1),
            KeyCode::Home => self.jump(i64::MIN / 2),
            KeyCode::ArrowUp => self.step_speed(1),
            KeyCode::ArrowDown => self.step_speed(-1),
            KeyCode::Tab => {
                self.swap_sides();
                self.show_bar();
            }
            _ => {}
        }
    }

    /// What the pads did, watching a replay.
    fn replay_pads(&mut self, events: &[anypad::Event]) {
        for event in events {
            let Some(playing) = &mut self.playing else { return };
            playing.held.pad(event);
            let anypad::EventKind::Pressed(button) = event.kind else {
                continue;
            };
            let button = PadButton::of(button);
            let chord = match button {
                PadButton::Start => playing.held.pad_button(PadButton::Select),
                PadButton::Select => playing.held.pad_button(PadButton::Start),
                PadButton::Mode | PadButton::East => true,
                _ => false,
            };
            if chord {
                self.nav.used_keys(true);
                self.open_menu();
                return;
            }
            match button {
                PadButton::South | PadButton::Start => self.toggle_paused(),
                PadButton::DPadLeft => self.jump(-(JUMP as i64)),
                PadButton::DPadRight => self.jump(JUMP as i64),
                PadButton::DPadUp => self.step_speed(1),
                PadButton::DPadDown => self.step_speed(-1),
                PadButton::LeftShoulder => self.jump(-1),
                PadButton::RightShoulder => self.jump(1),
                PadButton::North => {
                    self.swap_sides();
                    self.show_bar();
                }
                PadButton::West => return self.enter_bar(true),
                _ => {}
            }
        }
    }

    fn toggle_paused(&mut self) {
        if let Some(training) = self.playing.as_ref().and_then(|p| p.running.as_training()) {
            training.set_paused(!training.is_paused());
            return self.show_bar();
        }
        let Some(replay) = self.playing.as_ref().and_then(|p| p.running.as_replay()) else {
            return;
        };
        if replay.current_tick() + 1 >= replay.total_ticks() {
            // (At its end: from the start again.)
            replay.seek_to(0, true);
        } else if replay.seek_will_resume() {
            // (Stopped on its way to where it was to play on from.)
            replay.cancel_seek_resume();
        } else {
            replay.set_paused(!replay.is_paused());
        }
        self.show_bar();
    }

    /// Move through a replay by `ticks`, as it was going: playing on, or
    /// paused.
    fn jump(&mut self, ticks: i64) {
        let Some(replay) = self.playing.as_ref().and_then(|p| p.running.as_replay()) else {
            return;
        };
        if replay.is_booting() {
            return;
        }
        let from = replay.pending_seek_target().unwrap_or(replay.current_tick()) as i64;
        let last = replay.total_ticks().saturating_sub(1) as i64;
        let to = (from + ticks).clamp(0, last) as u32;
        replay.seek_to(to, !replay.is_paused() || replay.seek_will_resume());
        self.show_bar();
    }

    pub(super) fn step_speed(&mut self, by: i32) {
        let Some(playing) = self.playing.as_mut().filter(|p| p.has_bar()) else {
            return;
        };
        playing.set_speed(playing.speed.saturating_add_signed(by as isize));
        self.show_bar();
    }

    /// Show a replay's bar, until a moment after now while it plays; or
    /// how training runs, on its own, which stays.
    pub(super) fn show_bar(&mut self) {
        let Some(playing) = &self.playing else { return };
        match playing.running.kind {
            Kind::Replay => {}
            Kind::Training => return self.show_training(),
            Kind::Solo | Kind::Fight => return,
        }
        self.ui.global::<Game>().set_transport(true);
        let me = self.me.clone();
        playing.bar.start(slint::TimerMode::SingleShot, BAR_FOR, move || {
            with(&me, |app| match app.bar_may_hide() {
                true => app.ui.global::<Game>().set_transport(false),
                // (Not while the pointer is on it.)
                false => app.show_bar(),
            });
        });
        self.show_replay_state();
    }

    /// Where a replay is, on its bar.
    fn show_replay_state(&self) {
        let Some(playing) = &self.playing else { return };
        let Some(replay) = playing.running.as_replay() else {
            return;
        };
        let ui = self.ui.global::<Game>();
        let total = replay.total_ticks().max(1);
        let now = replay.pending_seek_target().unwrap_or(replay.current_tick()).min(total);
        ui.set_booting(replay.is_booting());
        // (Stopped only for a seek or a drag along the bar, it is playing.)
        ui.set_paused(replay.is_paused() && !replay.seek_will_resume() && !playing.scrub.resumes());
        ui.set_position(now as f32 / total as f32);
        ui.set_ready(replay.prefetch_progress() as f32 / total as f32);
        ui.set_time(
            format!(
                "{} / {}",
                super::replays::format_tick(now),
                super::replays::format_tick(total)
            )
            .into(),
        );
        ui.set_speed(format!("{}×", SPEEDS[playing.speed]).into());
        let marks: Vec<f32> = replay
            .round_boundaries()
            .into_iter()
            .map(|tick| tick as f32 / total as f32)
            .collect();
        if ui.get_marks().row_count() != marks.len() {
            ui.set_marks(crate::build_view::list(marks));
        }
    }

    /// The game's failure to start, said.
    pub(super) fn tell(&mut self, title: String, body: String) {
        let lang = &self.config.language;
        let shell = self.ui.global::<Shell>();
        shell.set_ask_title(title.into());
        shell.set_ask_body(body.into());
        shell.set_ask_confirm(t!(lang, "session-failed-close").into());
        shell.set_ask_cancel("".into());
        shell.set_ask_danger(false);
        shell.set_ask_field(false);
        shell.set_ask_ready(true);
        shell.set_ask_error("".into());
        shell.set_asking(true);
        self.over = Over::Ask(Ask::Told);
        self.nav.open(Part::Dialog, Key::new(Control::DialogConfirm, 0));
        self.show_hints();
    }
}

fn opponent_view_name(lang: &unic_langid::LanguageIdentifier, view: OpponentView) -> String {
    match view {
        OpponentView::Off => t!(lang, "opponent-view-off"),
        OpponentView::PictureInPicture => t!(lang, "opponent-view-picture-in-picture"),
        OpponentView::StackHorizontally => t!(lang, "opponent-view-stack-horizontally"),
        OpponentView::StackVertically => t!(lang, "opponent-view-stack-vertically"),
    }
}

/// A DS's screens as the settings lay them out.
fn arrangement(config: &crate::config::Config) -> Arrangement {
    let stacking = match config.host.ds_screen_stacking {
        DsScreenStacking::Vertical => Stacking::Vertical,
        DsScreenStacking::Horizontal => Stacking::Horizontal,
        DsScreenStacking::PrimaryOnly => Stacking::PrimaryOnly,
    };
    Arrangement {
        stacking,
        touch_first: config.host.ds_primary_screen == DsPrimaryScreen::Touch,
    }
}

/// A frame `native` pixels in a room (x, y, width, height, in the
/// display's pixels): its place and size, the frame's pixels each a whole
/// square of the display's (or as large as fits, `fractional`), put in the
/// room as `align` says (0 its left or top, 1 its right or bottom).
fn fit(
    (x, y, w, h): (f32, f32, f32, f32),
    native: (u32, u32),
    fractional: bool,
    (ax, ay): (f32, f32),
) -> (f32, f32, f32, f32) {
    let (nw, nh) = (native.0.max(1) as f32, native.1.max(1) as f32);
    let scale = (w / nw).min(h / nh);
    let scale = if fractional {
        scale.max(0.0)
    } else {
        scale.floor().max(1.0)
    };
    let (pw, ph) = (nw * scale, nh * scale);
    ((x + (w - pw) * ax).round(), (y + (h - ph) * ay).round(), pw, ph)
}

/// Wait `time`, the event loop going on meanwhile.
async fn pause(time: Duration) {
    let (done, waited) = futures::channel::oneshot::channel();
    slint::Timer::single_shot(time, move || {
        let _ = done.send(());
    });
    let _ = waited.await;
}

#[cfg(test)]
mod tests {
    use super::fit;

    #[test]
    fn a_frame_fits_by_whole_pixels_in_the_middle() {
        assert_eq!(
            fit((0.0, 0.0, 1000.0, 700.0), (240, 160), false, (0.5, 0.5)),
            (20.0, 30.0, 960.0, 640.0)
        );
        // (Too small a room: the frame at its own size, all the same.)
        assert_eq!(
            fit((0.0, 0.0, 100.0, 100.0), (240, 160), false, (0.5, 0.5)),
            (-70.0, -30.0, 240.0, 160.0)
        );
    }

    #[test]
    fn two_frames_side_by_side_meet_in_the_middle() {
        let left = fit((0.0, 0.0, 600.0, 400.0), (240, 160), false, (1.0, 0.5));
        let right = fit((600.0, 0.0, 600.0, 400.0), (240, 160), false, (0.0, 0.5));
        assert_eq!(left.0 + left.2, 600.0);
        assert_eq!(right.0, 600.0);
    }
}
