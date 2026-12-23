//! iOS: the window's scene and the app's folders. All of it on the main
//! thread, which is the app's.

use super::Folders;
use i_slint_backend_winit::{winit, BackendBuilder, WinitWindowAccessor};
use objc2::rc::Retained;
use objc2::{define_class, ClassType as _, MainThreadMarker, MainThreadOnly};
use objc2_foundation::{NSDictionary, NSObject, NSObjectProtocol, NSString, NSURL};
use objc2_ui_kit::{
    UIApplication, UIScene, UISceneConnectionOptions, UISceneDelegate, UISceneSession, UIView, UIWindow, UIWindowScene,
    UIWindowSceneDelegate,
};
use std::path::PathBuf;
use std::time::Duration;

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

pub fn backend(builder: BackendBuilder) -> BackendBuilder {
    // (Info.plist names it, and UIKit looks it up as the app starts.)
    let _ = TangoSceneDelegate::class();
    builder
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this has no
    // `Drop`.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "TangoSceneDelegate"]
    struct TangoSceneDelegate;

    unsafe impl NSObjectProtocol for TangoSceneDelegate {}

    unsafe impl UISceneDelegate for TangoSceneDelegate {
        #[unsafe(method(scene:willConnectToSession:options:))]
        fn will_connect(&self, _scene: &UIScene, _session: &UISceneSession, _options: &UISceneConnectionOptions) {
            // (Once the scene is connected.)
            slint::Timer::single_shot(Duration::ZERO, join_scene);
        }
    }

    unsafe impl UIWindowSceneDelegate for TangoSceneDelegate {}
);

/// Put the app's window in its scene. iOS draws only windows that are in
/// one, and winit makes its window in none; whichever of the two comes last,
/// this is called after it.
fn join_scene() {
    let (Some(main), Some(window)) = (MainThreadMarker::new(), ui_window()) else {
        return;
    };
    let scenes = UIApplication::sharedApplication(main).connectedScenes().allObjects();
    let Some(scene) = scenes.iter().find_map(|s| s.downcast::<UIWindowScene>().ok()) else {
        return;
    };
    if window.windowScene().is_none() {
        window.setWindowScene(Some(&scene));
        window.makeKeyAndVisible();
    }
}

/// The app's window, as UIKit has it.
fn ui_window() -> Option<Retained<UIWindow>> {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let ui = super::window()?;
    slint::ComponentHandle::window(&ui)
        .with_winit_window(|window| {
            let RawWindowHandle::UiKit(handle) = window.window_handle().ok()?.as_raw() else {
                return None;
            };
            // SAFETY: winit's view, which its window keeps.
            unsafe { handle.ui_view.cast::<UIView>().as_ref() }.window()
        })
        .flatten()
}

pub fn resumed() {
    // (Slint makes the window once winit has said so.)
    slint::Timer::single_shot(Duration::ZERO, join_scene);
}

pub fn suspended() {}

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

/// Keep the screen from dimming, or let it.
pub fn keep_awake(on: bool) {
    if let Some(main) = MainThreadMarker::new() {
        UIApplication::sharedApplication(main).setIdleTimerDisabled(on);
    }
}
