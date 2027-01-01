//! Tango: the library, netplay and replays behind a UI (`tango-ui`) that
//! a keyboard or a pad can drive whole. A desktop app, and the same app in
//! a browser (`web/`, `src/web`) and on a phone (`ios/`, `android/`,
//! `src/phone`).

mod app;
mod audio;
mod bindings;
mod build_view;
mod chart;
mod config;
#[cfg(desktop)]
mod discord;
mod fonts;
mod games;
mod host;
mod input;
mod library;
mod markdown;
mod nav;
mod pace;
#[cfg_attr(target_arch = "wasm32", path = "web/pad.rs")]
mod pad;
#[cfg(phone)]
mod phone;
#[cfg(desktop)]
mod platform;
mod session;
mod theme;
mod video;
#[cfg(target_arch = "wasm32")]
mod web;

use app::App;
use i_slint_backend_winit::{winit, EventResult, WinitWindowAccessor};
use slint::ComponentHandle;
use std::rc::Rc;
use std::time::Duration;
use tango_i18n::{self as i18n, t};
use tango_window::AppWindow;

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("the window: {0}")]
    Window(#[from] slint::PlatformError),
    #[cfg(not(target_arch = "wasm32"))]
    #[error("the background threads: {0}")]
    Threads(#[from] std::io::Error),
}

/// Command-line entry points, also used by Discord join requests.
#[cfg(desktop)]
#[derive(clap::Parser, Debug, Clone)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,
}

#[cfg(desktop)]
#[derive(clap::Subcommand, Debug, Clone)]
enum Command {
    /// Open the lobby for the given netplay link code. Used by
    /// `tango://join/<code>` style URI handlers and Discord "Join Game".
    Join { link_code: String },
}

#[cfg(desktop)]
pub fn main() {
    // (Before anything else, in the supervisor and the child alike.)
    kickup::Startup::default()
        // The player is asked again about an update that didn't go in.
        .apply_leftover(false)
        // Velopack starts the app again in the environment of the supervised
        // child that began the update. That is a new supervisor, not a child.
        .on_launched(platform::crash::clear_child_env)
        .run();
    if platform::crash::is_child() {
        // The app itself. Its stderr goes to the supervisor's log file, so
        // a panic's backtrace (RUST_BACKTRACE=1, as the supervisor sets it)
        // lands there.
        if let Err(e) = run_app() {
            eprintln!("the app exited with an error: {e}");
            std::process::exit(1);
        }
        return;
    }
    // Parsed here too, so `--help` and bad arguments end here without
    // starting the app; the app reads its own from `std::env::args`.
    let _args = <Args as clap::Parser>::parse();
    // The supervisor: the log file, the app as a child process, and a
    // dialog when it ends badly.
    match platform::crash::supervisor::run() {
        Ok(code) => std::process::exit(code),
        Err(e) => {
            eprintln!("crash supervisor failed: {e:?}");
            std::process::exit(2);
        }
    }
}

/// In a browser: the page's files read in, then the app, in the canvas
/// the page has for it (`web/index.html`).
#[cfg(target_arch = "wasm32")]
pub fn main() {
    web::start();
    wasm_bindgen_futures::spawn_local(async {
        web::storage::load().await;
        if let Err(e) = run_page() {
            log::error!("the app couldn't start: {e}");
        }
    });
}

/// On a phone: iOS runs the program; Android's activity, the library
/// ([`phone`]).
#[cfg(phone)]
pub fn main() {
    phone::main();
}

#[cfg(target_arch = "wasm32")]
fn run_page() -> Result<(), Error> {
    use wasm_bindgen::JsCast as _;
    // (An event loop that is spawned, not run: the page's start returns,
    // and the loop goes on in the page's.)
    let backend = i_slint_backend_winit::Backend::builder()
        .with_spawn_event_loop(true)
        .build()?;
    slint::platform::set_platform(Box::new(backend)).map_err(|e| slint::PlatformError::Other(e.to_string()))?;
    let mut config = config::Config::load(&library::STORAGE);
    if config.host.nickname.is_none() {
        config.host.nickname = web::storage::earlier_nickname();
    }
    let canvas = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("canvas"))
        .and_then(|c| c.dyn_into::<web_sys::HtmlCanvasElement>().ok());
    if let Some(canvas) = &canvas {
        web::defer_canvas_focus(canvas);
        web::mend_pointers(canvas);
    }
    let zoom = config.host.ui_scale;
    let window = open(config, None)?;
    window.ui.show()?;
    fit(&window.ui, zoom);
    if let Some(canvas) = &canvas {
        let ui = window.ui.as_weak();
        web::follow_field(canvas, move || {
            let Some(ui) = ui.upgrade() else {
                return Default::default();
            };
            let (nav, scale) = (ui.global::<tango_ui::Nav>(), ui.window().scale_factor());
            (
                nav.get_x() * scale,
                nav.get_y() * scale,
                nav.get_w() * scale,
                nav.get_h() * scale,
            )
        });
    }
    // A page going away ends the game as a closed window does: a match
    // tells its opponent, a replay being recorded is written.
    let state = Rc::downgrade(&window.app);
    web::on_page_hidden(move || {
        if let Some(app) = state.upgrade() {
            if let Ok(mut app) = app.try_borrow_mut() {
                let _ = app.quit();
            }
        }
    });
    slint::run_event_loop()?;
    // The page has them from here.
    std::mem::forget(window);
    Ok(())
}

/// The window and the app in it, as both a desktop and a page open them.
struct Window {
    ui: AppWindow,
    app: Rc<std::cell::RefCell<App>>,
    _pads: slint::Timer,
}

fn open(config: config::Config, link_code: Option<String>) -> Result<Window, Error> {
    let ui = AppWindow::new()?;
    // (As the settings left it.)
    ui.window().set_fullscreen(config.host.fullscreen);
    ui.global::<tango_ui::Shell>().set_fullscreen(config.host.fullscreen);
    theme::apply(&ui, config.host.theme, config.host.accent);
    ui.global::<tango_ui::Host>().set_sandboxed(cfg!(not(desktop)));
    ui.global::<tango_ui::Host>().set_mobile(cfg!(phone));
    let app = App::new(ui.clone_strong(), config);
    if let Some(code) = link_code {
        app.borrow_mut().join(code);
    }

    // The keys, before Slint sees them, and what says the pointer was used.
    let state = Rc::downgrade(&app);
    ui.window().on_winit_window_event(move |_, event| {
        use winit::event::WindowEvent;
        let Some(app) = state.upgrade() else {
            return EventResult::Propagate;
        };
        // (The app is busy only inside a call of its own that reached the
        // window: the event is Slint's.)
        let Ok(mut app) = app.try_borrow_mut() else {
            return EventResult::Propagate;
        };
        match event {
            WindowEvent::KeyboardInput { event, .. } if app.key(event) => return EventResult::PreventDefault,
            WindowEvent::ModifiersChanged(held) => app.modifiers(held.state()),
            WindowEvent::Ime(winit::event::Ime::Preedit(text, _)) => app.composing(!text.is_empty()),
            WindowEvent::Ime(winit::event::Ime::Commit(_) | winit::event::Ime::Disabled) => app.composing(false),
            // (A thumb on the pad over a game is the pad's.)
            WindowEvent::Touch(touch) if app.pad_touch(touch) => return EventResult::PreventDefault,
            WindowEvent::CursorMoved { .. }
            | WindowEvent::MouseInput { .. }
            | WindowEvent::MouseWheel { .. }
            | WindowEvent::Touch(_) => app.pointer(),
            WindowEvent::Focused(front) => app.front(*front),
            WindowEvent::Moved(_) => app.moved(),
            // (Android's is `phone::LifeCycle`'s.)
            #[cfg(target_os = "ios")]
            WindowEvent::Occluded(away) => app.background(*away),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                // (Once Slint has taken the new size.)
                let state = state.clone();
                slint::Timer::single_shot(Duration::ZERO, move || {
                    if let Some(app) = state.upgrade() {
                        if let Ok(mut app) = app.try_borrow_mut() {
                            app.resized();
                        }
                    }
                });
            }
            _ => {}
        }
        EventResult::Propagate
    });

    let pads = slint::Timer::default();
    let state = Rc::downgrade(&app);
    pads.start(slint::TimerMode::Repeated, Duration::from_millis(16), move || {
        if let Some(app) = state.upgrade() {
            if let Ok(mut app) = app.try_borrow_mut() {
                app.poll_pads();
            }
        }
    });
    Ok(Window { ui, app, _pads: pads })
}

#[cfg(desktop)]
fn run_app() -> Result<(), Error> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn,tango=info")).init();
    // Native crashes (in the emulators' or the network's C code) are
    // written out by the supervisor, if one started this process; Rust
    // panics are logged. Left installed for the life of the process.
    std::mem::forget(platform::crash::client::install(platform::crash::client::connect()));
    let args = <Args as clap::Parser>::parse();
    let link_code = args.command.map(|Command::Join { link_code }| link_code);
    let threads = tokio::runtime::Runtime::new()?;
    let _threads = threads.enter();
    let mut config = config::Config::load(&library::STORAGE);
    let geometry = restore_geometry(&mut config);
    // (Slint makes its windows see-through, which leaves the macOS title
    // bar showing what is behind the window: ours is opaque.)
    let software = platform::crash::software_renderer();
    let selector = slint::BackendSelector::new().backend_name("winit".into());
    let selector = match software {
        true => selector.renderer_name("software".into()),
        false => selector,
    };
    selector
        .with_winit_window_attributes_hook(move |attributes| {
            let attributes = attributes
                .with_transparent(false)
                .with_min_inner_size(winit::dpi::LogicalSize::new(MINIMUM_SIZE.0, MINIMUM_SIZE.1))
                .with_maximized(geometry.maximized);
            match geometry.position {
                Some((x, y)) => attributes.with_position(winit::dpi::LogicalPosition::new(x, y)),
                None => attributes,
            }
        })
        .select()?;

    let (size, zoom) = (geometry.size, config.host.ui_scale);
    let window = open(config, link_code)?;
    let (ui, app) = (&window.ui, &window.app);

    // (Whether the window was ever drawn: one the GPU couldn't draw goes
    // to the software renderer, by the supervisor's hand.)
    let drawn = Rc::new(std::cell::Cell::new(software));
    let seen = drawn.clone();
    let _ = ui.window().set_rendering_notifier(move |state, _| {
        if matches!(state, slint::RenderingState::AfterRendering) {
            seen.set(true);
        }
    });
    let no_gpu = |e: slint::PlatformError| {
        if !drawn.get() {
            log::error!("the window couldn't be drawn with the GPU: {e}");
            config::flush();
            std::process::exit(platform::crash::NO_RENDERER_EXIT);
        }
        e
    };
    // (Before it is shown: winit's window is only made once the event loop
    // runs, at the size Slint was given by then, or else the preferred one.)
    if let Some((width, height)) = size {
        ui.window().set_size(slint::LogicalSize::new(width, height));
    }
    ui.show().map_err(no_gpu)?;
    fit(ui, zoom);
    // (The window is up with the size it was given: it's fine to give
    // again.)
    let state = Rc::downgrade(app);
    slint::Timer::single_shot(Duration::ZERO, move || {
        if let Some(app) = state.upgrade() {
            app.borrow_mut().window_opened();
        }
    });
    // (winit sets up the app's delegate as the event loop starts.)
    #[cfg(target_os = "macos")]
    slint::Timer::single_shot(Duration::ZERO, platform::mac_quit::install);
    slint::run_event_loop().map_err(no_gpu)?;

    // The opponent is told that the match, or the lobby, is left, before
    // the threads that would say so go.
    let goodbye = app.borrow_mut().quit();
    if let Some(said) = goodbye {
        let _ = threads.block_on(async { tokio::time::timeout(Duration::from_millis(1500), said).await });
    }
    config::flush();
    Ok(())
}

/// The size every screen is laid out at.
const REFERENCE: (f32, f32) = (1280.0, 800.0);

/// The least size of a screen on a phone held upright.
const UPRIGHT: (f32, f32) = (400.0, 720.0);

/// The widest an upright window is a phone's (logical pixels): wider, the
/// reference size still fits it large enough to read. (No window of a
/// computer's is as narrow: `MINIMUM_SIZE`.)
const PHONE_WIDTH: f64 = 900.0;

/// How far a phone's notch, corners and bars reach into the window from
/// each side (left, top, right, bottom), in its pixels. (A desktop's window
/// has none, and the page keeps its canvas clear of them.)
fn safe_area(ui: &AppWindow) -> [f32; 4] {
    #[cfg(phone)]
    return phone::safe_area(ui.window());
    #[cfg(not(phone))]
    {
        let _ = ui;
        [0.0; 4]
    }
}

/// Move the screens up as far as it takes for the field being typed in to
/// be clear of the keyboard on the screen.
#[cfg(phone)]
fn lift(ui: &AppWindow) {
    use tango_ui::Nav;
    let window = ui.window();
    let nav = ui.global::<Nav>();
    let unit = window.scale_factor();
    let keyboard = (phone::keyboard(ui) / unit).max(ui.get_keyboard());
    // (With what is right under it, a dialog's buttons, where there is room.)
    let foot = (nav.get_safe_top() + nav.get_y() + nav.get_h() + 120.0).min(window.size().height as f32 / unit);
    let above = window.size().height as f32 / unit - keyboard;
    nav.set_lift(if keyboard > 0.0 { (foot - above).max(0.0) } else { 0.0 });
}

/// How tall a screen in two columns is, at the least, for Play to have its
/// list of saves on it: less has a button for them, as a phone's does.
const LISTED: f32 = 436.0;

/// The least room the screens are laid out in as they are at the reference
/// size (a UI scale of 125% has it): with less, they are as on a phone.
const ROOMY: (f32, f32) = (1000.0, 620.0);

/// How wide a window is, at the least, for a list and what is chosen in it
/// side by side; and how tall, for the key hints.
const PANES: f32 = 800.0;
const HINTED: f32 = 500.0;

/// Set the window's scale so the reference size fits it whole: a larger
/// window is the same screen larger. At a UI scale of `zoom` the screens are
/// drawn that much smaller, with the room that leaves, or larger. Larger,
/// there is less room than the reference size: they tighten, and past what
/// they can (`ROOMY`) what is on them is laid out as on a phone, between the
/// same bars. (A phone held upright has none to spare either way; and the
/// first run's questions, which don't scroll, are never drawn larger.)
pub(crate) fn fit(ui: &AppWindow, zoom: f32) {
    let window = ui.window();
    let size = window.size();
    if size.width == 0 || size.height == 0 {
        return;
    }
    let logical = window.with_winit_window(|w| w.scale_factor()).unwrap_or(1.0);
    // (Of the screen, what no notch or bar is over.)
    let [left, top, right, bottom] = safe_area(ui);
    let width = (size.width as f32 - left - right).max(1.0);
    let height = (size.height as f32 - top - bottom).max(1.0);
    let first_run = ui.global::<tango_ui::Shell>().get_screen() == tango_ui::Screen::Welcome;
    let zoom = if first_run { zoom.min(1.0) } else { zoom };
    let upright = height > width && f64::from(width) / logical < PHONE_WIDTH;
    let least = if upright {
        UPRIGHT
    } else {
        (REFERENCE.0 / zoom, REFERENCE.1 / zoom)
    };
    let scale = (width / least.0).min(height / least.1);
    let room = (width / scale, height / scale);
    let phone = upright || room.0 < ROOMY.0 || room.1 < ROOMY.1;
    let split = phone && !upright && (width > height || room.1 < UPRIGHT.1);
    let theme = ui.global::<tango_ui::Theme>();
    theme.set_phone(phone);
    theme.set_split(split);
    theme.set_tabs_below(upright);
    theme.set_panes(!upright && room.0 >= PANES);
    theme.set_hinted(!upright && room.1 >= HINTED);
    ui.global::<tango_window::PlayView>()
        .set_saves_listed(!phone || (split && room.1 >= LISTED));
    let nav = ui.global::<tango_ui::Nav>();
    nav.set_safe_left(left / scale);
    nav.set_safe_top(top / scale);
    nav.set_safe_right(right / scale);
    nav.set_safe_bottom(bottom / scale);
    if (window.scale_factor() - scale).abs() < 0.001 {
        return;
    }
    window.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: scale });
    window.dispatch_event(slint::platform::WindowEvent::Resized {
        size: size.to_logical(scale),
    });
}

#[cfg(desktop)]
/// The smallest the window may be (logical pixels).
const MINIMUM_SIZE: (f64, f64) = (960.0, 720.0);

#[cfg(desktop)]
/// The largest a window's side may be, in pixels of the screen: a size
/// kept from a screen of a lower scale can ask for more on one of a higher
/// one.
const MAXIMUM_SIDE: f32 = 8192.0;

#[cfg(desktop)]
/// How the window opens, as it was left.
#[derive(Clone, Copy)]
struct Geometry {
    size: Option<(f32, f32)>,
    maximized: bool,
    /// A fullscreen window's place, for its screen.
    position: Option<(f32, f32)>,
}

#[cfg(desktop)]
/// The window's size and state as they were left, unless the last start
/// never got its window up with them (then they are dropped); and a
/// mark, until it is up this time, that this one is trying.
fn restore_geometry(config: &mut config::Config) -> Geometry {
    let host = &mut config.host;
    if host.window_geometry_unverified {
        log::warn!(
            "the last start never opened its window at {:?}: not trying it again",
            host.last_window_size
        );
        host.last_window_size = None;
        host.last_window_maximized = false;
        config.changed("last_window_size");
        config.changed("last_window_maximized");
    }
    let host = &mut config.host;
    host.window_geometry_unverified = true;
    config.changed("window_geometry_unverified");
    config.save(&library::STORAGE);
    let host = &config.host;
    let size = host
        .last_window_size
        .filter(|(w, h)| w.is_finite() && h.is_finite())
        .map(|(w, h)| {
            (
                w.clamp(MINIMUM_SIZE.0 as f32, MAXIMUM_SIDE),
                h.clamp(MINIMUM_SIZE.1 as f32, MAXIMUM_SIDE),
            )
        });
    Geometry {
        size: size.filter(|_| !host.fullscreen),
        maximized: host.last_window_maximized && !host.fullscreen,
        position: host.last_window_position.filter(|_| host.fullscreen),
    }
}
