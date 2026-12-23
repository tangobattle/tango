//! The console's buttons: which keys and pad inputs press them, as the
//! settings file keeps them (`input_mapping`, read and written as earlier
//! Tangos wrote it), and what is held of them now.
//!
//! A key is its physical place on the keyboard, by the name the web's key
//! events give it (`KeyZ`, `ArrowLeft`), which both apps' window libraries
//! use too: a binding made on the QWERTY `Z` stays on that key on AZERTY.

use i_slint_backend_winit::winit::keyboard::{NativeKeyCode, PhysicalKey};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// How far a stick leans before it counts as a press.
const AXIS_THRESHOLD: f32 = 0.5;

/// One thing that presses a button.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Physical {
    Key(String),
    Button(PadButton),
    Axis { axis: PadAxis, dir: Dir },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dir {
    Positive,
    Negative,
}

/// A pad's buttons, by the names the settings file gives them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadButton {
    South,
    East,
    West,
    North,
    Select,
    Start,
    Mode,
    LeftThumb,
    RightThumb,
    LeftShoulder,
    RightShoulder,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
    Misc1,
    Misc2,
    Misc3,
    Misc4,
    Misc5,
    Misc6,
    RightPaddle1,
    LeftPaddle1,
    RightPaddle2,
    LeftPaddle2,
    Touchpad,
}

impl PadButton {
    pub fn of(b: anypad::Button) -> PadButton {
        use anypad::Button as B;
        match b {
            B::South => PadButton::South,
            B::East => PadButton::East,
            B::West => PadButton::West,
            B::North => PadButton::North,
            B::Back => PadButton::Select,
            B::Start => PadButton::Start,
            B::Guide => PadButton::Mode,
            B::LeftStick => PadButton::LeftThumb,
            B::RightStick => PadButton::RightThumb,
            B::LeftShoulder => PadButton::LeftShoulder,
            B::RightShoulder => PadButton::RightShoulder,
            B::DPadUp => PadButton::DPadUp,
            B::DPadDown => PadButton::DPadDown,
            B::DPadLeft => PadButton::DPadLeft,
            B::DPadRight => PadButton::DPadRight,
            B::Misc1 => PadButton::Misc1,
            B::Misc2 => PadButton::Misc2,
            B::Misc3 => PadButton::Misc3,
            B::Misc4 => PadButton::Misc4,
            B::Misc5 => PadButton::Misc5,
            B::Misc6 => PadButton::Misc6,
            B::RightPaddle1 => PadButton::RightPaddle1,
            B::LeftPaddle1 => PadButton::LeftPaddle1,
            B::RightPaddle2 => PadButton::RightPaddle2,
            B::LeftPaddle2 => PadButton::LeftPaddle2,
            B::Touchpad => PadButton::Touchpad,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PadAxis {
    LeftStickX,
    LeftStickY,
    RightStickX,
    RightStickY,
    TriggerLeft,
    TriggerRight,
}

impl PadAxis {
    pub fn of(a: anypad::Axis) -> PadAxis {
        use anypad::Axis as A;
        match a {
            A::LeftX => PadAxis::LeftStickX,
            A::LeftY => PadAxis::LeftStickY,
            A::RightX => PadAxis::RightStickX,
            A::RightY => PadAxis::RightStickY,
            A::LeftTrigger => PadAxis::TriggerLeft,
            A::RightTrigger => PadAxis::TriggerRight,
        }
    }
}

/// The name a key is bound by.
pub fn key_name(key: &PhysicalKey) -> String {
    match key {
        PhysicalKey::Code(code) => format!("{code:?}"),
        PhysicalKey::Unidentified(NativeKeyCode::Android(n)) => format!("Android:{n}"),
        PhysicalKey::Unidentified(NativeKeyCode::MacOS(n)) => format!("MacOS:{n}"),
        PhysicalKey::Unidentified(NativeKeyCode::Windows(n)) => format!("Windows:{n}"),
        PhysicalKey::Unidentified(NativeKeyCode::Xkb(n)) => format!("Xkb:{n}"),
        PhysicalKey::Unidentified(NativeKeyCode::Unidentified) => "Unidentified".into(),
    }
}

/// The buttons that can be bound, in the order the settings show them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    A,
    B,
    L,
    R,
    Start,
    Select,
    /// DS only.
    X,
    /// DS only.
    Y,
    /// DS only: white noise on the microphone.
    Mic,
    /// The host's own: the session runs faster while it is held.
    SpeedUp,
    /// The host's own: a match's builds show over it while it is held.
    Setups,
}

impl Button {
    pub const ALL: [Button; 15] = [
        Button::Up,
        Button::Down,
        Button::Left,
        Button::Right,
        Button::A,
        Button::B,
        Button::L,
        Button::R,
        Button::Start,
        Button::Select,
        Button::X,
        Button::Y,
        Button::Mic,
        Button::SpeedUp,
        Button::Setups,
    ];
}

/// What presses each button. Every button has a list: a key and a pad
/// button can both press it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mapping {
    pub up: Vec<Physical>,
    pub down: Vec<Physical>,
    pub left: Vec<Physical>,
    pub right: Vec<Physical>,
    pub a: Vec<Physical>,
    pub b: Vec<Physical>,
    pub x: Vec<Physical>,
    pub y: Vec<Physical>,
    pub l: Vec<Physical>,
    pub r: Vec<Physical>,
    pub start: Vec<Physical>,
    pub select: Vec<Physical>,
    pub mic: Vec<Physical>,
    pub speed_up: Vec<Physical>,
    pub setups: Vec<Physical>,
}

impl Default for Mapping {
    /// The arrows, Z and X for A and B, A and S for the
    /// shoulders, Enter and Space for Start and Select, Q and W for the
    /// DS's X and Y, E for the microphone, left Shift to speed up and Tab
    /// for a match's builds; and a pad's buttons where they are on it.
    fn default() -> Mapping {
        let key = |name: &str| Physical::Key(name.into());
        let button = Physical::Button;
        let axis = |axis, dir| Physical::Axis { axis, dir };
        Mapping {
            up: vec![
                key("ArrowUp"),
                button(PadButton::DPadUp),
                axis(PadAxis::LeftStickY, Dir::Negative),
            ],
            down: vec![
                key("ArrowDown"),
                button(PadButton::DPadDown),
                axis(PadAxis::LeftStickY, Dir::Positive),
            ],
            left: vec![
                key("ArrowLeft"),
                button(PadButton::DPadLeft),
                axis(PadAxis::LeftStickX, Dir::Negative),
            ],
            right: vec![
                key("ArrowRight"),
                button(PadButton::DPadRight),
                axis(PadAxis::LeftStickX, Dir::Positive),
            ],
            a: vec![key("KeyZ"), button(PadButton::South)],
            b: vec![key("KeyX"), button(PadButton::East)],
            x: vec![key("KeyQ"), button(PadButton::North)],
            y: vec![key("KeyW"), button(PadButton::West)],
            l: vec![key("KeyA"), button(PadButton::LeftShoulder)],
            r: vec![key("KeyS"), button(PadButton::RightShoulder)],
            start: vec![key("Enter"), button(PadButton::Start)],
            select: vec![key("Space"), button(PadButton::Select)],
            mic: vec![key("KeyE")],
            speed_up: vec![key("ShiftLeft")],
            setups: vec![key("Tab"), button(PadButton::RightThumb)],
        }
    }
}

impl Mapping {
    pub fn slot(&self, button: Button) -> &Vec<Physical> {
        match button {
            Button::Up => &self.up,
            Button::Down => &self.down,
            Button::Left => &self.left,
            Button::Right => &self.right,
            Button::A => &self.a,
            Button::B => &self.b,
            Button::X => &self.x,
            Button::Y => &self.y,
            Button::L => &self.l,
            Button::R => &self.r,
            Button::Start => &self.start,
            Button::Select => &self.select,
            Button::Mic => &self.mic,
            Button::SpeedUp => &self.speed_up,
            Button::Setups => &self.setups,
        }
    }

    pub fn slot_mut(&mut self, button: Button) -> &mut Vec<Physical> {
        match button {
            Button::Up => &mut self.up,
            Button::Down => &mut self.down,
            Button::Left => &mut self.left,
            Button::Right => &mut self.right,
            Button::A => &mut self.a,
            Button::B => &mut self.b,
            Button::X => &mut self.x,
            Button::Y => &mut self.y,
            Button::L => &mut self.l,
            Button::R => &mut self.r,
            Button::Start => &mut self.start,
            Button::Select => &mut self.select,
            Button::Mic => &mut self.mic,
            Button::SpeedUp => &mut self.speed_up,
            Button::Setups => &mut self.setups,
        }
    }

    /// The console's buttons held, as the session takes them.
    pub fn joyflags(&self, held: &Held) -> u32 {
        use tango_session::keys;
        [
            (Button::Up, keys::UP),
            (Button::Down, keys::DOWN),
            (Button::Left, keys::LEFT),
            (Button::Right, keys::RIGHT),
            (Button::A, keys::A),
            (Button::B, keys::B),
            (Button::X, keys::X),
            (Button::Y, keys::Y),
            (Button::L, keys::L),
            (Button::R, keys::R),
            (Button::Start, keys::START),
            (Button::Select, keys::SELECT),
            (Button::Mic, keys::MIC),
        ]
        .into_iter()
        .filter(|(button, _)| self.held(*button, held))
        .fold(0, |flags, (_, bit)| flags | bit)
    }

    /// Whether the key `name` presses any button. (Not what shows a match's
    /// builds, which nothing but a match has.)
    pub fn uses_key(&self, name: &str) -> bool {
        let is = |p: &Physical| matches!(p, Physical::Key(key) if key == name);
        let mut buttons = Button::ALL.iter().filter(|b| **b != Button::Setups);
        buttons.any(|button| self.slot(*button).iter().any(is))
    }

    /// What shows a match's builds: what is bound to that, less what plays
    /// the game too (a player may have had Tab for a button before it was
    /// the builds').
    pub fn setups(&self) -> impl Iterator<Item = &Physical> {
        let plays = |p: &Physical| {
            let mut buttons = Button::ALL
                .iter()
                .filter(|b| !matches!(b, Button::Setups | Button::SpeedUp));
            buttons.any(|button| self.slot(*button).contains(p))
        };
        self.setups.iter().filter(move |p| !plays(p))
    }

    pub fn held(&self, button: Button, held: &Held) -> bool {
        self.slot(button).iter().any(|p| held.is_active(p))
    }
}

/// What is held now, of the keyboard and of every pad: a binding is held
/// if any pad holds it.
#[derive(Default)]
pub struct Held {
    keys: HashSet<String>,
    pads: HashMap<anypad::Id, Pad>,
}

#[derive(Default)]
struct Pad {
    buttons: HashSet<PadButton>,
    axes: HashMap<PadAxis, f32>,
}

impl Held {
    pub fn key(&mut self, name: String, pressed: bool) {
        if pressed {
            self.keys.insert(name);
        } else {
            self.keys.remove(&name);
        }
    }

    /// A pad's event. Whether it changed what is held.
    pub fn pad(&mut self, event: &anypad::Event) {
        use anypad::EventKind as K;
        match event.kind {
            K::Pressed(b) => {
                self.pads.entry(event.pad).or_default().buttons.insert(PadButton::of(b));
            }
            K::Released(b) => {
                self.pads
                    .entry(event.pad)
                    .or_default()
                    .buttons
                    .remove(&PadButton::of(b));
            }
            K::Moved(axis, value) => {
                self.pads
                    .entry(event.pad)
                    .or_default()
                    .axes
                    .insert(PadAxis::of(axis), value);
            }
            K::Disconnected => {
                self.pads.remove(&event.pad);
            }
            _ => {}
        }
    }

    /// Nothing is held: the window went to the back, or a session began.
    pub fn clear(&mut self) {
        self.keys.clear();
        self.pads.clear();
    }

    pub fn is_active(&self, p: &Physical) -> bool {
        match p {
            Physical::Key(name) => self.keys.contains(name),
            Physical::Button(b) => self.pads.values().any(|pad| pad.buttons.contains(b)),
            Physical::Axis { axis, dir } => self.pads.values().any(|pad| {
                let v = pad.axes.get(axis).copied().unwrap_or(0.0);
                match dir {
                    Dir::Positive => v > AXIS_THRESHOLD,
                    Dir::Negative => v < -AXIS_THRESHOLD,
                }
            }),
        }
    }

    pub fn pad_button(&self, b: PadButton) -> bool {
        self.pads.values().any(|pad| pad.buttons.contains(&b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file an earlier Tango wrote reads back as it was written.
    #[test]
    fn the_settings_files_bindings_round_trip() {
        let written = serde_json::to_value(Mapping::default()).unwrap();
        assert_eq!(written["up"][0], serde_json::json!({"kind": "key", "value": "ArrowUp"}));
        assert_eq!(
            written["up"][1],
            serde_json::json!({"kind": "button", "value": "d_pad_up"})
        );
        assert_eq!(
            written["up"][2],
            serde_json::json!({"kind": "axis", "value": {"axis": "left_stick_y", "dir": "negative"}})
        );
        let back: Mapping = serde_json::from_value(written).unwrap();
        assert_eq!(back, Mapping::default());
    }

    /// A key that plays the game goes on playing it.
    #[test]
    fn a_button_of_the_games_shows_no_builds() {
        let mut mapping = Mapping::default();
        assert_eq!(mapping.setups().count(), 2);
        mapping.select.push(Physical::Key("Tab".into()));
        let left: Vec<_> = mapping.setups().cloned().collect();
        assert_eq!(left, [Physical::Button(PadButton::RightThumb)]);
    }

    /// Settings from before there was a key for the builds get it.
    #[test]
    fn older_settings_get_the_builds_key() {
        let mut written = serde_json::to_value(Mapping::default()).unwrap();
        written.as_object_mut().unwrap().remove("setups");
        let back: Mapping = serde_json::from_value(written).unwrap();
        assert_eq!(back, Mapping::default());
    }

    #[test]
    fn a_key_is_named_as_earlier_tangos_named_it() {
        use i_slint_backend_winit::winit::keyboard::KeyCode;
        assert_eq!(key_name(&PhysicalKey::Code(KeyCode::KeyZ)), "KeyZ");
        assert_eq!(key_name(&PhysicalKey::Code(KeyCode::ArrowLeft)), "ArrowLeft");
        assert_eq!(key_name(&PhysicalKey::Code(KeyCode::ShiftLeft)), "ShiftLeft");
        assert_eq!(
            key_name(&PhysicalKey::Unidentified(NativeKeyCode::Windows(42))),
            "Windows:42"
        );
    }

    #[test]
    fn held_keys_and_pads_make_the_console_buttons() {
        let mapping = Mapping::default();
        let mut held = Held::default();
        held.key("KeyZ".into(), true);
        held.pad(&anypad::Event {
            pad: anypad::Id(0),
            kind: anypad::EventKind::Moved(anypad::Axis::LeftX, -0.9),
        });
        use tango_session::keys;
        assert_eq!(mapping.joyflags(&held), keys::A | keys::LEFT);
        held.key("KeyZ".into(), false);
        assert_eq!(mapping.joyflags(&held), keys::LEFT);
    }
}
