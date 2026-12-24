//! The pad on a phone's screen, over a game: a D-pad, the console's
//! buttons, and the game's menu. (A browser's is the page's: `web/pad.rs`.
//! A desktop has none.)
//!
//! The window draws it (`GameScreen` in `game.slint`) where it is put here;
//! its fingers come from the window's touches before Slint has them, as
//! Slint follows one finger at a time and a pad needs a thumb on each side.
//! Between its controls the touches are Slint's, a DS's stylus among them.

#[cfg(desktop)]
use tango_window::AppWindow;

/// Whether the app has a pad on the screen.
pub fn wanted() -> bool {
    cfg!(phone)
}

#[cfg(desktop)]
pub fn show(_ui: &AppWindow, _keys: Option<u32>) {}

#[cfg(desktop)]
pub fn held() -> u32 {
    0
}

#[cfg(desktop)]
pub fn room(_ui: &AppWindow) -> (f32, f32) {
    (0.0, 0.0)
}

#[cfg(phone)]
pub use on_screen::{held, room, show, touch, Said};

#[cfg(phone)]
mod on_screen {
    use super::layout::{self, Spot};
    use i_slint_backend_winit::{winit::event, WinitWindowAccessor};
    use slint::ComponentHandle;
    use std::cell::RefCell;
    use tango_window::{AppWindow, Game, PadSpot};

    thread_local! {
        static PAD: RefCell<Pad> = RefCell::default();
    }

    #[derive(Default)]
    struct Pad {
        spots: Vec<Spot>,
        fingers: Vec<Finger>,
        /// The window's, and where the screens are in it.
        ui: Option<slint::Weak<AppWindow>>,
        corner: (f32, f32),
        density: f32,
    }

    /// A finger on a control, which it is even where it has slid off it.
    struct Finger {
        id: u64,
        spot: usize,
        holds: u32,
    }

    /// What a touch came to.
    pub enum Said {
        /// It isn't the pad's.
        Nothing,
        /// It is, and what is held is the same.
        Same,
        /// What is held changed.
        Held,
        /// The menu's button was pressed.
        Menu,
    }

    /// The screens' room: its corner in the window and its size, in the
    /// window's pixels; and the pixels in one of the screen's points.
    fn measure(ui: &AppWindow) -> ((f32, f32), (f32, f32), f32) {
        let size = ui.window().size();
        let [left, top, right, bottom] = crate::phone::safe_area(ui.window());
        let density = ui
            .window()
            .with_winit_window(|w| w.scale_factor() as f32)
            .unwrap_or(1.0);
        (
            (left, top),
            (size.width as f32 - left - right, size.height as f32 - top - bottom),
            density,
        )
    }

    /// Show the pad of a console with the buttons `keys`, or take it away,
    /// and with it what it held.
    pub fn show(ui: &AppWindow, keys: Option<u32>) {
        PAD.with_borrow_mut(|pad| {
            let (corner, (width, height), density) = measure(ui);
            let spots = keys.map_or_else(Vec::new, |keys| layout::spots(keys, width / density, height / density));
            pad.ui = Some(ui.as_weak());
            pad.corner = corner;
            pad.density = density;
            if spots != pad.spots {
                // (Turned, or gone: the fingers are on nothing they were.)
                if spots.len() != pad.spots.len() || keys.is_none() {
                    pad.fingers.clear();
                }
                pad.spots = spots;
                pad.draw();
            }
        });
    }

    /// The buttons held on it.
    pub fn held() -> u32 {
        PAD.with_borrow(Pad::held)
    }

    /// The room it takes at the top of the screens' and at the bottom, in
    /// the window's pixels. (None at the bottom on its side: the thumbs are
    /// at the picture's sides there.)
    pub fn room(ui: &AppWindow) -> (f32, f32) {
        let (_, (width, height), density) = measure(ui);
        let foot = if height > width { layout::FOOT } else { 0.0 };
        (layout::SHOULDERS * density, foot * density)
    }

    pub fn touch(touch: &event::Touch) -> Said {
        use event::TouchPhase;
        PAD.with_borrow_mut(|pad| {
            if pad.spots.is_empty() {
                return Said::Nothing;
            }
            let x = (touch.location.x as f32 - pad.corner.0) / pad.density;
            let y = (touch.location.y as f32 - pad.corner.1) / pad.density;
            let before = pad.held();
            match touch.phase {
                TouchPhase::Started => {
                    let Some(spot) = pad.spots.iter().position(|s| s.contains(x, y)) else {
                        return Said::Nothing;
                    };
                    let holds = pad.spots[spot].pressed(x, y);
                    tayne::device::tap();
                    pad.fingers.retain(|f| f.spot != spot);
                    pad.fingers.push(Finger {
                        id: touch.id,
                        spot,
                        holds,
                    });
                }
                TouchPhase::Moved => {
                    let Some(finger) = pad.fingers.iter_mut().find(|f| f.id == touch.id) else {
                        return Said::Nothing;
                    };
                    let was = std::mem::replace(&mut finger.holds, pad.spots[finger.spot].pressed(x, y));
                    // (It slid onto another button.)
                    if finger.holds & !was != 0 {
                        tayne::device::tap();
                    }
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    let Some(at) = pad.fingers.iter().position(|f| f.id == touch.id) else {
                        return Said::Nothing;
                    };
                    let spot = &pad.spots[pad.fingers.remove(at).spot];
                    if spot.is_menu() && spot.contains(x, y) && touch.phase == TouchPhase::Ended {
                        pad.draw();
                        return Said::Menu;
                    }
                }
            }
            pad.draw();
            match pad.held() == before {
                true => Said::Same,
                false => Said::Held,
            }
        })
    }

    impl Pad {
        fn held(&self) -> u32 {
            self.fingers.iter().fold(0, |all, f| all | f.holds)
        }

        fn draw(&self) {
            let Some(ui) = self.ui.as_ref().and_then(|ui| ui.upgrade()) else {
                return;
            };
            let unit = self.density / ui.window().scale_factor();
            let spots: Vec<PadSpot> = self
                .spots
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let [top_left, top_right, bottom_right, bottom_left] = s.corners.map(|r| r * unit);
                    PadSpot {
                        x: s.x * unit,
                        y: s.y * unit,
                        width: s.width * unit,
                        height: s.height * unit,
                        text: s.text.into(),
                        small: s.text.len() > 1,
                        directions: s.is_directions(),
                        top_left,
                        top_right,
                        bottom_right,
                        bottom_left,
                        held: self
                            .fingers
                            .iter()
                            .any(|f| f.spot == i && (f.holds != 0 || s.is_menu())),
                    }
                })
                .collect();
            ui.global::<Game>()
                .set_pad(slint::ModelRc::new(slint::VecModel::from(spots)));
        }
    }
}

/// Where the pad's controls are, in points; the same as the page's
/// (`web/style.css`).
#[cfg(any(phone, test))]
#[cfg_attr(not(phone), allow(dead_code))]
mod layout {
    use tango_session::keys;

    const DIRECTIONS: u32 = keys::UP | keys::DOWN | keys::LEFT | keys::RIGHT;

    /// The part of the D-pad's radius in its middle that is no direction.
    const DEAD: f32 = 0.27;

    /// How far off an axis, as the tangent of the angle, a thumb is still on
    /// it (22.5°): straight lines are easy to hold, and diagonals are meant.
    const STRAIGHT: f32 = 0.414;

    /// The shoulders' height, at the top; or, held upright, the menu
    /// button's.
    pub const SHOULDERS: f32 = 40.0;

    /// The height of what is under a game's picture on a phone held upright,
    /// up to the top of the shoulders.
    pub const FOOT: f32 = 306.0;

    /// One of its controls.
    #[derive(Clone, Debug, PartialEq)]
    pub struct Spot {
        pub x: f32,
        pub y: f32,
        pub width: f32,
        pub height: f32,
        /// Empty for the D-pad and the menu's.
        pub text: &'static str,
        /// The buttons it can hold: the menu's, none.
        keys: u32,
        /// Its corners' radii, from the top left around.
        pub corners: [f32; 4],
    }

    impl Spot {
        pub fn is_directions(&self) -> bool {
            self.keys == DIRECTIONS
        }

        pub fn is_menu(&self) -> bool {
            self.keys == 0
        }

        pub fn contains(&self, x: f32, y: f32) -> bool {
            (self.x..self.x + self.width).contains(&x) && (self.y..self.y + self.height).contains(&y)
        }

        /// What a finger at `x`, `y` holds of it: a button, or the
        /// directions it means from where it is off the D-pad's middle.
        /// (One control, so that a thumb slides from one to the next.)
        pub fn pressed(&self, x: f32, y: f32) -> u32 {
            if !self.is_directions() {
                return self.keys;
            }
            let radius = self.width / 2.0;
            let (x, y) = (x - self.x - radius, y - self.y - radius);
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
    }

    /// The controls for a console with the buttons `has`, on a screen this
    /// large.
    pub fn spots(has: u32, width: f32, height: f32) -> Vec<Spot> {
        let upright = height > width;
        // (Held upright, all of it is under the picture, where the thumbs
        // are.)
        let up = if upright { 52.0 } else { 0.0 };
        let round = |right: f32, bottom: f32, text, keys| Spot {
            x: width - right - 60.0,
            y: height - bottom - up - 60.0,
            width: 60.0,
            height: 60.0,
            text,
            keys,
            corners: [30.0; 4],
        };
        let shoulder = |left: bool, text, keys| {
            let (x, y, tall) = match upright {
                true => (0.0, height - 262.0 - 44.0, 44.0),
                false => (0.0, 0.0, SHOULDERS),
            };
            let corners = match (upright, left) {
                (true, true) => [0.0, 14.0, 14.0, 0.0],
                (true, false) => [14.0, 0.0, 0.0, 14.0],
                (false, true) => [0.0, 0.0, 14.0, 0.0],
                (false, false) => [0.0, 0.0, 0.0, 14.0],
            };
            Spot {
                x: if left { x } else { width - 96.0 },
                y,
                width: 96.0,
                height: tall,
                text,
                keys,
                corners,
            }
        };
        let middle = |x: f32, text, keys| Spot {
            x: width / 2.0 + x,
            y: height - if upright { 18.0 } else { 10.0 } - 30.0,
            width: 72.0,
            height: 30.0,
            text,
            keys,
            corners: [15.0; 4],
        };
        let all = [
            Spot {
                x: 14.0,
                y: height - 16.0 - up - 140.0,
                width: 140.0,
                height: 140.0,
                text: "",
                keys: DIRECTIONS,
                corners: [70.0; 4],
            },
            // (B down and left of A, as on the console; and the DS's other
            // two around them.)
            round(14.0, 80.0, "A", keys::A),
            round(82.0, 22.0, "B", keys::B),
            round(82.0, 138.0, "X", keys::X),
            round(150.0, 80.0, "Y", keys::Y),
            shoulder(true, "L", keys::L),
            shoulder(false, "R", keys::R),
            middle(-6.0 - 72.0, "SELECT", keys::SELECT),
            middle(6.0, "START", keys::START),
            Spot {
                x: width / 2.0 - 28.0,
                y: 0.0,
                width: 56.0,
                height: 34.0,
                text: "",
                keys: 0,
                corners: [0.0, 0.0, 14.0, 14.0],
            },
        ];
        // (A DS has two buttons more.)
        all.into_iter().filter(|s| s.is_menu() || has & s.keys != 0).collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        const GBA: u32 = DIRECTIONS | keys::A | keys::B | keys::L | keys::R | keys::SELECT | keys::START;
        const DS: u32 = GBA | keys::X | keys::Y;

        /// Upright or on its side, on a phone and on a tablet, no two
        /// controls touch, and all are on the screen.
        #[test]
        fn no_two_controls_overlap() {
            for (width, height) in [
                (375.0, 640.0),
                (430.0, 850.0),
                (640.0, 360.0),
                (850.0, 390.0),
                (1024.0, 1300.0),
            ] {
                for has in [GBA, DS] {
                    let spots = spots(has, width, height);
                    assert_eq!(spots.len(), if has == DS { 10 } else { 8 });
                    for (i, a) in spots.iter().enumerate() {
                        assert!(a.x >= 0.0 && a.y >= 0.0, "{a:?}");
                        assert!(a.x + a.width <= width && a.y + a.height <= height, "{a:?}");
                        for b in &spots[i + 1..] {
                            let apart = a.x + a.width <= b.x
                                || b.x + b.width <= a.x
                                || a.y + a.height <= b.y
                                || b.y + b.height <= a.y;
                            // (Round ones may share a corner's square.)
                            let far = (a.x + a.width / 2.0 - b.x - b.width / 2.0)
                                .hypot(a.y + a.height / 2.0 - b.y - b.height / 2.0)
                                >= (a.width + b.width) / 2.0;
                            assert!(apart || far, "at {width}x{height}: {a:?} and {b:?}");
                        }
                    }
                }
            }
        }

        #[test]
        fn a_thumb_on_the_pad_means_its_directions() {
            let pad = &spots(GBA, 390.0, 750.0)[0];
            let (x, y) = (pad.x + 70.0, pad.y + 70.0);
            assert_eq!(pad.pressed(x + 5.0, y), 0);
            assert_eq!(pad.pressed(x + 50.0, y + 10.0), keys::RIGHT);
            assert_eq!(pad.pressed(x - 40.0, y - 40.0), keys::LEFT | keys::UP);
            // (Off its edge, it is still held.)
            assert_eq!(pad.pressed(x, y + 200.0), keys::DOWN);
        }
    }
}
