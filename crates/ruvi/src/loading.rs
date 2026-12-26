//! A cover over the whole window while something has to be waited for:
//!
//! ```ignore
//! ruvi::loading::show("Saving your work");
//! self.save.run(|| write_file());
//! // and in `on_background`, when it is done
//! ruvi::loading::hide();
//! ```
//!
//! The page needs a `<loading />` of `ruvi:kit` that shows it, at most one in
//! a window. Call these in an action, on the UI's thread.

use std::cell::{Cell, RefCell};

thread_local! {
    static VERSION: Cell<u32> = const { Cell::new(0) };
    static SHOWN: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Changes with each call here and in [`crate::loading_bar`].
pub(crate) fn version() -> u32 {
    VERSION.get()
}

pub(crate) fn changed() {
    // As an `f32` in `Notice` it is still exact.
    VERSION.set((VERSION.get() + 1) % (1 << 24));
}

/// Covers the window, with `message` under the spinner; an empty one is none.
/// If it is covered already, only the message changes.
pub fn show(message: impl Into<String>) {
    SHOWN.set(Some(message.into()));
    changed();
}

/// Takes the cover away, however often [`show`] was called.
pub fn hide() {
    if SHOWN.take().is_some() {
        changed();
    }
}

/// The message while the window is covered, `None` while it isn't.
pub fn shown() -> Option<String> {
    SHOWN.with_borrow(|s| s.clone())
}
