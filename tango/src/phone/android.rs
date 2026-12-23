//! Android: the activity (`android/kotlin`, a GameActivity), which loads the
//! app as a library and calls [`android_main`]; and what the app asks of it.
//!
//! Android gives the activity a window to draw in only while it is in front.
//! Slint makes the app's window as soon as its loop runs, and keeps it: so
//! the app's is shown once the activity has its own, and hidden when that
//! goes, which drops it with its OpenGL surface
//! (`SLINT_DESTROY_WINDOW_ON_HIDE`, which the activity sets).

use super::Folders;
use i_slint_backend_winit::winit::platform::android::activity::AndroidApp;
use i_slint_backend_winit::winit::platform::android::EventLoopBuilderExtAndroid;
use i_slint_backend_winit::{winit, BackendBuilder, SlintEvent};
use jni::objects::{JObject, JString, JValue};
use jni::sys::jint;
use jni::{jni_sig, jni_str, Env, EnvUnowned};
use slint::platform::{Key, WindowEvent};
use slint::ComponentHandle;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static ACTIVITY: OnceLock<AndroidApp> = OnceLock::new();

/// How far the bars and cutouts reach into the window from each side (left,
/// top, right, bottom), and the keyboard from its foot, in its pixels.
static INSETS: Mutex<([i32; 4], i32)> = Mutex::new(([0; 4], 0));

/// What the keyboard on the screen typed, until the app's thread has it.
static TYPED: Mutex<Vec<Typed>> = Mutex::new(vec![]);

/// An edit of the field being typed in: this many letters erased before the
/// cursor and after it, then `text` typed.
struct Typed {
    before: u32,
    after: u32,
    text: String,
}

/// The app, on a thread of its own, until the activity is gone.
#[no_mangle]
fn android_main(activity: AndroidApp) {
    // (What else asks for the activity, anypad, cpal and tayne, finds it there:
    // android-activity put the application there, which has no window.)
    // SAFETY: the VM is the process's, and the activity a global reference
    // GameActivity holds; nothing else runs yet.
    unsafe {
        ndk_context::release_android_context();
        ndk_context::initialize_android_context(activity.vm_as_ptr(), activity.activity_as_ptr());
    }
    let _ = ACTIVITY.set(activity);
    super::run();
}

/// Run `call` with Java's environment and the activity.
fn java<T>(call: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<T>) -> Result<T, String> {
    let app = ACTIVITY.get().ok_or("there is no activity")?;
    // SAFETY: the process's VM, valid for its life.
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
    vm.attach_current_thread(|env| {
        // SAFETY: GameActivity holds the activity as a global reference.
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr().cast()) };
        call(env, &activity)
    })
    .map_err(|e: jni::errors::Error| e.to_string())
}

/// One of `Context`'s folders.
fn folder(of: &'static jni::strings::JNIStr) -> PathBuf {
    let path = java(|env, activity| {
        let file = env.call_method(activity, of, jni_sig!("()Ljava/io/File;"), &[])?.l()?;
        let path = env
            .call_method(
                &file,
                jni_str!("getAbsolutePath"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        env.cast_local::<JString>(path)?.try_to_string(env)
    });
    // (Every app has them: without one there is nowhere to keep a save.)
    PathBuf::from(path.expect("the app's own folder"))
}

pub fn folders() -> Folders {
    let files = folder(jni_str!("getFilesDir"));
    Folders {
        settings: files.clone(),
        data: files.join("Tango"),
        cache: folder(jni_str!("getCacheDir")),
    }
}

pub fn backend(builder: BackendBuilder) -> BackendBuilder {
    let mut events = winit::event_loop::EventLoop::<SlintEvent>::with_user_event();
    events.with_android_app(ACTIVITY.get().expect("the activity").clone());
    builder.with_event_loop_builder(events).with_renderer_name("femtovg")
}

pub fn resumed() {
    if let Some(ui) = super::window() {
        if let Err(e) = ui.show() {
            log::error!("the window didn't come back: {e}");
        }
    }
}

pub fn suspended() {
    if let Some(ui) = super::window() {
        if let Err(e) = ui.hide() {
            log::error!("the window didn't go: {e}");
        }
    }
}

pub fn safe_area(_window: &slint::Window) -> [f32; 4] {
    INSETS.lock().unwrap().0.map(|inset| inset as f32)
}

pub fn keyboard(_window: &slint::Window) -> f32 {
    INSETS.lock().unwrap().1 as f32
}

/// `TangoActivity.insets`, whenever they change, on Android's main thread.
#[no_mangle]
extern "system" fn Java_net_n1gp_tango_TangoActivity_insets<'local>(
    _env: EnvUnowned<'local>,
    _activity: JObject<'local>,
    left: jint,
    top: jint,
    right: jint,
    bottom: jint,
    keyboard: jint,
) {
    *INSETS.lock().unwrap() = ([left, top, right, bottom], keyboard);
}

/// `TangoActivity.typed`: what the keyboard on the screen typed.
#[no_mangle]
extern "system" fn Java_net_n1gp_tango_TangoActivity_typed<'local>(
    mut env: EnvUnowned<'local>,
    _activity: JObject<'local>,
    before: jint,
    text: JString<'local>,
    after: jint,
) {
    let text = env
        .with_env(|env| text.try_to_string(env))
        .resolve::<jni::errors::LogErrorAndDefault>();
    TYPED.lock().unwrap().push(Typed {
        before: before.max(0) as u32,
        after: after.max(0) as u32,
        text,
    });
    if let Err(e) = slint::invoke_from_event_loop(type_in) {
        log::warn!("what the keyboard typed was lost: {e}");
    }
}

/// Type what the keyboard did, in order, as Slint's own keys: an input
/// method's text has none of the window's.
fn type_in() {
    let edits = std::mem::take(&mut *TYPED.lock().unwrap());
    let Some(ui) = super::window() else { return };
    let press = |text: slint::SharedString| {
        let window = ui.window();
        window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        window.dispatch_event(WindowEvent::KeyReleased { text });
    };
    for edit in edits {
        for _ in 0..edit.before {
            press(Key::Backspace.into());
        }
        for _ in 0..edit.after {
            press(Key::Delete.into());
        }
        if !edit.text.is_empty() {
            press(edit.text.into());
        }
    }
}

pub fn open_url(url: &str) -> Result<(), String> {
    java(|env, activity| {
        let url = env.new_string(url)?;
        env.call_method(
            activity,
            jni_str!("openUrl"),
            jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&url)],
        )?;
        Ok(())
    })
}

/// Keep the screen from dimming, or let it.
pub fn keep_awake(on: bool) {
    let kept = java(|env, activity| {
        env.call_method(activity, jni_str!("keepAwake"), jni_sig!("(Z)V"), &[JValue::Bool(on)])?;
        Ok(())
    });
    if let Err(e) = kept {
        log::warn!("the screen may dim: {e}");
    }
}
