//! `rui`: draws UIs that `rui-build` compiled from `.rui` files.
//!
//! The pipeline is schema -> Rust -> build. You describe the UI in a `.rui`
//! file, which can import others: boxes, rows, columns, text, design tokens,
//! style classes, components, and stores of state. `rui-build` turns it into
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
//!     rui_build::compile("ui/app.rui");
//! }
//!
//! // src/main.rs: actions of a `<store name="counter">`, called by `on-click`
//! mod ui {
//!     rui::include_ui!("app");
//! }
//!
//! impl ui::Counter {
//!     pub fn increment(&mut self) {
//!         self.count += 1.0;
//!     }
//! }
//!
//! fn main() -> Result<(), rui::Error> {
//!     rui::launch(ui::WINDOW, ui::UiState::new(), ())
//! }
//! ```

mod app;
pub mod edit;
mod error;
mod image;
mod kit;
#[doc(hidden)]
pub mod layout;
mod motion;
mod render;
mod scroll;
pub mod testing;
mod util;

pub use app::{launch, run, App, Click, Control, Event, View, WindowConfig};
pub use edit::{Editing, Sel};
pub use error::Error;
pub use image::{ImageMeta, ImageSrc};
pub use kit::color::Color;
pub use kit::{assign, color, edit, fmt, KeyPress, Selection, Sort, TextInput};
pub use motion::{Interactive, Layer, ListMeta, Meta, ScrollArea, Shadow};
pub use render::{BoxInstance, Rect, TextLabel};
/// `#[derive(rui::Store)]`: a struct of state that `.rui` files show. See
/// the crate docs; `#[derive(rui::Item)]` is for the items of its lists.
pub use rui_macros::{Emits, Item, Props, Store};
#[doc(hidden)]
pub use util::report;
pub use util::{clip, preview, Items, Query};

/// Key types for matching [`Event::Key`].
pub use winit::keyboard::{Key, ModifiersState, NamedKey};

/// A whole app with no event code of its own: the UI from `ui/<name>.rui`
/// (compiled by `rui_build::compile` in `build.rs`) and a `main` that opens it.
///
/// ```ignore
/// rui::main!("app");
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

/// Text for a label, from what a store holds or a getter returns: `&String`,
/// `&str`, `String` or `Cow<str>`. Used by generated code.
#[doc(hidden)]
pub trait IntoText<'a> {
    fn into_text(self) -> std::borrow::Cow<'a, str>;
}

impl<'a> IntoText<'a> for &'a String {
    fn into_text(self) -> std::borrow::Cow<'a, str> {
        std::borrow::Cow::Borrowed(self.as_str())
    }
}

impl<'a> IntoText<'a> for &'a &str {
    fn into_text(self) -> std::borrow::Cow<'a, str> {
        std::borrow::Cow::Borrowed(self)
    }
}

impl<'a> IntoText<'a> for &'a std::borrow::Cow<'_, str> {
    fn into_text(self) -> std::borrow::Cow<'a, str> {
        std::borrow::Cow::Borrowed(self)
    }
}

impl<'a> IntoText<'a> for &'a str {
    fn into_text(self) -> std::borrow::Cow<'a, str> {
        std::borrow::Cow::Borrowed(self)
    }
}

impl<'a> IntoText<'a> for String {
    fn into_text(self) -> std::borrow::Cow<'a, str> {
        std::borrow::Cow::Owned(self)
    }
}

impl<'a> IntoText<'a> for std::borrow::Cow<'a, str> {
    fn into_text(self) -> std::borrow::Cow<'a, str> {
        self
    }
}

#[doc(hidden)]
pub fn __text<'a>(t: impl IntoText<'a>) -> std::borrow::Cow<'a, str> {
    t.into_text()
}

/// Includes the Rust that `rui-build` generated from a `.rui` file.
///
/// `rui::include_ui!("app")` includes the output of
/// `rui_build::compile("app.rui")`. Put it inside a module to keep the
/// generated names (`WINDOW`, `UiState`, `BOX_*`, `TEXT_*`) together.
#[macro_export]
macro_rules! include_ui {
    ($name:literal) => {
        include!(concat!(env!("OUT_DIR"), "/rui/", $name, ".rs"));
    };
}
