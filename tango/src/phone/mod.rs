//! The app on a phone: how it starts, and what it asks of iOS (`ios.rs`)
//! and Android (`android.rs`), said once for both.
//!
//! A phone's app has folders only it sees. Files come in and go out through
//! the system's own dialogs (`tayne::files`).

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "ios")]
mod ios;

#[cfg(target_os = "android")]
use android as system;
#[cfg(target_os = "ios")]
use ios as system;

pub use system::{keep_awake, open_url, safe_area};

use i_slint_backend_winit::winit;
use i_slint_backend_winit::{CustomApplicationHandler, EventResult};
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::Duration;
use tango_window::AppWindow;

/// The app's own folders.
#[derive(Clone)]
pub struct Folders {
    pub settings: PathBuf,
    /// The ROMs, saves, patches and replays.
    pub data: PathBuf,
    pub cache: PathBuf,
}

pub fn folders() -> Folders {
    static FOLDERS: OnceLock<Folders> = OnceLock::new();
    FOLDERS.get_or_init(system::folders).clone()
}

thread_local! {
    static WINDOW: RefCell<Option<slint::Weak<AppWindow>>> = const { RefCell::new(None) };
    #[cfg(target_os = "android")]
    static APP: RefCell<std::rc::Weak<RefCell<crate::app::App>>> = const { RefCell::new(std::rc::Weak::new()) };
}

fn window() -> Option<AppWindow> {
    WINDOW.with_borrow(|w| w.as_ref()?.upgrade())
}

/// The app left the screen, or is back on it. (Of iOS, winit says it to the
/// window.)
#[cfg(target_os = "android")]
fn background(away: bool) {
    if let Some(app) = APP.with_borrow(|a| a.upgrade()) {
        app.borrow_mut().background(away);
    }
}

/// iOS runs the program. (Android's activity starts the app itself.)
pub fn main() {
    #[cfg(target_os = "ios")]
    run();
}

/// The app, from its start to its end.
fn run() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn,tango=info")).init();
    if let Err(e) = try_run() {
        log::error!("the app stopped: {e}");
    }
}

fn try_run() -> Result<(), crate::Error> {
    let threads = tokio::runtime::Runtime::new()?;
    let _threads = threads.enter();
    let backend = system::backend(i_slint_backend_winit::Backend::builder())
        .with_custom_application_handler(Box::new(LifeCycle::default()))
        .build()?;
    slint::platform::set_platform(Box::new(backend)).map_err(|e| slint::PlatformError::Other(e.to_string()))?;

    let config = crate::config::Config::load(&crate::library::STORAGE);
    let window = crate::open(config, None)?;
    WINDOW.set(Some(window.ui.as_weak()));
    #[cfg(target_os = "android")]
    APP.set(Rc::downgrade(&window.app));
    // (Winit passes on no word of the bars and the keyboard coming and
    // going, so both are looked at; and the scale, which Slint sets back as
    // Android gives the app a new window.)
    let around = slint::Timer::default();
    let app = Rc::downgrade(&window.app);
    let last = RefCell::new(None);
    around.start(slint::TimerMode::Repeated, Duration::from_millis(50), move || {
        let (Some(ui), Some(app)) = (self::window(), app.upgrade()) else {
            return;
        };
        crate::lift(&ui);
        let around = || (safe_area(ui.window()), ui.window().scale_factor());
        if last.borrow().as_ref() != Some(&around()) {
            if let Ok(mut app) = app.try_borrow_mut() {
                app.resized();
                last.replace(Some(around()));
            }
        }
    });
    window.ui.show()?;
    // (Its window goes while an Android app is in the background, which
    // isn't its end.)
    slint::run_event_loop_until_quit()?;
    let _ = window.app.borrow_mut().quit();
    crate::config::flush();
    Ok(())
}

/// How far up from the window's foot the keyboard on the screen reaches, in
/// the window's pixels.
pub fn keyboard(ui: &AppWindow) -> f32 {
    system::keyboard(ui.window())
}

/// The app coming and going, as winit says it.
#[derive(Default)]
struct LifeCycle {
    /// The system has given it a window to draw in.
    shown: bool,
}

impl CustomApplicationHandler for LifeCycle {
    fn resumed(&mut self, _: &winit::event_loop::ActiveEventLoop) -> EventResult {
        self.shown = true;
        system::resumed();
        #[cfg(target_os = "android")]
        background(false);
        EventResult::Propagate
    }

    fn suspended(&mut self, _: &winit::event_loop::ActiveEventLoop) -> EventResult {
        self.shown = false;
        system::suspended();
        #[cfg(target_os = "android")]
        background(true);
        EventResult::Propagate
    }

    #[cfg(target_os = "android")]
    fn about_to_wait(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) -> EventResult {
        if self.shown {
            return EventResult::Propagate;
        }
        // (Slint would make the app's window now, with nothing to draw it
        // in. All it is needed for here is its timers.)
        if let Some(next) = slint::platform::duration_until_next_timer_update() {
            event_loop.set_control_flow(winit::event_loop::ControlFlow::wait_duration(next));
        }
        EventResult::PreventDefault
    }
}
