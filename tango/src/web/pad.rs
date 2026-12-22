//! The pad on the screen, over a game on a phone or a tablet: a D-pad, the
//! console's buttons, and the game's menu.
//!
//! Its controls are the page's own elements over the canvas (`style.css`
//! places them, and shows them only where the main pointer is a finger).
//! Slint follows one finger at a time; a pad needs a thumb on each side.
//! Between its controls the touches go to the canvas, a DS's stylus among
//! them.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use tango_session::keys;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

const DIRECTIONS: u32 = keys::UP | keys::DOWN | keys::LEFT | keys::RIGHT;

/// The part of the D-pad's radius in its middle that is no direction.
const DEAD: f64 = 0.27;

/// How far off an axis, as the tangent of the angle, a thumb is still on it
/// (22.5°): straight lines are easy to hold, and diagonals are meant.
const STRAIGHT: f64 = 0.414;

/// The shoulders' height, at the top of the page (`style.css`); or, held
/// upright, the menu button's.
const SHOULDERS: f64 = 40.0;

/// The height of what is under a game's picture on a phone held upright, up
/// to the top of the shoulders (`style.css`).
const FOOT: f64 = 306.0;

thread_local! {
    static HELD: Cell<u32> = const { Cell::new(0) };
    static PAD: RefCell<Option<Pad>> = const { RefCell::new(None) };
}

struct Pad {
    whole: web_sys::HtmlElement,
    /// Each control, and the buttons it can hold.
    controls: Vec<(web_sys::HtmlElement, u32)>,
}

/// Put the pad in the page, hidden. `changed` is called when what it holds
/// is something else, `menu` when its menu button is pressed.
pub fn install(changed: impl Fn() + 'static, menu: impl Fn() + 'static) {
    if let Err(e) = build(Rc::new(changed), menu) {
        log::error!("no pad on the screen: {e:?}");
    }
}

/// Show the pad of a console with the buttons `keys`, or take it away, and
/// with it what it held.
pub fn show(_ui: &tango_window::AppWindow, keys: Option<u32>) {
    PAD.with_borrow(|pad| {
        let Some(pad) = pad else { return };
        let _ = pad.whole.class_list().toggle_with_force("shown", keys.is_some());
        for (control, holds) in &pad.controls {
            // (A DS has two buttons more.)
            control.set_hidden(keys.is_some_and(|keys| keys & holds == 0));
            if keys.is_none() {
                let _ = control.class_list().remove_1("held");
            }
        }
    });
    if keys.is_none() {
        HELD.set(0);
    }
}

/// The buttons held on it.
pub fn held() -> u32 {
    HELD.get()
}

/// The room it takes at the top of the page and at the bottom, in the
/// canvas's pixels. (None at the bottom on its side: the thumbs are at the
/// picture's sides there.)
pub fn room(_ui: &tango_window::AppWindow) -> (f32, f32) {
    let density = crate::web::density();
    let foot = if matches("(orientation: portrait)") { FOOT } else { 0.0 };
    ((SHOULDERS * density) as f32, (foot * density) as f32)
}

/// Whether this is a page the pad shows on.
pub fn wanted() -> bool {
    matches("(pointer: coarse)")
}

fn matches(query: &str) -> bool {
    web_sys::window()
        .and_then(|w| w.match_media(query).ok().flatten())
        .is_some_and(|m| m.matches())
}

fn build(changed: Rc<dyn Fn()>, menu: impl Fn() + 'static) -> Result<(), JsValue> {
    let document = web_sys::window().and_then(|w| w.document()).ok_or("no document")?;
    let element = |class: &str| -> Result<web_sys::HtmlElement, JsValue> {
        let element: web_sys::HtmlElement = document.create_element("div")?.unchecked_into();
        element.set_class_name(class);
        Ok(element)
    };
    let whole = element("pad")?;
    let mut controls = vec![];

    let dpad = element("pad-directions")?;
    dpad.set_inner_html(include_str!("../../../tango-ui/ui/icons/dpad.svg"));
    follow(&dpad, DIRECTIONS, changed.clone(), direction)?;
    whole.append_child(&dpad)?;
    controls.push((dpad, DIRECTIONS));

    for (class, label, key) in [
        ("pad-a", "A", keys::A),
        ("pad-b", "B", keys::B),
        ("pad-x", "X", keys::X),
        ("pad-y", "Y", keys::Y),
        ("pad-l", "L", keys::L),
        ("pad-r", "R", keys::R),
        ("pad-select", "SELECT", keys::SELECT),
        ("pad-start", "START", keys::START),
    ] {
        let button = element(class)?;
        button.set_text_content(Some(label));
        follow(&button, key, changed.clone(), move |_, _| key)?;
        whole.append_child(&button)?;
        controls.push((button, key));
    }

    let opens = element("pad-menu")?;
    opens.set_inner_html(include_str!("../../../tango-window/ui/icons/menu.svg"));
    listen(&opens, &["pointerup"], move |_| menu())?;
    whole.append_child(&opens)?;

    // (Pressing it takes no focus from the canvas, which has the keys: a
    // canvas without them is a window in the back.)
    listen(
        &whole,
        &["pointerdown", "mousedown", "touchstart", "contextmenu"],
        |event| event.prevent_default(),
    )?;
    document.body().ok_or("no body")?.append_child(&whole)?;
    PAD.set(Some(Pad { whole, controls }));
    Ok(())
}

/// Hold what `held` makes of a finger on `control`, of the buttons `of`,
/// from when it lands until it lifts. The finger is the control's even
/// where it has slid off it; a second one takes it over.
fn follow(
    control: &web_sys::HtmlElement,
    of: u32,
    changed: Rc<dyn Fn()>,
    held: impl Fn(&web_sys::HtmlElement, &web_sys::PointerEvent) -> u32 + 'static,
) -> Result<(), JsValue> {
    let finger = Cell::new(None);
    let target = control.clone();
    listen(
        control,
        &["pointerdown", "pointermove", "pointerup", "pointercancel"],
        move |event| {
            let event: web_sys::PointerEvent = event.unchecked_into();
            let id = event.pointer_id();
            let kind = event.type_();
            if kind == "pointerdown" {
                finger.set(Some(id));
                let _ = target.set_pointer_capture(id);
            } else if finger.get() != Some(id) {
                return;
            }
            let now = match kind.as_str() {
                "pointerdown" | "pointermove" => held(&target, &event) & of,
                _ => {
                    finger.set(None);
                    0
                }
            };
            let _ = target.class_list().toggle_with_force("held", now != 0);
            let all = HELD.get() & !of | now;
            if HELD.replace(all) != all {
                changed();
            }
        },
    )
}

/// The directions a finger on the D-pad means, from where it is off the
/// middle: one control, so that a thumb slides from one to the next.
fn direction(pad: &web_sys::HtmlElement, event: &web_sys::PointerEvent) -> u32 {
    let place = pad.get_bounding_client_rect();
    let radius = place.width() / 2.0;
    let x = event.client_x() as f64 - place.left() - radius;
    let y = event.client_y() as f64 - place.top() - radius;
    if x.hypot(y) < radius * DEAD {
        return 0;
    }
    let mut held = 0;
    if x.abs() > y.abs() * STRAIGHT {
        held |= if x > 0.0 { keys::RIGHT } else { keys::LEFT };
    }
    if y.abs() > x.abs() * STRAIGHT {
        held |= if y > 0.0 { keys::DOWN } else { keys::UP };
    }
    held
}

fn listen(
    element: &web_sys::HtmlElement,
    kinds: &[&str],
    then: impl Fn(web_sys::Event) + 'static,
) -> Result<(), JsValue> {
    let then = Closure::<dyn Fn(web_sys::Event)>::new(then);
    for kind in kinds {
        element.add_event_listener_with_callback(kind, then.as_ref().unchecked_ref())?;
    }
    // (For as long as the page is.)
    then.forget();
    Ok(())
}
