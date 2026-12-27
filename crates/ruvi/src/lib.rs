//! `ruvi`: draws UIs that `ruvi-build` compiled from `.rui` files.
//!
//! The pipeline is schema -> Rust -> build. You describe the UI in a `.rui`
//! file, which can import others: boxes, rows, columns, text, design tokens,
//! style classes, components, and stores of state. `ruvi-build` turns it into
//! Rust in your `build.rs`: layout, styles and colors are resolved at compile
//! time, and state becomes plain `pub` fields. After each event the generated
//! `sync` compares them with what is shown and patches only the boxes and
//! labels bound to what changed. Nothing is parsed or laid out at run time.
//!
//! Layout is generated too: one Rust function per element with every
//! attribute baked in, taking the window size as input, so the UI reflows when
//! the window is resized.
//!
//! This crate is the part that cannot be generated: it opens the window, draws
//! the generated boxes with one instanced SDF shader and the labels with
//! `glyphon`, animates hover, press, ripple, focus and transitions from the
//! generated tables, and turns input into [`Event`]s.
//!
//! Two ways to handle events: [`run`] with one closure, or [`launch`] with an
//! [`App`] that implements a method per kind of event. The helpers
//! [`TextInput`], [`Selection`], [`Sort`], [`fmt`] and [`color`] cover the
//! state most apps keep.
//!
//! ```ignore
//! // build.rs
//! fn main() {
//!     ruvi_build::compile("ui/app.rui");
//! }
//!
//! // src/main.rs: the state and its actions are in the .rui file's <rscript>
//! ruvi::main!("app");
//! ```

// What the derives write says `::ruvi`, also here.
extern crate self as ruvi;

mod app;
mod aria;
mod asks;
mod background;
mod clock;
mod cluster;
mod controls;
mod csv;
pub mod date;
pub mod dev;
pub mod edit;
mod engine;
mod error;
mod files;
mod into_text;
mod kit;
#[doc(hidden)]
pub mod layout;
mod links;
pub mod loading;
pub mod loading_bar;
pub mod mask;
mod meta;
mod platform;
mod render;
pub mod route;
mod rows;
pub mod rules;
pub mod saved;
mod table;
pub mod testing;
pub mod theme;
mod util;
#[cfg(target_family = "wasm")]
pub mod web;
pub mod words;

#[cfg(target_os = "android")]
#[doc(hidden)]
pub use app::android::start as __android;
pub use app::system::data_dir;
pub use app::{launch, run, App, Click, Control, Drag, Effects, Event, Notice, View, WindowConfig};
pub use aria::{Aria, AriaMeta, Role};
pub use asks::modifiers;
#[doc(hidden)]
pub use asks::{__focus_box, __grew, __wait};
pub use asks::{
    close, copy, exit, focus, focus_all, open_window, preload, reset, reset_validation, reveal,
    scroll_around, scroll_to, submit, validate, FormAsk, Opened,
};
pub use background::{Background, Sender, Throttle};
#[doc(hidden)]
pub use clock::now as __now;
pub use controls::{
    drag_window, fullscreen, is_fullscreen, is_maximized, minimize, toggle_fullscreen,
    toggle_maximized, try_close,
};
pub use csv::Csv;
pub use edit::{__rows_in, Editing, Sel};
pub use error::Error;
#[doc(hidden)]
pub use files::{__Limits, __Sifted, __dropped, __names};
pub use files::{paths, Files};
#[doc(hidden)]
pub use into_text::{__set, __text, __write, IntoText};
pub use kit::color::Color;
pub use kit::{assign, color, edit, fmt, KeyPress, Selection, Sort, TextInput};
#[doc(hidden)]
pub use kit::{
    key as __key, rekey as __rekey, rows_changed as __rows_changed, see_rows as __see_rows,
};
#[doc(hidden)]
pub use links::follow as __follow;
pub use links::open_url;
pub use meta::{
    Animate, ClipBox, Effect, How, Interactive, Layer, Lift, ListMeta, Meta, Pointing, Raised,
    ScrollArea, Shadow, Side, Stay, Watch, Watches,
};
pub use platform::{platform, Os, Platform};
pub use render::{
    BoxInstance, Highlight, ImageMeta, ImageSrc, Look, Rect, TextLabel, ITALIC, LINE, MONO, NAMED,
    TRACKING,
};
#[doc(hidden)]
pub use rows::Rows;
/// `#[derive(ruvi::Store)]`: a struct of state that `.rui` files show. See
/// the crate docs; `#[derive(ruvi::Item)]` is for the items of its lists.
pub use ruvi_macros::{Emits, Item, Props, Store};
pub use saved::Saved;
pub use table::Column;
#[doc(hidden)]
pub use table::{
    arrange as __arrange, at as __at, by as __by, by_mut as __by_mut, cell as __cell, At as __At,
    Cell as __Cell, Wanted as __Wanted,
};
pub use util::{clip, preview, uid, Items, Query};
#[doc(hidden)]
pub use util::{cut as __cut, report};
#[cfg(target_os = "android")]
#[doc(hidden)]
pub use winit::platform::android::activity::AndroidApp as __AndroidApp;

/// Key types for matching [`Event::Key`].
pub use winit::keyboard::{Key, ModifiersState, NamedKey};
/// The pointer's shapes, for [`Pointing`].
#[doc(hidden)]
pub use winit::window::CursorIcon;

/// A whole app with no event code of its own: the UI from `ui/<name>.rui`
/// (compiled by `ruvi_build::compile` in `build.rs`) and a `main` that opens it.
///
/// ```ignore
/// ruvi::main!("app");
/// ```
#[macro_export]
macro_rules! main {
    ($name:literal) => {
        mod ui {
            $crate::include_ui!($name);
        }

        fn main() -> ::std::result::Result<(), $crate::Error> {
            $crate::launch(ui::WINDOW, ui::UiState::new(), ())
        }
    };
}

/// Lets Android start the app. Put it in `src/lib.rs`, with the function that
/// runs the app; on other systems, iOS too, it does nothing, and `main` runs
/// it.
///
/// ```ignore
/// pub fn run() -> Result<(), ruvi::Error> {
///     ruvi::launch(ui::WINDOW, ui::UiState::new(), ())
/// }
/// ruvi::mobile!(run);
/// ```
///
/// `ruvi android` builds the library the way Android wants it. To do that
/// yourself, make it a `cdylib` too.
#[macro_export]
macro_rules! mobile {
    ($run:path) => {
        #[cfg(target_os = "android")]
        #[allow(unsafe_code)]
        #[unsafe(no_mangle)]
        fn android_main(app: $crate::__AndroidApp) {
            $crate::__android(app, $run)
        }
    };
}

/// Includes the Rust that `ruvi-build` generated from a `.rui` file.
///
/// `ruvi::include_ui!("app")` includes the output of
/// `ruvi_build::compile("app.rui")`. Put it inside a module to keep the
/// generated names (`WINDOW`, `UiState`, `BOX_*`, `TEXT_*`) together.
#[macro_export]
macro_rules! include_ui {
    ($name:literal) => {
        include!(concat!(env!("OUT_DIR"), "/ruvi/", $name, ".rs"));
    };
}
