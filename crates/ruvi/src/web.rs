//! ruvi in a browser, drawn on a `<canvas>` with WebGL 2.
//!
//! [`crate::launch`] works there too and fills the page. To put an app in a
//! part of a page, or several next to each other, give each a canvas with
//! [`mount`]. Its size is up to the page's CSS.
//!
//! A browser has no fonts to offer: give it some with [`add_font`] first.
//! Without any, only icons are drawn.
//!
//! What a browser doesn't have: threads (see [`crate::Background`]), file
//! dialogs, files, and reading what was copied outside of the app. Screen
//! readers see the canvas and not what is in it, and a phone's keyboard
//! doesn't open.

use crate::{App, Error, Opened, View, WindowConfig};
use std::cell::RefCell;
use std::sync::Arc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::HtmlCanvasElement;
use winit::platform::web::WindowAttributesExtWebSys;
use winit::window::WindowAttributes;

thread_local! {
    static FONTS: RefCell<Vec<Arc<Vec<u8>>>> = const { RefCell::new(Vec::new()) };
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
/// scrolls: call `preventDefault` there for what should stay in the app.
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

pub(crate) fn reduced_motion() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok()?)
        .is_some_and(|m| m.matches())
}

pub(crate) fn log(text: &str) {
    web_sys::console::error_1(&text.into());
}
