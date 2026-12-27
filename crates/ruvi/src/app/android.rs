//! Android, through JNI: what the system covers of the window, the clipboard
//! and the app's folder. Anything that fails is as if it weren't there.

use jni::objects::{JObject, JString, JValue, JValueOwned};
use jni::{jni_sig, jni_str, Env, JavaVM};
use std::path::PathBuf;
use std::sync::Mutex;
use winit::platform::android::activity::AndroidApp;

static APP: Mutex<Option<AndroidApp>> = Mutex::new(None);

pub(super) fn app() -> Option<AndroidApp> {
    APP.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Runs an app that Android started: what `android_main`, which
/// [`crate::mobile!`] writes, does.
#[doc(hidden)]
pub fn start(app: AndroidApp, run: impl FnOnce() -> Result<(), crate::Error>) -> ! {
    *APP.lock().unwrap_or_else(|e| e.into_inner()) = Some(app);
    // Both go to the system's log.
    let code = match run() {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("ruvi: {e}");
            1
        }
    };
    // Android would keep the process and start the app in it again, but an
    // event loop can only be made once.
    std::process::exit(code)
}

/// `f` with the app's activity.
fn with<T>(f: impl FnOnce(&mut Env, &JObject) -> jni::errors::Result<T>) -> Option<T> {
    let app = app()?;
    // SAFETY: both pointers are valid for as long as `app` is. The activity's
    // reference stays android-activity's: `JObject` doesn't delete it.
    #[allow(unsafe_code)]
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let done = vm.attach_current_thread(|env| {
        #[allow(unsafe_code)]
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr().cast()) };
        let out = f(env, &activity);
        if out.is_err() {
            env.exception_clear();
        }
        out
    });
    done.ok()
}

/// Bars, a notch and the keyboard: left, top, right, bottom.
pub(super) fn covered() -> [u32; 4] {
    // `WindowInsets.Type`: status bar, navigation bar, caption bar, keyboard
    // and display cutout.
    const ALL: i32 = 1 | 2 | 4 | 8 | 128;
    let found = with(|env, activity| {
        let window = env
            .call_method(
                activity,
                jni_str!("getWindow"),
                jni_sig!(() -> android.view.Window),
                &[],
            )?
            .l()?;
        let view = env
            .call_method(
                &window,
                jni_str!("getDecorView"),
                jni_sig!(() -> android.view.View),
                &[],
            )?
            .l()?;
        let insets = env
            .call_method(
                &view,
                jni_str!("getRootWindowInsets"),
                jni_sig!(() -> android.view.WindowInsets),
                &[],
            )?
            .l()?;
        if insets.is_null() {
            return Ok([0; 4]); // not on the screen yet
        }
        let int = |v: JValueOwned| v.i().map(|v| v.max(0) as u32);
        if AndroidApp::sdk_version() >= 30 {
            let i = env
                .call_method(
                    &insets,
                    jni_str!("getInsets"),
                    jni_sig!((i32) -> android.graphics.Insets),
                    &[JValue::Int(ALL)],
                )?
                .l()?;
            return Ok([
                int(env.get_field(&i, jni_str!("left"), jni_sig!(i32))?)?,
                int(env.get_field(&i, jni_str!("top"), jni_sig!(i32))?)?,
                int(env.get_field(&i, jni_str!("right"), jni_sig!(i32))?)?,
                int(env.get_field(&i, jni_str!("bottom"), jni_sig!(i32))?)?,
            ]);
        }
        let mut old = |name| int(env.call_method(&insets, name, jni_sig!(() -> i32), &[])?);
        Ok([
            old(jni_str!("getSystemWindowInsetLeft"))?,
            old(jni_str!("getSystemWindowInsetTop"))?,
            old(jni_str!("getSystemWindowInsetRight"))?,
            old(jni_str!("getSystemWindowInsetBottom"))?,
        ])
    });
    found.unwrap_or_default()
}

/// Puts the app in the background.
pub(super) fn leave() {
    with(|env, activity| {
        env.call_method(
            activity,
            jni_str!("moveTaskToBack"),
            jni_sig!((bool) -> bool),
            &[JValue::Bool(true)],
        )?;
        Ok(())
    });
}

fn clipboard<'l>(env: &mut Env<'l>, activity: &JObject) -> jni::errors::Result<JObject<'l>> {
    let name = JString::new(env, "clipboard")?;
    env.call_method(
        activity,
        jni_str!("getSystemService"),
        jni_sig!((java.lang.String) -> java.lang.Object),
        &[JValue::Object(&name)],
    )?
    .l()
}

pub(super) fn copied() -> Option<String> {
    with(|env, activity| {
        let board = clipboard(env, activity)?;
        let clip = env
            .call_method(
                &board,
                jni_str!("getPrimaryClip"),
                jni_sig!(() -> android.content.ClipData),
                &[],
            )?
            .l()?;
        if clip.is_null() {
            return Ok(None);
        }
        let item = env
            .call_method(
                &clip,
                jni_str!("getItemAt"),
                jni_sig!((i32) -> android.content.ClipData::Item),
                &[JValue::Int(0)],
            )?
            .l()?;
        let text = env
            .call_method(
                &item,
                jni_str!("coerceToText"),
                jni_sig!((android.content.Context) -> java.lang.CharSequence),
                &[JValue::Object(activity)],
            )?
            .l()?;
        let text = env
            .call_method(
                &text,
                jni_str!("toString"),
                jni_sig!(() -> java.lang.String),
                &[],
            )?
            .l()?;
        env.cast_local::<JString>(text)?
            .try_to_string(env)
            .map(Some)
    })?
}

pub(super) fn copy(text: &str) {
    with(|env, activity| {
        let board = clipboard(env, activity)?;
        let (label, text) = (JString::new(env, "text")?, JString::new(env, text)?);
        let clip = env
            .call_static_method(
                jni_str!("android/content/ClipData"),
                jni_str!("newPlainText"),
                jni_sig!((java.lang.CharSequence, java.lang.CharSequence) -> android.content.ClipData),
                &[JValue::Object(&label), JValue::Object(&text)],
            )?
            .l()?;
        env.call_method(
            &board,
            jni_str!("setPrimaryClip"),
            jni_sig!((android.content.ClipData) -> void),
            &[JValue::Object(&clip)],
        )?;
        Ok(())
    });
}

/// Shows `url` in the app that is for it. False if there is none.
pub(super) fn view(url: &str) -> bool {
    let done = with(|env, activity| {
        let url = JString::new(env, url)?;
        let uri = env
            .call_static_method(
                jni_str!("android/net/Uri"),
                jni_str!("parse"),
                jni_sig!((java.lang.String) -> android.net.Uri),
                &[JValue::Object(&url)],
            )?
            .l()?;
        let view = JString::new(env, "android.intent.action.VIEW")?;
        let intent = env.new_object(
            jni_str!("android/content/Intent"),
            jni_sig!((java.lang.String, android.net.Uri) -> void),
            &[JValue::Object(&view), JValue::Object(&uri)],
        )?;
        env.call_method(
            activity,
            jni_str!("startActivity"),
            jni_sig!((android.content.Intent) -> void),
            &[JValue::Object(&intent)],
        )?;
        Ok(())
    });
    done.is_some()
}

pub(super) fn files() -> Option<PathBuf> {
    app()?.internal_data_path()
}
