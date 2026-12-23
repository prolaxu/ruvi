//! What a store can ask of the window it is in, and of the app.

use crate::{App, View, WindowConfig};
use std::any::Any;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;

#[derive(Default)]
struct Asks {
    copy: Option<String>,
    exit: bool,
    close: bool,
    open: Vec<NewWindow>,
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
/// `ruvi::focus("notes.title")`. Call it in an action, on the UI's thread.
pub fn focus(path: impl Into<String>) {
    ASKS.with_borrow_mut(|a| a.focus = Some((path.into(), false)));
}

/// Like [`focus`], with all of its text selected: typing replaces it.
pub fn focus_all(path: impl Into<String>) {
    ASKS.with_borrow_mut(|a| a.focus = Some((path.into(), true)));
}

/// Ends the app and closes all its windows, like [`crate::Control::exit`]: for
/// a "Quit" button. Call it in an action, on the UI's thread.
pub fn exit() {
    ASKS.with_borrow_mut(|a| a.exit = true);
}

/// Closes the window that the action is in, like [`crate::Control::close`]:
/// for "Done" in a settings window, or "Discard" in a dialog about unsaved
/// changes. The app ends with its last window. Call it in an action, on the
/// UI's thread.
pub fn close() {
    ASKS.with_borrow_mut(|a| a.close = true);
}

/// Opens another window, with a UI and an [`App`] of its own (`()` if it needs
/// none), as [`crate::launch`] does for the first one. Call it in an action, on
/// the UI's thread; the window comes up after it.
///
/// ```ignore
/// mod settings {
///     ruvi::include_ui!("settings");
/// }
///
/// #[derive(ruvi::Store)]
/// pub struct Menu {
///     #[ruvi(skip)]
///     settings: ruvi::Opened,
/// }
///
/// impl Menu {
///     pub fn settings(&mut self) {
///         // The one that is open, or a new one.
///         if !self.settings.focus() {
///             let ui = settings::UiState::new();
///             self.settings = ruvi::open_window(settings::WINDOW, ui, ());
///         }
///     }
/// }
/// ```
///
/// Each window has its own state. To tell another one something, give it a
/// [`crate::Sender`] of a [`crate::Background`] in a store here: what it sends
/// comes to this store's `on_background`.
///
/// In a test no window opens: [`crate::testing::Screen::opened`] has it.
pub fn open_window<V, A>(config: WindowConfig, view: V, app: A) -> Opened
where
    V: View + 'static,
    A: App<V> + 'static,
{
    let handle = Opened(Some(Arc::new(Handle {
        open: AtomicBool::new(true),
        ..Handle::default()
    })));
    let new = NewWindow {
        config,
        ui: Box::new((view, app)),
        shell: crate::app::shell::<V, A>,
        handle: handle.clone(),
    };
    ASKS.with_borrow_mut(|a| a.open.push(new));
    handle
}

/// A window that [`open_window`] opened. The default is one that isn't open.
/// The window stays when this is dropped.
#[derive(Clone, Debug, Default)]
pub struct Opened(Option<Arc<Handle>>);

#[derive(Debug, Default)]
struct Handle {
    open: AtomicBool,
    focus: AtomicBool,
    close: AtomicBool,
}

impl Opened {
    /// Whether it is still open.
    pub fn is_open(&self) -> bool {
        self.0.as_ref().is_some_and(|h| h.open.load(Relaxed))
    }

    /// Brings it to the front, as far as the desktop lets apps do that. False
    /// if it isn't open any more.
    pub fn focus(&self) -> bool {
        if let Some(h) = &self.0 {
            h.focus.store(true, Relaxed);
        }
        self.is_open()
    }

    /// Closes it, without [`crate::App::close`].
    pub fn close(&self) {
        if let Some(h) = &self.0 {
            h.close.store(true, Relaxed);
        }
    }

    pub(crate) fn take_focus(&self) -> bool {
        self.0
            .as_ref()
            .is_some_and(|h| h.focus.swap(false, Relaxed))
    }

    pub(crate) fn closing(&self) -> bool {
        self.0.as_ref().is_some_and(|h| h.close.load(Relaxed))
    }

    /// The window is gone.
    pub(crate) fn gone(&self) {
        if let Some(h) = &self.0 {
            h.open.store(false, Relaxed);
        }
    }
}

/// A window to open.
pub(crate) struct NewWindow {
    pub config: WindowConfig,
    /// The `(V, A)` it was given.
    pub ui: Box<dyn Any>,
    /// Makes a window of those.
    pub shell: fn(WindowConfig, Box<dyn Any>, Opened) -> Box<dyn crate::app::Win>,
    pub handle: Opened,
}

pub(crate) fn take_windows() -> Vec<NewWindow> {
    ASKS.with_borrow_mut(|a| std::mem::take(&mut a.open))
}

pub(crate) fn take_close() -> bool {
    ASKS.with_borrow_mut(|a| std::mem::take(&mut a.close))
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
