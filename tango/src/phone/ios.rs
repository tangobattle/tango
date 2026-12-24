//! iOS: the app's folders, how far the notch and bars reach, and links. All of
//! it on the main thread, which is the app's.

use super::Folders;
use i_slint_backend_winit::WinitWindowAccessor;
use objc2::MainThreadMarker;
use objc2_foundation::{NSDictionary, NSString, NSURL};
use objc2_ui_kit::UIApplication;
use std::path::PathBuf;

/// The settings are out of the player's sight; the rest is what the Files
/// app shows as Tango's.
pub fn folders() -> Folders {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    Folders {
        settings: home.join("Library/Application Support/Tango"),
        data: home.join("Documents"),
        cache: home.join("Library/Caches/Tango"),
    }
}

pub fn set_platform() -> Result<(), slint::PlatformError> {
    let backend = i_slint_backend_winit::Backend::builder().build()?;
    slint::platform::set_platform(Box::new(backend)).map_err(|e| slint::PlatformError::Other(e.to_string()))
}

pub fn safe_area(window: &slint::Window) -> [f32; 4] {
    window
        .with_winit_window(|w| {
            let (Ok(inner), Ok(outer)) = (w.inner_position(), w.outer_position()) else {
                return [0.0; 4];
            };
            let (within, whole) = (w.inner_size(), w.outer_size());
            let (left, top) = ((inner.x - outer.x) as f32, (inner.y - outer.y) as f32);
            [
                left,
                top,
                (whole.width as f32 - within.width as f32 - left).max(0.0),
                (whole.height as f32 - within.height as f32 - top).max(0.0),
            ]
        })
        .unwrap_or_default()
}

pub fn keyboard(_window: &slint::Window) -> f32 {
    // (Slint follows it: `AppWindow` has the height.)
    0.0
}

pub fn open_url(url: &str) -> Result<(), String> {
    let main = MainThreadMarker::new().ok_or("not on the main thread")?;
    let link = NSURL::URLWithString(&NSString::from_str(url)).ok_or_else(|| format!("{url} isn't an address"))?;
    // SAFETY: no options, so none of the wrong type.
    unsafe {
        UIApplication::sharedApplication(main).openURL_options_completionHandler(&link, &NSDictionary::new(), None);
    }
    Ok(())
}
