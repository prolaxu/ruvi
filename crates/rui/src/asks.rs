//! What a store can ask of the window it is in.

use std::cell::RefCell;

#[derive(Default)]
struct Asks {
    copy: Option<String>,
    exit: bool,
    /// And whether all of its text gets selected.
    focus: Option<(String, bool)>,
}

thread_local! {
    static ASKS: RefCell<Asks> = RefCell::default();
}

/// Puts `text` on the clipboard. Call it in an action, on the UI's thread.
pub fn copy(text: impl Into<String>) {
    ASKS.with_borrow_mut(|a| a.copy = Some(text.into()));
}

/// Gives the keyboard to the text box with `v-model="path"`, like
/// `rui::focus("notes.title")`. Call it in an action, on the UI's thread.
pub fn focus(path: impl Into<String>) {
    ASKS.with_borrow_mut(|a| a.focus = Some((path.into(), false)));
}

/// Like [`focus`], with all of its text selected: typing replaces it.
pub fn focus_all(path: impl Into<String>) {
    ASKS.with_borrow_mut(|a| a.focus = Some((path.into(), true)));
}

/// Closes the window and ends the app, like [`crate::Control::exit`]: for a
/// "Quit" button, or "Discard" in a dialog about unsaved changes. Call it in
/// an action, on the UI's thread.
pub fn exit() {
    ASKS.with_borrow_mut(|a| a.exit = true);
}

pub(crate) fn take_exit() -> bool {
    ASKS.with_borrow_mut(|a| std::mem::take(&mut a.exit))
}

pub(crate) fn take_copy() -> Option<String> {
    ASKS.with_borrow_mut(|a| a.copy.take())
}

pub(crate) fn take_focus() -> Option<(String, bool)> {
    ASKS.with_borrow_mut(|a| a.focus.take())
}
