//! iOS: UIKit's pickers, share sheet and pasteboard, the window's scene, and
//! the app's folders. All of it on the main thread, which is the app's.

use super::Folders;
use crate::host::Picked;
use i_slint_backend_winit::{winit, BackendBuilder, WinitWindowAccessor};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{define_class, msg_send, ClassType as _, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSData, NSDictionary, NSObject, NSObjectProtocol, NSString, NSURL};
use objc2_ui_kit::{
    UIActivityViewController, UIApplication, UIDocumentPickerDelegate, UIDocumentPickerViewController, UIPasteboard,
    UIScene, UISceneConnectionOptions, UISceneDelegate, UISceneSession, UIView, UIViewController, UIWindow,
    UIWindowScene, UIWindowSceneDelegate,
};
use objc2_uniform_type_identifiers::{UTTypeData, UTTypePNG};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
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

/// What asked for the files: a picker's delegate.
struct Asked {
    request: u64,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this has no
    // `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "TangoFilesPicked"]
    #[ivars = Asked]
    struct FilesPicked;

    unsafe impl NSObjectProtocol for FilesPicked {}

    unsafe impl UIDocumentPickerDelegate for FilesPicked {
        #[unsafe(method(documentPicker:didPickDocumentsAtURLs:))]
        fn did_pick(&self, _picker: &UIDocumentPickerViewController, urls: &NSArray<NSURL>) {
            // (Copies, in the app's own container: they are taken.)
            let files = urls
                .iter()
                .filter_map(|url| Some(PathBuf::from(url.path()?.to_string())))
                .filter_map(|path| {
                    let bytes = std::fs::read(&path)
                        .map_err(|e| log::warn!("reading {}: {e}", path.display()))
                        .ok()?;
                    let _ = std::fs::remove_file(&path);
                    let name = path.file_name()?.to_string_lossy().into_owned();
                    Some(Picked { name, bytes })
                })
                .collect();
            super::picked(self.ivars().request, files);
        }

        #[unsafe(method(documentPickerWasCancelled:))]
        fn was_cancelled(&self, _picker: &UIDocumentPickerViewController) {
            super::picked(self.ivars().request, vec![]);
        }
    }
);

thread_local! {
    /// The delegates of the pickers that are up, which hold theirs weakly.
    static DELEGATES: RefCell<Vec<Retained<FilesPicked>>> = const { RefCell::new(vec![]) };
}

pub fn pick_files(request: u64) -> Result<(), String> {
    let main = MainThreadMarker::new().ok_or("not on the main thread")?;
    let over = front(main).ok_or("there is nothing to open it over")?;
    // SAFETY: the framework's constant.
    let any = unsafe { UTTypeData };
    let picker = UIDocumentPickerViewController::initForOpeningContentTypes_asCopy(
        UIDocumentPickerViewController::alloc(main),
        &NSArray::from_slice(&[any]),
        true,
    );
    picker.setAllowsMultipleSelection(true);
    let delegate = FilesPicked::alloc(main).set_ivars(Asked { request });
    // SAFETY: NSObject's `init`, on a class of NSObject's.
    let delegate: Retained<FilesPicked> = unsafe { msg_send![super(delegate), init] };
    picker.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    DELEGATES.with_borrow_mut(|d| d.push(delegate));
    over.presentViewController_animated_completion(&picker, true, None);
    Ok(())
}

pub fn picker_closed(request: u64) {
    DELEGATES.with_borrow_mut(|d| d.retain(|d| d.ivars().request != request));
}

/// Open the share sheet on a file: it saves it to Files, sends it, or gives
/// it to another app.
pub fn hand_over(file: &Path) {
    let Some(main) = MainThreadMarker::new() else { return };
    let Some(over) = front(main) else {
        log::warn!("there is nothing to share {} over", file.display());
        return;
    };
    let url = NSURL::fileURLWithPath(&NSString::from_str(&file.to_string_lossy()));
    let item: &AnyObject = &url;
    // SAFETY: a file's URL is something the sheet takes.
    let sheet = unsafe {
        UIActivityViewController::initWithActivityItems_applicationActivities(
            UIActivityViewController::alloc(main),
            &NSArray::from_slice(&[item]),
            None,
        )
    };
    // (On an iPad it is a popover, which has to come from somewhere.)
    if let (Some(popover), Some(view)) = (sheet.popoverPresentationController(), over.view()) {
        let size = view.bounds().size;
        popover.setSourceView(Some(&view));
        popover.setSourceRect(CGRect::new(
            CGPoint::new(size.width / 2.0, size.height - 1.0),
            CGSize::new(1.0, 1.0),
        ));
    }
    over.presentViewController_animated_completion(&sheet, true, None);
}

/// The view controller in front, which the next is presented over.
fn front(main: MainThreadMarker) -> Option<Retained<UIViewController>> {
    let _ = main;
    let mut front = ui_window()?.rootViewController()?;
    while let Some(over) = front.presentedViewController() {
        front = over;
    }
    Some(front)
}

pub fn copy_text(text: &str) -> Result<(), String> {
    // SAFETY: a string, as the pasteboard takes.
    unsafe { UIPasteboard::generalPasteboard().setString(Some(&NSString::from_str(text))) };
    Ok(())
}

pub fn copy_png(png: &[u8]) -> Result<(), String> {
    // SAFETY: the framework's constant, and data of the type it names.
    unsafe {
        UIPasteboard::generalPasteboard().setData_forPasteboardType(&NSData::with_bytes(png), &UTTypePNG.identifier());
    }
    Ok(())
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
