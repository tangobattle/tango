//! What each system needs of the app: native crash capture, and on macOS,
//! quitting through the window.

pub mod crash;
#[cfg(target_os = "macos")]
pub mod mac_quit;
