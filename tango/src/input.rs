//! What the keyboard and the pads say, in the app's own words.

use crate::nav::Direction;
use i_slint_backend_winit::winit::event::KeyEvent;
use i_slint_backend_winit::winit::keyboard::{Key, KeyCode, ModifiersState, NamedKey, PhysicalKey};
pub use tango_gamesupport_common_ui::edit::EditKey;
use tayne::input::Moves;
pub use tayne::Held;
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

impl Action {
    /// Whether a key held repeats it: what moves the focus, a list or a tab.
    pub fn repeats(&self) -> bool {
        matches!(
            self,
            Action::Go(_) | Action::Tab { .. } | Action::Rows { .. } | Action::BuildTab(_)
        )
    }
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
/// key's is.
pub struct Pads {
    pads: Option<anypad::Gamepads>,
    moves: Moves,
}

impl Pads {
    pub fn new() -> Pads {
        Pads {
            pads: anypad::Gamepads::new()
                .inspect_err(|e| log::warn!("no gamepads: {e}"))
                .ok(),
            moves: Moves::default(),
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
            if let Some(dir) = self.moves.event(event, now) {
                out.push(Action::Go(dir));
            } else if let anypad::EventKind::Pressed(button) = event.kind {
                out.extend(pressed(button));
            }
        }
        out.extend(self.moves.due(now).map(Action::Go));
        if !listen {
            self.moves.stop();
            return (vec![], vec![]);
        }
        (events, out)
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
