//! What a store can ask of the window it is in, and of the app.

use crate::{App, Files, ModifiersState, View, WindowConfig};
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;

#[derive(Default)]
struct Asks {
    copy: Option<String>,
    preload: Vec<String>,
    exit: bool,
    close: bool,
    open: Vec<NewWindow>,
    /// And whether all of its text gets selected.
    focus: Option<(String, bool)>,
    reveal: Option<Reveal>,
    scroll: Option<Where>,
    forms: Vec<(String, FormAsk)>,
    control: Option<usize>,
    grew: Option<(f32, [bool; 2])>,
    wait: Option<String>,
    /// And whether more than one can be chosen.
    files: Option<(Files, bool)>,
}

/// A `<scroll>` by its `id`, or the one around what was clicked, and how far
/// to scroll it.
pub(crate) type Where = (Option<String>, f32);

/// The `id` of a `<scroll>`, and what of its content to show.
pub(crate) type Reveal = (String, f32, f32);

thread_local! {
    static ASKS: RefCell<Asks> = RefCell::default();
    static HELD: Cell<ModifiersState> = const { Cell::new(ModifiersState::empty()) };
}

/// The keys held down while the action that runs was started, like Shift for
/// a click that picks all rows up to this one:
/// `if ruvi::modifiers().shift_key() { ... }`.
pub fn modifiers() -> ModifiersState {
    HELD.get()
}

pub(crate) fn hold(keys: ModifiersState) {
    HELD.set(keys);
}

/// Puts `text` on the clipboard. Call it in an action, on the UI's thread.
pub fn copy(text: impl Into<String>) {
    ASKS.with_borrow_mut(|a| a.copy = Some(text.into()));
}

/// Reads and decodes the picture at `path` in the background, so that an
/// `<img :src>` shows it at once: the next photo, or the pictures of a page
/// that is about to open. Those on screen go first. Call it in an action or in
/// `init`, on the UI's thread, for the window that will show it.
///
/// It takes memory like a picture that shows. Once all of them take more than
/// 128 MB, those that haven't been shown for long are dropped, so preload what
/// comes next and not a whole folder. One that can't be read is tried again
/// when it is shown.
///
/// For a picture that is always the same, write `<img preload>`.
pub fn preload(path: impl Into<String>) {
    ASKS.with_borrow_mut(|a| a.preload.push(path.into()));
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

/// Scrolls the `<scroll>` with this `id` just enough to show what is from
/// `top` to `bottom` in it, in pixels from the start of its content:
/// `f32::MAX` for both is the end. For moving through a list with the keys,
/// where row 12 of rows 28 high is at `12.0 * 28.0`, or for a chat or a log
/// that follows what is added. Rows added in the same action count. Call it
/// in an action, on the UI's thread.
///
/// ```ignore
/// // <scroll id="log" height="fill"> ... </scroll>
/// self.lines.push(line);
/// ruvi::reveal("log", f32::MAX, f32::MAX);
/// ```
pub fn reveal(id: impl Into<String>, top: f32, bottom: f32) {
    ASKS.with_borrow_mut(|a| a.reveal = Some((id.into(), top, bottom)));
}

/// Scrolls the `<scroll>` with this `id` so that what is `y` pixels from the
/// start of its content is at its top (or left), or as far as it goes: 0 is the
/// start and `f32::MAX` the end. An empty `id` is the page itself, in a window
/// whose content scrolls without a `<scroll>`. It eases there. Call it in an
/// action, on the UI's thread.
///
/// ```ignore
/// // <scroll id="list" class="flex-1" @scroll="view.top = $event.y"> ... </scroll>
/// ruvi::scroll_to("list", self.saved_top);
/// ```
pub fn scroll_to(id: impl Into<String>, y: f32) {
    ASKS.with_borrow_mut(|a| a.scroll = Some((Some(id.into()), y)));
}

/// Like [`scroll_to`], for the `<scroll>` that the clicked element is in, or
/// the page: for a button that goes back to the top, wherever it is used. In
/// a `@click` only.
pub fn scroll_around(y: f32) {
    ASKS.with_borrow_mut(|a| a.scroll = Some((None, y)));
}

/// What a form is asked to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormAsk {
    /// Runs its `@submit`, if all in it is right.
    Submit,
    /// Shows what is wrong in it.
    Validate,
    /// Runs its `@reset`, and shows nothing as wrong.
    Reset,
    /// Only the second of these.
    ResetValidation,
}

fn ask_form(id: impl Into<String>, ask: FormAsk) {
    ASKS.with_borrow_mut(|a| a.forms.push((id.into(), ask)));
}

/// Submits the `<form>` with this `id`, as its submit button does: it runs
/// `@submit` if all in it is right, or shows what is wrong. In a list's rows
/// the third one is `"form[2]"`. Call it in an action, on the UI's thread; it
/// happens right after it.
pub fn submit(id: impl Into<String>) {
    ask_form(id, FormAsk::Submit);
}

/// Shows what is wrong in the `<form>` with this `id`, and tells its
/// `@validation-success` or `@validation-error`. Call it like [`submit`].
pub fn validate(id: impl Into<String>) {
    ask_form(id, FormAsk::Validate);
}

/// Resets the `<form>` with this `id`, as its reset button does: it runs
/// `@reset`, which empties the fields, and shows nothing as wrong. Call it
/// like [`submit`].
pub fn reset(id: impl Into<String>) {
    ask_form(id, FormAsk::Reset);
}

/// Shows nothing in the `<form>` with this `id` as wrong, until it is changed
/// or validated again. Call it like [`submit`].
pub fn reset_validation(id: impl Into<String>) {
    ask_form(id, FormAsk::ResetValidation);
}

/// Gives the keyboard to the control that is box `index`.
#[doc(hidden)]
pub fn __focus_box(index: usize) {
    ASKS.with_borrow_mut(|a| a.control = Some(index));
}

/// In a `@resize` only: the element got `by` pixels taller. What it scrolls in
/// stays at the end, or, if that came `above`, at what it shows; without
/// `from_start` only if it isn't at the start.
#[doc(hidden)]
pub fn __grew(by: f32, above: bool, from_start: bool) {
    ASKS.with_borrow_mut(|a| a.grew = Some((by, [above, from_start])));
}

/// When a `@timer` is asked for its time: the seconds, a space, and what makes
/// them start over.
#[doc(hidden)]
pub fn __wait(text: &str) {
    ASKS.with_borrow_mut(|a| a.wait = Some(text.into()));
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
        #[cfg(target_family = "wasm")]
        canvas: None,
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
    /// Where in the page it goes.
    #[cfg(target_family = "wasm")]
    pub canvas: Option<web_sys::HtmlCanvasElement>,
}

/// [`open_window`] on a canvas of the page.
#[cfg(target_family = "wasm")]
pub(crate) fn open_on<V, A>(
    canvas: web_sys::HtmlCanvasElement,
    config: WindowConfig,
    view: V,
    app: A,
) -> Opened
where
    V: View + 'static,
    A: App<V> + 'static,
{
    let handle = open_window(config, view, app);
    ASKS.with_borrow_mut(|a| {
        if let Some(new) = a.open.last_mut() {
            new.canvas = Some(canvas);
        }
    });
    handle
}

pub(crate) fn files_here(files: Files, many: bool) {
    ASKS.with_borrow_mut(|a| a.files = Some((files, many)));
}

pub(crate) fn take_files() -> Option<(Files, bool)> {
    ASKS.with_borrow_mut(|a| a.files.take())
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

pub(crate) fn take_preloads() -> Vec<String> {
    ASKS.with_borrow_mut(|a| std::mem::take(&mut a.preload))
}

pub(crate) fn take_focus() -> Option<(String, bool)> {
    ASKS.with_borrow_mut(|a| a.focus.take())
}

pub(crate) fn take_forms() -> Vec<(String, FormAsk)> {
    ASKS.with_borrow_mut(|a| std::mem::take(&mut a.forms))
}

pub(crate) fn take_control() -> Option<usize> {
    ASKS.with_borrow_mut(|a| a.control.take())
}

pub(crate) fn take_wait() -> Option<String> {
    ASKS.with_borrow_mut(|a| a.wait.take())
}

pub(crate) fn take_grew() -> Option<(f32, [bool; 2])> {
    ASKS.with_borrow_mut(|a| a.grew.take())
}

pub(crate) fn take_scroll() -> Option<Where> {
    ASKS.with_borrow_mut(|a| a.scroll.take())
}

pub(crate) fn take_reveal() -> Option<Reveal> {
    ASKS.with_borrow_mut(|a| a.reveal.take())
}
