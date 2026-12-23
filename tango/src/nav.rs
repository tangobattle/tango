//! Focus and navigation: tayne's, which Tango shares with Nettai, for
//! Tango's window and its controls.

use tango_ui::{Control, Part, Screen};
use tango_window::AppWindow;
pub use tayne::{App, Direction, Rect};

tayne::app! {
    /// What tayne knows Tango by: a screen is what the focus is remembered
    /// by.
    pub struct Tango {
        ui: tango_ui,
        window: AppWindow,
        view: Screen,
        part: Part = Control::part,
        page: Control::page,
    }
}

pub type Did = tayne::Did<Control>;
pub type Key = tayne::Key<Control>;
pub type Nav = tayne::Nav<Tango>;
