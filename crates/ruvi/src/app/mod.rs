//! What an app uses to start and to handle events: [`launch`] with an [`App`],
//! or [`run`] with one closure.
//!
//! - `view`: the interface between generated code and the runtime
//! - `window`: the real windows, each driving the headless `engine`
//! - `system`, `android`: what differs from one system to the next
//! - `link`: the connection to `ruvi dev`, in debug builds
//! - `bench`: `RUVI_BENCH`, how long frames take
//! - `snapshot`: `RUVI_SNAPSHOT`, one frame to a file

use crate::Error;
use std::time::Duration;
use winit::keyboard::{Key, ModifiersState};

#[cfg(target_os = "android")]
pub(crate) mod android;
mod bench;
// Nothing in a browser starts it.
#[cfg_attr(target_family = "wasm", allow(dead_code))]
mod link;
mod reader;
mod snapshot;
pub(crate) mod system;
pub(crate) use snapshot::shoot;
mod view;
mod window;

pub use view::{Drag, Effects, Notice, View};
#[cfg(target_family = "wasm")]
pub(crate) use window::{serve, wake};
pub(crate) use window::{shell, Win};

/// Window settings, generated from the `<ui>` element as `WINDOW`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowConfig {
    pub title: &'static str,
    /// What the desktop knows the app by: the name of its `.desktop` file,
    /// without the ending.
    pub app_id: &'static str,
    /// A PNG, JPEG or WebP for the title bar and the task switcher on X11. Wayland
    /// takes the one in the `.desktop` file.
    pub icon: Option<&'static [u8]>,
    /// Initial inner size in logical pixels.
    pub width: u32,
    pub height: u32,
    /// Smallest inner size the window can be resized to.
    pub min_width: u32,
    pub min_height: u32,
    /// sRGB clear color.
    pub background: [f32; 4],
    pub resizable: bool,
    /// Without a title bar and a frame: the app draws its own.
    pub frameless: bool,
}

/// Input passed to the handler given to [`run`]. Positions are logical pixels.
#[derive(Debug)]
#[non_exhaustive]
pub enum Event<'a> {
    /// Sent once, after the window opens and before the first frame: a good
    /// place to load data and start a timer with [`Control::set_tick`].
    Start,
    /// The timer set with [`Control::set_tick`] fired.
    Tick,
    /// A click (press and release on the same element), or Enter/Space on the
    /// focused element. `target` is the `id` of the topmost box with an id
    /// there; `item` is its index when that box is inside a `<list>` row.
    Click {
        x: f32,
        y: f32,
        target: Option<&'static str>,
        item: Option<usize>,
    },
    /// The cursor moved onto a different box with an id (or off all of them).
    Hover {
        target: Option<&'static str>,
        item: Option<usize>,
    },
    /// A key was pressed and not used for focus navigation. `text` is the text it types, if any.
    Key {
        key: &'a Key,
        text: Option<&'a str>,
        modifiers: ModifiersState,
    },
    /// The window was resized; sizes are logical pixels.
    Resize { width: f32, height: f32 },
    /// The user is closing the window. It closes after the handler, unless
    /// that calls [`Control::stay_open`].
    Close,
}

/// Lets the handler control the app.
#[derive(Debug, Default)]
pub struct Control {
    pub(crate) exit: bool,
    pub(crate) close: bool,
    pub(crate) stay: bool,
    pub(crate) tick: Option<Option<Duration>>,
}

impl Control {
    /// Ends the app once the handler returns: closes all its windows and
    /// returns from [`run`].
    pub fn exit(&mut self) {
        self.exit = true;
    }

    /// Closes this window once the handler returns. The app ends with its
    /// last window.
    pub fn close(&mut self) {
        self.close = true;
    }

    /// Keeps the window open after [`Event::Close`], to ask about unsaved
    /// changes. Close it later with [`Control::close`] or [`crate::close`].
    pub fn stay_open(&mut self) {
        self.stay = true;
    }

    /// Sends [`Event::Tick`] every `every`, or stops the timer with `None`.
    pub fn set_tick(&mut self, every: Option<Duration>) {
        self.tick = Some(every.map(|d| d.max(Duration::from_millis(1))));
    }

    /// Sends [`Event::Tick`] (or calls [`App::tick`]) every `period`.
    pub fn every(&mut self, period: Duration) {
        self.set_tick(Some(period));
    }

    /// Stops the timer.
    pub fn stop_timer(&mut self) {
        self.set_tick(None);
    }
}

/// A click on an element with an `id`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Click {
    /// The element's `id`.
    pub id: &'static str,
    /// The row, when the element is inside a `<list>` item.
    pub item: Option<usize>,
    pub x: f32,
    pub y: f32,
}

/// An app as a set of handlers: implement only the ones you need and start it
/// with [`launch`]. `V` is the generated `UiState`. Handlers change the app's
/// state; [`App::view`] copies it into the UI state.
///
/// ```ignore
/// struct Counter { n: u32 }
///
/// impl ruvi::App<ui::UiState> for Counter {
///     fn click(&mut self, _: &mut ui::UiState, click: ruvi::Click, _: &mut ruvi::Control) {
///         if click.id == "plus" {
///             self.n += 1;
///         }
///     }
///
///     fn view(&self, ui: &mut ui::UiState) {
///         ui.count = self.n as f32;
///     }
/// }
///
/// fn main() -> Result<(), ruvi::Error> {
///     ruvi::launch(ui::WINDOW, ui::UiState::new(), Counter { n: 0 })
/// }
/// ```
#[allow(unused_variables)]
pub trait App<V> {
    /// The window opened; nothing is drawn yet. Load data, start a timer.
    fn start(&mut self, ui: &mut V, ctl: &mut Control) {}
    /// The timer from [`Control::every`] fired.
    fn tick(&mut self, ui: &mut V, ctl: &mut Control) {}
    /// An element with an `id` was clicked, or activated with Enter / Space.
    fn click(&mut self, ui: &mut V, click: Click, ctl: &mut Control) {}
    /// A key the runtime didn't use itself (for focus or scrolling).
    fn key(&mut self, ui: &mut V, key: crate::KeyPress<'_>, ctl: &mut Control) {}
    /// The cursor moved onto another element with an `id`, or off all of them.
    fn hover(
        &mut self,
        ui: &mut V,
        id: Option<&'static str>,
        item: Option<usize>,
        ctl: &mut Control,
    ) {
    }
    /// The window was resized (logical pixels).
    fn resize(&mut self, ui: &mut V, width: f32, height: f32, ctl: &mut Control) {}
    /// The user is closing the window: save what must not be lost, or keep it
    /// open with [`Control::stay_open`] and ask. Not called when the app
    /// closes it itself, or ends.
    fn close(&mut self, ui: &mut V, ctl: &mut Control) {}
    /// Copies the app's own state into the UI state, after `start`, `tick`,
    /// `click`, `key` and `close`. Write everything every time: ruvi compares with what
    /// is shown and only updates what changed, so handlers just change state.
    fn view(&self, ui: &mut V) {}
}

/// An app with no Rust event code: everything happens in `.rui` `on-click` actions.
impl<V> App<V> for () {}

/// Runs an [`App`]. Like [`run`], but with a handler per kind of event.
pub fn launch<V, A>(config: WindowConfig, view: V, mut app: A) -> Result<(), Error>
where
    V: View + 'static,
    A: App<V> + 'static,
{
    run(config, view, move |ui, event, ctl| {
        handle(&mut app, ui, event, ctl)
    })
}

/// Calls the [`App`] method for `event`, then [`App::view`] if it may have
/// changed the app's state.
pub(crate) fn handle<V>(app: &mut impl App<V>, ui: &mut V, event: Event<'_>, ctl: &mut Control) {
    match event {
        Event::Start => app.start(ui, ctl),
        Event::Tick => app.tick(ui, ctl),
        Event::Close => app.close(ui, ctl),
        Event::Click {
            x,
            y,
            target: Some(id),
            item,
        } => app.click(ui, Click { id, item, x, y }, ctl),
        Event::Key {
            key,
            text,
            modifiers,
        } => app.key(
            ui,
            crate::KeyPress {
                key,
                text,
                modifiers,
            },
            ctl,
        ),
        Event::Hover { target, item } => return app.hover(ui, target, item, ctl),
        Event::Resize { width, height } => return app.resize(ui, width, height, ctl),
        Event::Click { target: None, .. } => return,
    }
    app.view(ui);
}

/// Opens a window for `view` and runs until it is closed, and those that
/// [`crate::open_window`] opened.
///
/// `handler` gets every [`Event`]; change the view's state fields to change
/// what is shown. After each event the view syncs, and the window redraws if
/// anything changed or while an animation runs; otherwise it sleeps.
///
/// Content taller than the window scrolls with the wheel, Page Up/Down and
/// Home/End, and Tab scrolls the focused element into view.
///
/// Environment: `RUVI_SNAPSHOT=out.png` renders one frame to that file and
/// exits, without opening a window (`RUVI_SNAPSHOT_SCROLL=px` scrolls it first);
/// `RUVI_WINDOW_SIZE=800x600` overrides the initial size;
/// `RUVI_REDUCED_MOTION=1` turns animations off.
pub fn run<V, F>(config: WindowConfig, view: V, handler: F) -> Result<(), Error>
where
    V: View + 'static,
    F: FnMut(&mut V, Event<'_>, &mut Control) + 'static,
{
    window::run(config, view, handler)
}
