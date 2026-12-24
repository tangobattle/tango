//! The console's buttons: which keys and pad inputs press them, as the
//! settings file keeps them (`input_mapping`, read and written as earlier
//! Tangos wrote it).
//!
//! A key is its physical place on the keyboard, by the name the web's key
//! events give it (`KeyZ`, `ArrowLeft`): a binding made on the QWERTY `Z`
//! stays on that key on AZERTY.

use crate::nav::Direction;
use i_slint_backend_winit::winit::keyboard::{NativeKeyCode, PhysicalKey};
use tayne::input::{Bindings, Bound, Down, Input};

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

impl Bound for Button {
    const ALL: &'static [Button] = &[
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

    fn name(self) -> &'static str {
        match self {
            Button::Up => "up",
            Button::Down => "down",
            Button::Left => "left",
            Button::Right => "right",
            Button::A => "a",
            Button::B => "b",
            Button::L => "l",
            Button::R => "r",
            Button::Start => "start",
            Button::Select => "select",
            Button::X => "x",
            Button::Y => "y",
            Button::Mic => "mic",
            Button::SpeedUp => "speed_up",
            Button::Setups => "setups",
        }
    }

    /// The arrows, Z and X for A and B, A and S for the
    /// shoulders, Enter and Space for Start and Select, Q and W for the
    /// DS's X and Y, E for the microphone, left Shift to speed up and Tab
    /// for a match's builds; and a pad's buttons where they are on it.
    fn usual(self) -> Vec<Input> {
        use anypad::Button as Pad;
        let both = |key, button| vec![Input::key(key), Input::Button(button)];
        let way = |key, button, dir| vec![Input::key(key), Input::Button(button), Input::left_stick(dir)];
        match self {
            Button::Up => way("ArrowUp", Pad::DPadUp, Direction::Up),
            Button::Down => way("ArrowDown", Pad::DPadDown, Direction::Down),
            Button::Left => way("ArrowLeft", Pad::DPadLeft, Direction::Left),
            Button::Right => way("ArrowRight", Pad::DPadRight, Direction::Right),
            Button::A => both("KeyZ", Pad::South),
            Button::B => both("KeyX", Pad::East),
            Button::X => both("KeyQ", Pad::North),
            Button::Y => both("KeyW", Pad::West),
            Button::L => both("KeyA", Pad::LeftShoulder),
            Button::R => both("KeyS", Pad::RightShoulder),
            Button::Start => both("Enter", Pad::Start),
            Button::Select => both("Space", Pad::Back),
            Button::Mic => vec![Input::key("KeyE")],
            Button::SpeedUp => vec![Input::key("ShiftLeft")],
            Button::Setups => both("Tab", Pad::RightStick),
        }
    }
}

impl Button {
    /// The console's own, as the session takes it: none for the host's.
    fn bit(self) -> u32 {
        use tango_session::keys;
        match self {
            Button::Up => keys::UP,
            Button::Down => keys::DOWN,
            Button::Left => keys::LEFT,
            Button::Right => keys::RIGHT,
            Button::A => keys::A,
            Button::B => keys::B,
            Button::X => keys::X,
            Button::Y => keys::Y,
            Button::L => keys::L,
            Button::R => keys::R,
            Button::Start => keys::START,
            Button::Select => keys::SELECT,
            Button::Mic => keys::MIC,
            Button::SpeedUp | Button::Setups => 0,
        }
    }
}

/// What presses each button.
pub type Mapping = Bindings<Button>;

/// The console's buttons held, as the session takes them.
pub fn joyflags(mapping: &Mapping, down: &Down) -> u32 {
    mapping.held(down).fold(0, |flags, button| flags | button.bit())
}

/// Whether the key `name` presses any button. (Not what shows a match's
/// builds, which nothing but a match has.)
pub fn uses_key(mapping: &Mapping, name: &str) -> bool {
    mapping
        .pressed_by(&Input::key(name))
        .any(|button| button != Button::Setups)
}

/// What shows a match's builds: what is bound to that, less what plays
/// the game too (a player may have had Tab for a button before it was
/// the builds').
pub fn setups(mapping: &Mapping) -> impl Iterator<Item = &Input> {
    let plays = |input: &Input| mapping.pressed_by(input).any(|button| button.bit() != 0);
    mapping.of(Button::Setups).iter().filter(move |input| !plays(input))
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
        assert_eq!(written["select"][1]["value"], "select");
        assert_eq!(written["setups"][1]["value"], "right_thumb");
        let back: Mapping = serde_json::from_value(written).unwrap();
        assert_eq!(back, Mapping::default());
    }

    /// A key that plays the game goes on playing it.
    #[test]
    fn a_button_of_the_games_shows_no_builds() {
        let mut mapping = Mapping::default();
        assert_eq!(setups(&mapping).count(), 2);
        mapping.add(Button::Select, Input::key("Tab"));
        let left: Vec<_> = setups(&mapping).cloned().collect();
        assert_eq!(left, [Input::Button(anypad::Button::RightStick)]);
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
        let mut down = Down::default();
        down.key("KeyZ", true);
        down.key("ShiftLeft", true);
        down.pad(&anypad::Event {
            pad: anypad::Id(0),
            kind: anypad::EventKind::Moved(anypad::Axis::LeftX, -0.9),
        });
        use tango_session::keys;
        assert_eq!(joyflags(&mapping, &down), keys::A | keys::LEFT);
        down.key("KeyZ", false);
        assert_eq!(joyflags(&mapping, &down), keys::LEFT);
    }
}
