//! What the keyboard and the pads say, in the app's own words.

use crate::nav::Direction;
use slint::winit_030::winit::event::KeyEvent;
use slint::winit_030::winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};
use std::time::Duration;
use web_time::Instant;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Go(Direction),
    Tab {
        back: bool,
    },
    Confirm,
    Back,
    /// A list's next or last page (`page`), or its first or last row.
    Rows {
        by: i32,
        page: bool,
    },
    ChooseGame,
    /// The build's next tab, or the one before.
    BuildTab(i32),
    Copy {
        image: bool,
    },
    /// The save's menu.
    Menu,
    /// A letter, for the field the focus is on.
    Type(String),
    /// One of the save editor's keys.
    Edit(EditKey),
}

/// A key of the save editor's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKey {
    /// R: Regular, or a part turned.
    Regular,
    /// T: Tag.
    Tag,
    /// M: picked up to be moved, or put down.
    Move,
    /// C: a part compressed, or not.
    Compress,
    /// S: the library sorted the next way.
    Sort,
    /// Delete: taken out.
    Remove,
}

/// The letter a shortcut goes by: the one the key types, or on a layout
/// that isn't Latin the one that is there on an American keyboard.
fn letter(event: &KeyEvent) -> Option<char> {
    let typed = match &event.logical_key {
        Key::Character(text) => text.chars().next(),
        _ => None,
    };
    match typed {
        Some(c) if c.is_ascii() => Some(c.to_ascii_lowercase()),
        _ => match event.physical_key {
            PhysicalKey::Code(KeyCode::KeyQ) => Some('q'),
            PhysicalKey::Code(KeyCode::KeyW) => Some('w'),
            PhysicalKey::Code(KeyCode::KeyG) => Some('g'),
            PhysicalKey::Code(KeyCode::KeyC) => Some('c'),
            _ => None,
        },
    }
}

/// What a key pressed asks for; `on_field` while the focus is on a text
/// field, where letters are the field's. `None`: nothing of the app's.
pub fn key(event: &KeyEvent, held: ModifiersState, on_field: bool) -> Option<Action> {
    let command = if cfg!(target_os = "macos") {
        held.super_key()
    } else {
        held.control_key()
    };
    if command {
        return (letter(event) == Some('c') && !event.repeat).then_some(Action::Copy {
            image: held.shift_key(),
        });
    }
    if held.super_key() || held.control_key() || held.alt_key() {
        return None;
    }
    let once = |action| (!event.repeat).then_some(action);
    match &event.logical_key {
        Key::Named(named) => match named {
            NamedKey::ArrowUp => Some(Action::Go(Direction::Up)),
            NamedKey::ArrowDown => Some(Action::Go(Direction::Down)),
            NamedKey::ArrowLeft => Some(Action::Go(Direction::Left)),
            NamedKey::ArrowRight => Some(Action::Go(Direction::Right)),
            NamedKey::Tab => Some(Action::Tab { back: held.shift_key() }),
            NamedKey::Enter | NamedKey::Space => once(Action::Confirm),
            NamedKey::Escape => once(Action::Back),
            NamedKey::PageUp => Some(Action::Rows { by: -1, page: true }),
            NamedKey::PageDown => Some(Action::Rows { by: 1, page: true }),
            NamedKey::Home => Some(Action::Rows {
                by: -i32::MAX,
                page: false,
            }),
            NamedKey::End => Some(Action::Rows {
                by: i32::MAX,
                page: false,
            }),
            NamedKey::Delete | NamedKey::Backspace => once(Action::Edit(EditKey::Remove)),
            _ => None,
        },
        Key::Character(text) if on_field => Some(Action::Type(text.to_string())),
        Key::Character(_) => match letter(event)? {
            'g' => once(Action::ChooseGame),
            'q' => Some(Action::BuildTab(-1)),
            'w' => Some(Action::BuildTab(1)),
            'r' => once(Action::Edit(EditKey::Regular)),
            't' => once(Action::Edit(EditKey::Tag)),
            'm' => once(Action::Edit(EditKey::Move)),
            'c' => once(Action::Edit(EditKey::Compress)),
            's' => once(Action::Edit(EditKey::Sort)),
            _ => None,
        },
        _ => None,
    }
}

/// The pads: their buttons as actions, and a direction held repeated as a
/// keyboard's is.
pub struct Pads {
    pads: Option<anypad::Gamepads>,
    /// The left stick of the pad last moved.
    stick: (f32, f32),
    held: Option<(Direction, Instant)>,
    from_stick: bool,
}

const REPEAT_AFTER: Duration = Duration::from_millis(380);
const REPEAT_EVERY: Duration = Duration::from_millis(70);

impl Pads {
    pub fn new() -> Pads {
        Pads {
            pads: anypad::Gamepads::new()
                .inspect_err(|e| log::warn!("no gamepads: {e}"))
                .ok(),
            stick: (0.0, 0.0),
            held: None,
            from_stick: false,
        }
    }

    /// What the pads did since the last call: as it came, for a game, and
    /// in the app's words. While the window isn't the one in front
    /// (`listen` false) it is read and let go.
    pub fn poll(&mut self, now: Instant, listen: bool) -> (Vec<anypad::Event>, Vec<Action>) {
        let Some(pads) = &mut self.pads else {
            return (vec![], vec![]);
        };
        let mut out = vec![];
        let events = pads.poll();
        for event in &events {
            match event.kind {
                anypad::EventKind::Pressed(button) => match direction(button) {
                    Some(dir) => {
                        out.push(Action::Go(dir));
                        self.held = Some((dir, now + REPEAT_AFTER));
                        self.from_stick = false;
                    }
                    None => out.extend(pressed(button)),
                },
                anypad::EventKind::Released(button) => {
                    if !self.from_stick && self.held.map(|(dir, _)| dir) == direction(button) {
                        self.held = None;
                    }
                }
                anypad::EventKind::Moved(axis, value) => {
                    match axis {
                        anypad::Axis::LeftX => self.stick.0 = value,
                        anypad::Axis::LeftY => self.stick.1 = value,
                        _ => continue,
                    }
                    let dir = leaning(self.stick, self.from_stick && self.held.is_some());
                    if dir.is_none() && self.from_stick {
                        self.held = None;
                    }
                    if let Some(dir) = dir.filter(|d| self.held.map(|(h, _)| h) != Some(*d)) {
                        out.push(Action::Go(dir));
                        self.held = Some((dir, now + REPEAT_AFTER));
                        self.from_stick = true;
                    }
                }
                _ => {}
            }
        }
        if let Some((dir, due)) = &mut self.held {
            if now >= *due {
                out.push(Action::Go(*dir));
                *due = now + REPEAT_EVERY;
            }
        }
        if !listen {
            self.held = None;
            return (vec![], vec![]);
        }
        (events, out)
    }
}

fn direction(button: anypad::Button) -> Option<Direction> {
    match button {
        anypad::Button::DPadUp => Some(Direction::Up),
        anypad::Button::DPadDown => Some(Direction::Down),
        anypad::Button::DPadLeft => Some(Direction::Left),
        anypad::Button::DPadRight => Some(Direction::Right),
        _ => None,
    }
}

fn pressed(button: anypad::Button) -> Option<Action> {
    match button {
        anypad::Button::South => Some(Action::Confirm),
        anypad::Button::East => Some(Action::Back),
        anypad::Button::North => Some(Action::ChooseGame),
        anypad::Button::West => Some(Action::Copy { image: false }),
        anypad::Button::Start => Some(Action::Menu),
        anypad::Button::Back => Some(Action::Edit(EditKey::Tag)),
        anypad::Button::LeftShoulder => Some(Action::BuildTab(-1)),
        anypad::Button::RightShoulder => Some(Action::BuildTab(1)),
        _ => None,
    }
}

/// The direction a stick leans in. It has to lean further to begin
/// (`already` false) than to go on.
fn leaning((x, y): (f32, f32), already: bool) -> Option<Direction> {
    let enough = if already { 0.4 } else { 0.6 };
    if x.abs().max(y.abs()) < enough {
        return None;
    }
    Some(match (x.abs() > y.abs(), x > 0.0, y > 0.0) {
        (true, true, _) => Direction::Right,
        (true, false, _) => Direction::Left,
        (false, _, true) => Direction::Down,
        (false, _, false) => Direction::Up,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stick_leans_one_way_and_holds_it_a_little_longer() {
        assert_eq!(leaning((0.5, 0.1), false), None);
        assert_eq!(leaning((0.5, 0.1), true), Some(Direction::Right));
        assert_eq!(leaning((-0.9, 0.5), false), Some(Direction::Left));
        assert_eq!(leaning((0.2, 0.8), false), Some(Direction::Down));
        assert_eq!(leaning((0.2, -0.8), false), Some(Direction::Up));
    }
}
