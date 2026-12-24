//! Android: the activity (`android/kotlin`, made of tayne's), which loads the
//! app as a library and calls [`android_main`]; and what the app asks of it.

use super::Folders;
use jni::objects::{JString, JValue};
use jni::{jni_sig, jni_str};
use std::path::PathBuf;
use tayne::device::{java, AndroidApp};

pub use tayne::device::set_platform;

/// The app, on a thread of its own, until the activity is gone.
#[no_mangle]
fn android_main(activity: AndroidApp) {
    tayne::device::attach(activity);
    super::run();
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

pub fn safe_area(_window: &slint::Window) -> [f32; 4] {
    let in_from = tayne::device::insets().unwrap_or_default();
    [in_from.left, in_from.top, in_from.right, in_from.bottom].map(|inset| inset as f32)
}

pub fn keyboard(_window: &slint::Window) -> f32 {
    tayne::device::insets().unwrap_or_default().keyboard as f32
}

pub fn open_url(url: &str) -> Result<(), String> {
    java(|env, activity| {
        let action = env.new_string("android.intent.action.VIEW")?;
        let url = env.new_string(url)?;
        let uri = env
            .call_static_method(
                jni_str!("android/net/Uri"),
                jni_str!("parse"),
                jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
                &[JValue::Object(&url)],
            )?
            .l()?;
        let intent = env.new_object(
            jni_str!("android/content/Intent"),
            jni_sig!("(Ljava/lang/String;Landroid/net/Uri;)V"),
            &[JValue::Object(&action), JValue::Object(&uri)],
        )?;
        env.call_method(
            activity,
            jni_str!("startActivity"),
            jni_sig!("(Landroid/content/Intent;)V"),
            &[JValue::Object(&intent)],
        )?;
        Ok(())
    })
}
