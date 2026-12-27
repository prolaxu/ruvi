//! ruvi in a browser, drawn on a `<canvas>` with WebGL 2.
//!
//! [`crate::launch`] works there too and fills the page. To put an app in a
//! part of a page, or several next to each other, give each a canvas with
//! [`mount`]. Its size is up to the page's CSS.
//!
//! A browser has no fonts to offer: give it some with [`add_font`] first.
//! Without any, only icons are drawn.
//!
//! What a browser doesn't have: threads (see [`crate::Background`]), dialogs
//! to open files (saving one is a download, see [`crate::Files::write`]), files, and reading what was copied outside of the app. Screen
//! readers see the canvas and not what is in it, and a phone's keyboard
//! doesn't open.

use crate::{App, Error, Opened, View, WindowConfig};
use std::cell::{Cell, RefCell};
use std::sync::Arc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::HtmlCanvasElement;
use winit::platform::web::WindowAttributesExtWebSys;
use winit::window::WindowAttributes;

thread_local! {
    static FONTS: RefCell<Vec<Arc<Vec<u8>>>> = const { RefCell::new(Vec::new()) };
    static WHEEL: Cell<bool> = const { Cell::new(false) };
}

pub(crate) fn wheel_was(used: bool) {
    WHEEL.set(used);
}

/// Whether an app had a use for the last turn of the wheel: something in it
/// could scroll that way, or has an `@wheel`.
///
/// The page around an app of [`mount`] scrolls along with it, unless a listener
/// for `wheel` around the canvas asks this and calls `preventDefault`. At the
/// end of what the app has to scroll, the page goes on.
pub fn wheel_used() -> bool {
    WHEEL.get()
}

/// Adds a font (TTF or OTF, not WOFF) for the apps started from now on. Each
/// weight is a font of its own. Text uses the first family ruvi knows, like
/// Inter, Noto Sans or Roboto, and JetBrains Mono or Fira Code for code; else
/// the first one added.
pub fn add_font(bytes: Vec<u8>) {
    FONTS.with_borrow_mut(|f| f.push(Arc::new(bytes)));
}

pub(crate) fn fonts() -> Vec<Arc<Vec<u8>>> {
    FONTS.with_borrow(Clone::clone)
}

/// Runs an app on `canvas`, next to those that already run. Returns at once.
///
/// Keys and the wheel also do what they do in the page, so that it still
/// scrolls: call `preventDefault` there for what should stay in the app. For
/// the wheel, [`wheel_used`] tells.
pub fn mount<V, A>(
    canvas: HtmlCanvasElement,
    config: WindowConfig,
    view: V,
    app: A,
) -> Result<Opened, Error>
where
    V: View + 'static,
    A: App<V> + 'static,
{
    let opened = crate::asks::open_on(canvas, config, view, app);
    crate::app::serve(None)?;
    Ok(opened)
}

/// Has the apps on the page show what changed outside of them. Call it when the
/// page's own code used [`crate::theme`] or [`crate::words`]: an app sees that
/// with its next event, and there may be none for long.
pub fn wake() {
    crate::app::wake();
}

/// `attrs` for a window on `canvas`, or on one that covers the page.
pub(crate) fn placed(
    mut attrs: WindowAttributes,
    canvas: Option<HtmlCanvasElement>,
) -> WindowAttributes {
    // The page's CSS says how large it is.
    attrs.inner_size = None;
    attrs.min_inner_size = None;
    match canvas {
        Some(c) => attrs
            .with_canvas(Some(c))
            .with_prevent_default(false)
            // Focus would scroll the page to it.
            .with_active(false),
        None => {
            let title = attrs.title.clone();
            attrs.with_canvas(cover(&title))
        }
    }
}

fn cover(title: &str) -> Option<HtmlCanvasElement> {
    let document = web_sys::window()?.document()?;
    document.set_title(title);
    let canvas = document.create_element("canvas").ok()?;
    let style = "position:fixed;inset:0;width:100%;height:100%;outline:none;touch-action:none";
    canvas.set_attribute("style", style).ok()?;
    document.body()?.append_child(&canvas).ok()?;
    canvas.dyn_into().ok()
}

/// Runs `work` once the browser has drawn what changed.
pub(crate) fn later(work: impl FnOnce() + 'static) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let work = Closure::once_into_js(work);
    // Longer than a frame: a page that waits should show that it does.
    let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(work.unchecked_ref(), 32);
}

pub(crate) fn copy(text: &str) {
    // Elsewhere there is no clipboard to ask.
    if let Some(w) = web_sys::window().filter(|w| w.is_secure_context()) {
        let _ = w.navigator().clipboard().write_text(text);
    }
}

/// Opens a link in a new tab that can't reach this page. The browser doesn't
/// say whether it let it.
pub(crate) fn open(url: &str) -> bool {
    let Some(w) = web_sys::window() else {
        return false;
    };
    // Mail and calls go to another program, and would leave an empty tab.
    let to = if url.starts_with("http") {
        "_blank"
    } else {
        "_self"
    };
    let how = "noopener,noreferrer";
    w.open_with_url_and_target_and_features(url, to, how)
        .is_ok()
}

/// Whether the browser has a network. It knows for sure only when it has none:
/// one that leads nowhere counts too. Native apps have to try a request.
pub fn online() -> bool {
    web_sys::window().is_none_or(|w| w.navigator().on_line())
}

/// The system the browser runs on, and whether its screen feels fingers.
pub(crate) fn system() -> (crate::Os, bool) {
    let Some(w) = web_sys::window() else {
        return (crate::Os::Other, false);
    };
    let n = w.navigator();
    let points = n.max_touch_points();
    let agent = n.user_agent().unwrap_or_default();
    (crate::platform::by_name(&agent, points), points > 0)
}

pub(crate) fn random(out: &mut [u8]) {
    if let Some(c) = web_sys::window().and_then(|w| w.crypto().ok()) {
        let _ = c.get_random_values_with_u8_array(out);
    }
}

/// Lets the browser save `bytes` as a file, where it saves downloads.
pub(crate) fn download(name: &str, bytes: &[u8]) -> Result<(), wasm_bindgen::JsValue> {
    use web_sys::js_sys::{Array, Uint8Array};
    let none = || wasm_bindgen::JsValue::from_str("there is no page");
    let window = web_sys::window().ok_or_else(none)?;
    let document = window.document().ok_or_else(none)?;
    let parts = Array::of1(&Uint8Array::from(bytes));
    let blob = web_sys::Blob::new_with_u8_array_sequence(&parts)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)?;
    let link = document.create_element("a")?;
    link.set_attribute("href", &url)?;
    link.set_attribute("download", name)?;
    link.unchecked_into::<web_sys::HtmlElement>().click();
    // It keeps the bytes in memory, and the browser reads them only now.
    let done = Closure::once_into_js(move || {
        let _ = web_sys::Url::revoke_object_url(&url);
    });
    window
        .set_timeout_with_callback_and_timeout_and_arguments_0(done.unchecked_ref(), 60_000)
        .map(|_| ())
}

pub(crate) fn reduced_motion() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok()?)
        .is_some_and(|m| m.matches())
}

pub(crate) fn log(text: &str) {
    web_sys::console::error_1(&text.into());
}
