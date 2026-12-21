//! A game on the page's thread: its driver advanced by the time that has
//! passed, the sound topped up, a replay's keyframes laid down in what a
//! frame leaves over.
//!
//! The desktop gives a driver a thread that sleeps to its pace. A page
//! has one thread, so three things call [`pump_now`] instead, and each
//! advances the game by however long it has been:
//! - the animation frames, while the page is shown;
//! - a worker's heartbeat (`web/tick-worker.js`), because a hidden page
//!   gets no frames and its own timers fire once a second, which would
//!   stall a match and drop its link;
//! - the sound's reports from its worklet, which keep coming too.
//!
//! The frames own the clock while they come: the others stay out unless a
//! frame is overdue, or the uneven beats would show as judder.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::audio::LateBinder;

/// A game's driver, as the pump ticks it.
pub trait Driven {
    fn tick(&mut self) -> bool;
    fn fps_target(&self) -> f32;
    /// A slice of background work (a replay's keyframes); `false` if
    /// there is none for now.
    fn prefetch(&mut self, _budget: u32) -> bool {
        false
    }
    /// The game is over: wound down (a match writes its replay's end).
    fn finish(self: Box<Self>);
}

/// Any [`tango_session::Drive`].
pub struct Plain<D>(pub D);

impl<D: tango_session::Drive + 'static> Driven for Plain<D> {
    fn tick(&mut self) -> bool {
        self.0.tick()
    }

    fn fps_target(&self) -> f32 {
        self.0.fps_target()
    }

    fn finish(self: Box<Self>) {
        self.0.finish();
    }
}

/// A replay: playback and seeking on the tick, its keyframes between.
pub struct Replay(pub tango_session::replay::Driver);

impl Driven for Replay {
    fn tick(&mut self) -> bool {
        tango_session::Drive::tick(&mut self.0)
    }

    fn fps_target(&self) -> f32 {
        tango_session::Drive::fps_target(&self.0)
    }

    fn prefetch(&mut self, budget: u32) -> bool {
        self.0.prefetch_step(budget)
    }

    fn finish(self: Box<Self>) {
        tango_session::Drive::finish(self.0);
    }
}

/// How much lost time one pump makes up: a stall longer than this is
/// dropped, not raced through.
const MAX_CATCHUP_MS: f64 = 250.0;
/// Ticks one pump may run.
const MAX_TICKS_PER_PUMP: u32 = 8;
/// Nor does it start another tick once it has taken this long: a game too
/// slow for the computer runs slow, and the page still answers.
const MAX_PUMP_MS: f64 = 32.0;
/// How long without an animation frame before the others step in.
const FALLBACK_AFTER_MS: f64 = 50.0;
/// The keyframe pass's share of a frame's leftover time, and its ceiling.
const PREFETCH_FRAME_SHARE: f64 = 0.5;
const PREFETCH_UNTIL_MS: f64 = 9.0;
const PREFETCH_SLICE: u32 = 1;
/// What it has of a frame with nothing left over, so that it always gets
/// on; and the most it makes up for having run long (its first slice boots
/// a pair).
const PREFETCH_LEAST_MS: f64 = 1.0;
const PREFETCH_MOST_OWED_MS: f64 = 100.0;

struct Game {
    driver: Box<dyn Driven>,
    last_ms: f64,
    /// Ticks owed.
    debt: f64,
    /// The time the keyframes have in this frame; below zero, what they
    /// took of the frames to come.
    prefetch_ms: f64,
    over: bool,
}

#[derive(Default)]
struct Pump {
    game: RefCell<Option<Game>>,
    /// Where the sound comes from (the app's one binder).
    sound: RefCell<Option<LateBinder>>,
    sink: RefCell<Option<Rc<RefCell<super::audio::Sink>>>>,
    sink_asked: Cell<bool>,
    raf: RefCell<Option<Closure<dyn FnMut(f64)>>>,
    raf_pending: Cell<bool>,
    last_frame_ms: Cell<f64>,
    ticker: RefCell<Option<Ticker>>,
}

thread_local! {
    static PUMP: Pump = Pump::default();
}

/// The sound the pump keeps the worklet fed from.
pub fn sound_from(binder: LateBinder) {
    PUMP.with(|p| *p.sound.borrow_mut() = Some(binder));
}

/// Run `driver` from now on, in place of any game before it.
pub fn start(driver: Box<dyn Driven>) {
    if let Some(old) = stop() {
        old.finish();
    }
    PUMP.with(|p| {
        *p.game.borrow_mut() = Some(Game {
            driver,
            last_ms: now_ms(),
            debt: 0.0,
            prefetch_ms: 0.0,
            over: false,
        });
        p.last_frame_ms.set(f64::NEG_INFINITY);
    });
    open_sound();
    super::wakelock::hold();
    schedule_frame();
    set_ticking(true);
}

/// Whether a game is being played (or is paused, or watched).
pub fn playing() -> bool {
    PUMP.with(|p| p.game.borrow().as_ref().is_some_and(|g| !g.over))
}

/// Stop the game, handing its driver back to be wound down (unless it
/// already was, at its end).
pub fn stop() -> Option<Box<dyn Driven>> {
    let game = PUMP.with(|p| p.game.borrow_mut().take())?;
    set_ticking(false);
    super::wakelock::release();
    if let Some(sink) = PUMP.with(|p| p.sink.borrow().clone()) {
        // (The game's last sound mustn't play under the next.)
        sink.borrow_mut().flush();
    }
    (!game.over).then_some(game.driver)
}

/// The worklet, made on the first game: it has to be made from what the
/// player did (a game starts from a key or a click), or it starts mute.
fn open_sound() {
    if let Some(sink) = PUMP.with(|p| p.sink.borrow().clone()) {
        let mut sink = sink.borrow_mut();
        sink.resume_if_suspended();
        sink.prime();
        return;
    }
    if PUMP.with(|p| p.sink_asked.replace(true)) {
        return;
    }
    wasm_bindgen_futures::spawn_local(async {
        let handle = super::audio::Handle::default();
        let Some(sink) = super::audio::sink(&handle, pump_now).await else {
            return;
        };
        sink.borrow_mut().prime();
        PUMP.with(|p| *p.sink.borrow_mut() = Some(sink));
    });
}

/// A tick source's call: advance the game by the time since the last.
pub fn pump_now() {
    let late = PUMP.with(|p| now_ms() - p.last_frame_ms.get() >= FALLBACK_AFTER_MS);
    if late {
        pump(false);
    }
}

fn pump(on_frame: bool) {
    let now = now_ms();
    PUMP.with(|p| {
        let mut slot = p.game.borrow_mut();
        let Some(game) = slot.as_mut() else { return };
        if !game.over && !game.step(now, on_frame) {
            game.over = true;
            // Wound down now, at its end, as a desktop thread's loop does
            // as it leaves: the session tells the app it's over.
            let driver = std::mem::replace(&mut game.driver, Box::new(Ended));
            drop(slot);
            driver.finish();
        }
    });
    PUMP.with(|p| {
        let (Some(sink), Some(sound)) = (p.sink.borrow().clone(), p.sound.borrow().clone()) else {
            return;
        };
        let mut sound = sound;
        sink.borrow_mut().pump(&mut sound);
    });
}

impl Game {
    /// One pump's worth. `false` once the game is over.
    fn step(&mut self, now: f64, on_frame: bool) -> bool {
        let elapsed = (now - self.last_ms).clamp(0.0, MAX_CATCHUP_MS);
        self.last_ms = now;
        let fps = self.driver.fps_target().max(1.0) as f64;
        self.debt += elapsed * fps / 1000.0;
        let mut budget = MAX_TICKS_PER_PUMP;
        while self.debt >= 1.0 && budget > 0 {
            self.debt -= 1.0;
            budget -= 1;
            if !self.driver.tick() {
                return false;
            }
            if now_ms() - now > MAX_PUMP_MS {
                break;
            }
        }
        // (What couldn't be run isn't owed forever: one long stall would
        // be a fast-forward for good.)
        self.debt = self.debt.min(1.0);

        // What the frame has left over goes to the keyframes, judged
        // against this frame's own interval. A slice may run past it, and
        // the frames after make up for it: a DS pair's never fits in one,
        // and has to come round all the same.
        if on_frame {
            let interval = elapsed.clamp(8.0, 33.0);
            let until = now + PREFETCH_UNTIL_MS.min(interval * PREFETCH_FRAME_SHARE);
            let left = (until - now_ms()).max(PREFETCH_LEAST_MS);
            self.prefetch_ms = (self.prefetch_ms + left).min(left);
            while self.prefetch_ms > 0.0 {
                let started = now_ms();
                if !self.driver.prefetch(PREFETCH_SLICE) {
                    break;
                }
                self.prefetch_ms -= now_ms() - started;
            }
            self.prefetch_ms = self.prefetch_ms.max(-PREFETCH_MOST_OWED_MS);
        }
        true
    }
}

/// What is left in a game's place once its driver has been wound down.
struct Ended;

impl Driven for Ended {
    fn tick(&mut self) -> bool {
        false
    }

    fn fps_target(&self) -> f32 {
        60.0
    }

    fn finish(self: Box<Self>) {}
}

fn running() -> bool {
    PUMP.with(|p| p.game.borrow().is_some())
}

/// The next animation frame, while a game runs.
fn schedule_frame() {
    PUMP.with(|p| {
        if p.raf_pending.get() {
            return;
        }
        let mut slot = p.raf.borrow_mut();
        let callback = slot.get_or_insert_with(|| {
            Closure::new(|_: f64| {
                PUMP.with(|p| {
                    p.raf_pending.set(false);
                    p.last_frame_ms.set(now_ms());
                });
                pump(true);
                if running() {
                    schedule_frame();
                }
            })
        });
        if let Some(window) = web_sys::window() {
            if window
                .request_animation_frame(callback.as_ref().unchecked_ref())
                .is_ok()
            {
                p.raf_pending.set(true);
            }
        }
    });
}

/// The worker whose heartbeat keeps a hidden page's game going.
struct Ticker {
    worker: web_sys::Worker,
    _onmessage: Closure<dyn FnMut(web_sys::MessageEvent)>,
}

impl Ticker {
    fn new() -> Option<Ticker> {
        let source = js_sys::Array::of1(&JsValue::from_str(include_str!("../../web/tick-worker.js")));
        let options = web_sys::BlobPropertyBag::new();
        options.set_type("text/javascript");
        let blob = web_sys::Blob::new_with_str_sequence_and_options(&source, &options).ok()?;
        let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
        let worker = web_sys::Worker::new(&url);
        let _ = web_sys::Url::revoke_object_url(&url);
        let worker = worker.ok()?;
        let onmessage = Closure::<dyn FnMut(_)>::new(|_: web_sys::MessageEvent| pump_now());
        worker.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
        Some(Ticker {
            worker,
            _onmessage: onmessage,
        })
    }
}

impl Drop for Ticker {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.terminate();
    }
}

fn set_ticking(on: bool) {
    PUMP.with(|p| {
        let mut slot = p.ticker.borrow_mut();
        if slot.is_none() {
            if !on {
                return;
            }
            *slot = Ticker::new();
        }
        if let Some(ticker) = slot.as_ref() {
            let _ = ticker
                .worker
                .post_message(&JsValue::from_str(if on { "start" } else { "stop" }));
        }
    });
}

pub fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or(0.0)
}
