//! The window itself: as big as the screen, in the task bar, or moved.

use std::cell::Cell;

/// How a window is, in a test, where there is none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct WindowState {
    pub fullscreen: bool,
    pub maximized: bool,
    pub minimized: bool,
    /// The user began to move it by [`crate::drag_window`].
    pub moved: bool,
}

thread_local! {
    static PRETEND: Cell<WindowState> = const { Cell::new(WindowState {
        fullscreen: false,
        maximized: false,
        minimized: false,
        moved: false,
    }) };
    static ASKED: Cell<Asked> = const { Cell::new(Asked { close: false, moved: false }) };
}

/// What the window has to do once the action is over.
#[derive(Clone, Copy, Default)]
pub(crate) struct Asked {
    /// As if the user closed it.
    pub close: bool,
    /// The system has the pointer now.
    pub moved: bool,
}

pub(crate) fn take() -> Asked {
    ASKED.take()
}

pub(crate) fn pretended() -> WindowState {
    PRETEND.get()
}

pub(crate) fn pretend(state: WindowState) {
    PRETEND.set(state);
}

fn change(f: impl FnOnce(&mut WindowState)) {
    let mut state = PRETEND.get();
    f(&mut state);
    PRETEND.set(state);
}

/// Makes the window as big as the screen, without a title bar, or as it was
/// again. Call it in an action, on the UI's thread, for the window the action
/// is in.
///
/// A browser does that only right after a click or a key, and the user can leave
/// it with Escape, so ask [`is_fullscreen`] and don't remember it. On Android it
/// does nothing.
pub fn fullscreen(on: bool) {
    match crate::files::window() {
        Some(w) => w.set_fullscreen(on.then_some(winit::window::Fullscreen::Borderless(None))),
        None => change(|s| s.fullscreen = on),
    }
}

/// [`fullscreen`], or not if it is.
pub fn toggle_fullscreen() {
    fullscreen(!is_fullscreen());
}

/// Whether the window covers the screen. A `@resize` hears when that changes.
pub fn is_fullscreen() -> bool {
    match crate::files::window() {
        Some(w) => w.fullscreen().is_some(),
        None => PRETEND.get().fullscreen,
    }
}

/// Puts the window away, into the task bar or the dock. Not in a browser or on
/// a phone.
pub fn minimize() {
    match crate::files::window() {
        Some(w) => w.set_minimized(true),
        None => change(|s| s.minimized = true),
    }
}

/// Makes the window as big as there is room, or as it was if it is. Not in a
/// browser or on a phone.
pub fn toggle_maximized() {
    match crate::files::window() {
        Some(w) => w.set_maximized(!w.is_maximized()),
        None => change(|s| s.maximized = !s.maximized),
    }
}

/// Whether the window is as big as there is room.
pub fn is_maximized() -> bool {
    match crate::files::window() {
        Some(w) => w.is_maximized(),
        None => PRETEND.get().maximized,
    }
}

/// Lets the pointer move the window until the button is up, as on its title
/// bar: for a bar of your own in a window that is `frameless`. Call it when the
/// pointer begins to drag, in a `@pan` with `$event.start`, as `<window-bar>`
/// does. Not in a browser or on a phone.
pub fn drag_window() {
    let moved = match crate::files::window() {
        Some(w) => w.drag_window().is_ok(),
        None => {
            change(|s| s.moved = true);
            true
        }
    };
    let asked = ASKED.get();
    ASKED.set(Asked { moved, ..asked });
}

/// Closes the window as the button in its title bar does: [`crate::App::close`]
/// hears of it first and can keep it open, which [`crate::close`] doesn't ask.
pub fn try_close() {
    let asked = ASKED.get();
    ASKED.set(Asked {
        close: true,
        ..asked
    });
}
