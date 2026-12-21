//! Tango in a browser: what the page has in place of the desktop's
//! files, threads, sound device, clipboard and dialogs.
//!
//! The UI and everything under it are the desktop app's. What differs:
//! - the files are an IndexedDB mirror held in memory ([`storage`]), so
//!   the library's synchronous [`tango_library::Storage`] still holds;
//! - HTTP is `fetch` ([`http`]);
//! - a game runs on the page's thread, advanced by elapsed time from the
//!   animation frames, a worker's heartbeat and the sound's reports
//!   ([`pump`]), since the page has no thread to give it (the DS pair's
//!   own workers aside);
//! - sound goes out through an `AudioWorklet` ([`audio`]);
//! - on a phone or a tablet, a game has a pad on the screen ([`pad`]);
//! - ROMs, saves and replays come in through the browser's file picker
//!   and go out as downloads.
//!
//! The page must be cross-origin isolated (`web/_headers`, `web/serve.py`):
//! the module's memory is shared, for the DS engine's threads.

pub mod audio;
pub mod http;
pub mod pad;
pub mod pump;
pub mod storage;
pub mod wakelock;

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

/// Where the page's data lives in [`storage`]: the library's folders
/// hang off the root, and the settings beside them (as the browser
/// build before this one kept them, so its files carry over).
pub const DATA_ROOT: &str = "/";
pub const CONFIG_PATH: &str = "/config.json";

/// What the page has to set up before anything else runs.
pub fn start() {
    // Panics reach the console as a stack trace, not as "unreachable".
    console_error_panic_hook::set_once();
    let _ = console_log::init_with_level(log::Level::Info);
    // Where this module's wasm-bindgen glue is served from (`build.sh`
    // names it): the DS engine's workers boot from it, and can't find it
    // from inside the module.
    if let Some(window) = web_sys::window() {
        if let Ok(url) = web_sys::Url::new_with_base("tango.js", &window.location().href().unwrap_or_default()) {
            tango_match::hosting::set_wasm_glue_url(url.href());
        }
    }
}

/// Hand the canvas's focus and blur to winit a moment late.
///
/// Slint takes key presses for a text field from a hidden input of its own,
/// outside winit's loop, and moves the focus back to the canvas as the
/// field lets go (an edit ending, the screen it was on closing). The
/// browser tells the canvas at once, winit (not busy) answers at once, and
/// Slint is entered again in the middle of what it was doing: a `changed`
/// handler run twice, or one of a screen being dropped. Held back here (as
/// the browser's own events reach the canvas, before winit's listeners)
/// and given again as the page's next microtask, they reach a Slint that
/// has finished.
pub fn defer_canvas_focus(canvas: &web_sys::HtmlCanvasElement) {
    for kind in ["focus", "blur"] {
        let target = canvas.clone();
        let deferral = Closure::<dyn Fn(web_sys::FocusEvent)>::new(move |event: web_sys::FocusEvent| {
            // (The one given again is the page's own, and goes through.)
            if !event.is_trusted() {
                return;
            }
            event.stop_immediate_propagation();
            let (target, kind) = (target.clone(), event.type_());
            wasm_bindgen_futures::spawn_local(async move {
                if let Ok(again) = web_sys::FocusEvent::new(&kind) {
                    let _ = target.dispatch_event(&again);
                }
            });
        });
        let options = web_sys::AddEventListenerOptions::new();
        options.set_capture(true);
        let _ = canvas.add_event_listener_with_callback_and_add_event_listener_options(
            kind,
            deferral.as_ref().unchecked_ref(),
            &options,
        );
        // (For as long as the page is.)
        deferral.forget();
    }
}

/// How many of the canvas's pixels make one of the page's: the screen's
/// pixel ratio, except in a browser imitating a device (Chrome's device
/// toolbar), which says the device's ratio but gives the canvas pixels at
/// its own screen's. The app is laid out in the canvas's.
pub fn density() -> f64 {
    let ratio = || web_sys::window().map_or(1.0, |w| w.device_pixel_ratio());
    let Some(canvas) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("canvas"))
        .and_then(|c| c.dyn_into::<web_sys::HtmlCanvasElement>().ok())
    else {
        return ratio();
    };
    let width = canvas.get_bounding_client_rect().width();
    if width > 0.0 && canvas.width() > 0 {
        f64::from(canvas.width()) / width
    } else {
        ratio()
    }
}

/// Mend the canvas's pointer events, before winit's listeners read them.
///
/// Safari numbers touches below zero, which winit hands on as a number too
/// large for Slint: it panics, at the first tap on an iPhone. The number
/// only has to tell one finger from another, so it goes in without its
/// sign.
///
/// winit takes where a pointer is in the page's pixels times the pixel
/// ratio, for where it is in the canvas's. Where those differ
/// ([`density`]), every press would land as many times farther from the
/// canvas's corner, so where it is goes in scaled by the difference
/// (a move's coalesced events too: winit reads those).
pub fn mend_pointers(canvas: &web_sys::HtmlCanvasElement) {
    let mend = Closure::<dyn Fn(web_sys::PointerEvent)>::new(|event: web_sys::PointerEvent| {
        let set = |on: &JsValue, name: &str, value: JsValue| {
            let property = js_sys::Object::new();
            let _ = js_sys::Reflect::set(&property, &"value".into(), &value);
            let _ = js_sys::Reflect::define_property(on.unchecked_ref::<js_sys::Object>(), &name.into(), &property);
        };
        let id = event.pointer_id();
        if id < 0 && event.pointer_type() == "touch" {
            set(&event, "pointerId", (id & i32::MAX).into());
        }
        let ratio = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio());
        let by = density() / ratio;
        // (Rounding the canvas's size doesn't count.)
        if (by - 1.0).abs() < 0.01 {
            return;
        }
        let scale = |event: &JsValue| {
            for name in ["offsetX", "offsetY"] {
                let at = js_sys::Reflect::get(event, &name.into()).ok().and_then(|v| v.as_f64());
                set(event, name, (at.unwrap_or(0.0) * by).into());
            }
        };
        scale(&event);
        if event.type_() == "pointermove" {
            let coalesced = js_sys::Reflect::get(&event, &"getCoalescedEvents".into()).ok();
            if coalesced.as_ref().is_some_and(|f| f.is_function()) {
                event.get_coalesced_events().iter().for_each(|e| scale(&e));
            }
        }
    });
    let options = web_sys::AddEventListenerOptions::new();
    options.set_capture(true);
    for kind in ["pointerdown", "pointermove", "pointerup", "pointercancel"] {
        let _ = canvas.add_event_listener_with_callback_and_add_event_listener_options(
            kind,
            mend.as_ref().unchecked_ref(),
            &options,
        );
    }
    // (For as long as the page is.)
    mend.forget();
}

/// Put that hidden input of Slint's where the field being typed in is.
///
/// Slint lays it over the whole canvas. Where it is, is where the browser
/// shows the words an input method offers, and what the page keeps above a
/// phone's keyboard (`web/index.html`). `field` says where the field is, in
/// the canvas's pixels (x, y, width, height).
pub fn follow_field(canvas: &web_sys::HtmlCanvasElement, field: impl Fn() -> (f32, f32, f32, f32) + 'static) {
    let Some(document) = canvas.owner_document() else {
        return;
    };
    let canvas = canvas.clone();
    let follow = Closure::<dyn Fn(web_sys::FocusEvent)>::new(move |event: web_sys::FocusEvent| {
        let Some(input) = event
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
        else {
            return;
        };
        let density = density();
        let at = canvas.get_bounding_client_rect();
        let (x, y, w, h) = field();
        let place = [
            ("left", at.left() + f64::from(x) / density),
            ("top", at.top() + f64::from(y) / density),
            ("width", f64::from(w) / density),
            ("height", f64::from(h) / density),
        ];
        for (side, to) in place {
            let _ = input.style().set_property(side, &format!("{to}px"));
        }
    });
    let _ = document.add_event_listener_with_callback("focusin", follow.as_ref().unchecked_ref());
    // (For as long as the page is.)
    follow.forget();
}

/// Open `url` in a new tab.
pub fn open_url(url: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or("no window")?;
    window
        .open_with_url_and_target(url, "_blank")
        .map(|_| ())
        .map_err(|e| format!("{e:?}"))
}

/// Hand `bytes` to the browser as a download called `name`.
pub fn download(bytes: &[u8], name: &str) {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence(&parts) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Ok(link) = document.create_element("a") {
        let link: web_sys::HtmlAnchorElement = link.unchecked_into();
        link.set_href(&url);
        link.set_download(name);
        link.click();
    }
    // (After the click has taken it: the download holds its own copy.)
    let _ = web_sys::Url::revoke_object_url(&url);
}

/// Put `text` on the clipboard.
pub fn copy_text(text: &str) -> Result<(), String> {
    let clipboard = clipboard()?;
    let write = js_sys::Reflect::get(&clipboard, &"writeText".into()).map_err(|e| format!("{e:?}"))?;
    let write: js_sys::Function = write.dyn_into().map_err(|_| "no writeText")?;
    // (A promise: what becomes of it is the browser's to say.)
    write
        .call1(&clipboard, &JsValue::from_str(text))
        .map(|_| ())
        .map_err(|e| format!("{e:?}"))
}

/// Put a PNG on the clipboard.
pub fn copy_png(png: &[u8]) -> Result<(), String> {
    let clipboard = clipboard()?;
    let window = web_sys::window().ok_or("no window")?;
    // `ClipboardItem` is behind web-sys's unstable APIs: built by name.
    let constructor = js_sys::Reflect::get(&window, &"ClipboardItem".into()).map_err(|e| format!("{e:?}"))?;
    let constructor: js_sys::Function = constructor.dyn_into().map_err(|_| "no ClipboardItem")?;
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("image/png");
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(png));
    let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options).map_err(|e| format!("{e:?}"))?;
    let items = js_sys::Object::new();
    js_sys::Reflect::set(&items, &"image/png".into(), &blob).map_err(|e| format!("{e:?}"))?;
    let item = js_sys::Reflect::construct(&constructor, &js_sys::Array::of1(&items)).map_err(|e| format!("{e:?}"))?;
    let write = js_sys::Reflect::get(&clipboard, &"write".into()).map_err(|e| format!("{e:?}"))?;
    let write: js_sys::Function = write.dyn_into().map_err(|_| "no write")?;
    write
        .call1(&clipboard, &js_sys::Array::of1(&item))
        .map(|_| ())
        .map_err(|e| format!("{e:?}"))
}

fn clipboard() -> Result<JsValue, String> {
    let navigator: JsValue = web_sys::window().ok_or("no window")?.navigator().into();
    let clipboard = js_sys::Reflect::get(&navigator, &"clipboard".into()).map_err(|e| format!("{e:?}"))?;
    if clipboard.is_undefined() {
        // (Only a secure page has one.)
        return Err("this page has no clipboard".into());
    }
    Ok(clipboard)
}

/// A file the player picked: its name and what is in it.
pub struct Picked {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// Ask for files, through the browser's own picker, with no filter (see
/// `app::files`). Nothing comes back if the picker is dismissed.
///
/// Called from a key or a click: browsers open a picker only from what
/// the player just did.
pub async fn pick_files() -> Vec<Picked> {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return vec![];
    };
    let Ok(input) = document.create_element("input") else {
        return vec![];
    };
    let input: web_sys::HtmlInputElement = input.unchecked_into();
    input.set_type("file");
    input.set_multiple(true);
    let (tx, rx) = futures::channel::oneshot::channel::<()>();
    let tx = Rc::new(RefCell::new(Some(tx)));
    let changed = {
        let tx = tx.clone();
        Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
            if let Some(tx) = tx.borrow_mut().take() {
                let _ = tx.send(());
            }
        })
    };
    input.set_onchange(Some(changed.as_ref().unchecked_ref()));
    // (Dismissed, a picker says so with `cancel`, where there is one.)
    let _ = input.add_event_listener_with_callback("cancel", changed.as_ref().unchecked_ref());
    input.click();
    let _ = rx.await;
    drop(changed);
    let Some(files) = input.files() else {
        return vec![];
    };
    let mut picked = vec![];
    for i in 0..files.length() {
        let Some(file) = files.get(i) else { continue };
        match wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await {
            Ok(buffer) => picked.push(Picked {
                name: file.name(),
                bytes: js_sys::Uint8Array::new(&buffer).to_vec(),
            }),
            Err(e) => log::warn!("reading {}: {e:?}", file.name()),
        }
    }
    picked
}

/// Call `then` as the page goes away (closed, reloaded, navigated off; on
/// a phone, also put in the background for good). `pagehide`, not
/// `beforeunload`: it is the one every browser sends, phones' included.
pub fn on_page_hidden(then: impl Fn() + 'static) {
    let Some(window) = web_sys::window() else { return };
    let then = Closure::<dyn Fn()>::new(then);
    let _ = window.add_event_listener_with_callback("pagehide", then.as_ref().unchecked_ref());
    // (For as long as the page is.)
    then.forget();
}

/// Give the page's event loop a turn. A `MessageChannel` round trip
/// rather than a timer, which a background tab clamps to one a second.
pub async fn yield_to_page() {
    let Ok(channel) = web_sys::MessageChannel::new() else {
        tango_platform::sleep(std::time::Duration::ZERO).await;
        return;
    };
    let (tx, rx) = futures::channel::oneshot::channel::<()>();
    let tx = Rc::new(RefCell::new(Some(tx)));
    let on_message = Closure::once(move |_: web_sys::MessageEvent| {
        if let Some(tx) = tx.borrow_mut().take() {
            let _ = tx.send(());
        }
    });
    let port = channel.port1();
    port.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    port.start();
    let _ = channel.port2().post_message(&JsValue::NULL);
    let _ = rx.await;
    port.set_onmessage(None);
    drop(on_message);
}
