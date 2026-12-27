//! The real windows: turns `winit` events into calls on each one's [`Engine`]
//! and draws its frames. Nothing is decided here, so it stays small: this is
//! the part tests can't run.

use super::link::Link;
use super::reader;
use super::snapshot::{make_frame, pair, Snapshot};
use super::system::{modifier, shortcuts, Room, SystemClipboard, PHONE};
use super::{Control, Event, View, WindowConfig};
use crate::asks::Opened;
use crate::background::Bell;
use crate::clock::Instant;
use crate::engine::{Clipboard, Engine, Phase};
use crate::render::Renderer;
use crate::theme::Mode;
use crate::Error;
use std::any::Any;
use std::sync::{Arc, Weak};
use std::time::Duration;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Icon, ResizeDirection, Theme, Window, WindowAttributes, WindowId};

/// Pixels one notch of a wheel scrolls.
const WHEEL_LINE: f32 = 60.0;
/// How often in a row a lost GPU is opened again before giving up, and how
/// long the driver gets in between to come back.
const REOPENS: u32 = 5;
const REOPEN_WAIT: Duration = Duration::from_millis(200);
/// While something moves, how often a screen reader is told where things are.
const TELL: Duration = Duration::from_millis(200);
/// The longest step an animation takes, after a stall.
const MAX_STEP: f32 = 1.0 / 20.0;
/// How long after the last frame the GPU is surely done with it.
const REST: Duration = Duration::from_millis(300);
/// No event tells that a phone's keyboard comes or goes. So ruvi looks: often
/// while it should be on its way, and now and then while one types.
const KEYBOARD_MOVES: Duration = Duration::from_millis(1200);
const LOOK_SOON: Duration = Duration::from_millis(60);
const LOOK_LATER: Duration = Duration::from_millis(500);

pub(super) fn run<V, F>(mut config: WindowConfig, view: V, mut handler: F) -> Result<(), Error>
where
    V: View + 'static,
    F: FnMut(&mut V, Event<'_>, &mut Control) + 'static,
{
    crate::render::select_vulkan_drivers();
    let size = std::env::var("RUVI_WINDOW_SIZE").ok();
    if let Some((w, h)) = size.and_then(|v| pair(&v, 'x')) {
        (config.width, config.height) = (w, h);
    }
    let reduced = reduced_motion();
    let size = (config.width as f32, config.height as f32);
    if let Some(snapshot) = Snapshot::from_env() {
        return snapshot.take(&config, Engine::new(view, size, reduced), &mut handler);
    }
    if let Some(frames) = super::bench::frames() {
        let engine = Engine::new(view, size, reduced);
        return super::bench::run(frames, &config, engine, &mut handler);
    }
    #[cfg(target_family = "wasm")]
    return serve(Some(Box::new(Shell::new(
        config,
        view,
        handler,
        Opened::default(),
    ))));
    #[cfg(not(target_family = "wasm"))]
    run_here(config, view, handler)
}

/// Runs the event loop until the last window closes.
#[cfg(not(target_family = "wasm"))]
fn run_here<V, F>(config: WindowConfig, view: V, mut handler: F) -> Result<(), Error>
where
    V: View + 'static,
    F: FnMut(&mut V, Event<'_>, &mut Control) + 'static,
{
    if cfg!(debug_assertions) && std::env::var_os("RUVI_DEV_HEADLESS").is_some() {
        let size = (config.width as f32, config.height as f32);
        super::link::headless(&config, Engine::new(view, size, true), &mut handler);
        return Ok(());
    }
    #[cfg_attr(not(target_os = "android"), allow(unused_mut))]
    let mut event_loop = EventLoop::with_user_event();
    #[cfg(target_os = "android")]
    if let Some(app) = super::android::app() {
        use winit::platform::android::EventLoopBuilderExtAndroid;
        event_loop.with_android_app(app);
    }
    let event_loop = event_loop.build();
    let event_loop: EventLoop<Wake> = event_loop.map_err(Error::EventLoop)?;
    let proxy = event_loop.create_proxy();
    Bell::here().on_ring(move || {
        let _ = proxy.send_event(Wake::Look);
    });
    let proxy = event_loop.create_proxy();
    let link = Link::open(move || {
        let _ = proxy.send_event(Wake::Look);
    });
    let proxy = event_loop.create_proxy();
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut first = Shell::new(config, view, handler, Opened::default());
    first.link = link;
    let mut windows = Windows::new(vec![Box::new(first)], proxy);
    event_loop.run_app(&mut windows).map_err(Error::EventLoop)?;
    windows.error.map_or(Ok(()), Err)
}

#[cfg(target_family = "wasm")]
thread_local! {
    /// To the page's event loop, once it runs.
    static PROXY: std::cell::OnceCell<Proxy> = const { std::cell::OnceCell::new() };
}

/// Starts the page's one event loop with the window `first`, or tells the one
/// that runs to open the windows that were asked for. Returns at once: the
/// browser calls it from now on, and it never ends.
#[cfg(target_family = "wasm")]
pub(crate) fn serve(first: Option<Box<dyn Win>>) -> Result<(), Error> {
    use winit::platform::web::EventLoopExtWebSys;
    if let Some(proxy) = PROXY.with(|p| p.get().cloned()) {
        if first.is_some() {
            return Err(Error::EventLoop(
                winit::error::EventLoopError::RecreationAttempt,
            ));
        }
        let _ = proxy.send_event(Wake::Look);
        return Ok(());
    }
    std::panic::set_hook(Box::new(|p| crate::web::log(&p.to_string())));
    let event_loop: EventLoop<Wake> = EventLoop::with_user_event()
        .build()
        .map_err(Error::EventLoop)?;
    let proxy = event_loop.create_proxy();
    let bell = proxy.clone();
    Bell::here().on_ring(move || {
        let _ = bell.send_event(Wake::Look);
    });
    PROXY.with(|p| p.set(proxy.clone())).ok();
    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.spawn_app(Windows::new(first.into_iter().collect(), proxy));
    Ok(())
}

/// Has the page's event loop look at everything, if it runs.
#[cfg(target_family = "wasm")]
pub(crate) fn wake() {
    if let Some(proxy) = PROXY.with(|p| p.get().cloned()) {
        let _ = proxy.send_event(Wake::Look);
    }
}

fn reduced_motion() -> bool {
    #[cfg(target_family = "wasm")]
    return crate::web::reduced_motion();
    #[cfg(not(target_family = "wasm"))]
    std::env::var_os("RUVI_REDUCED_MOTION").is_some_and(|v| v != "0")
}

/// A window for [`crate::open_window`], not open yet. `ui` is its `(V, A)`.
pub(crate) fn shell<V, A>(config: WindowConfig, ui: Box<dyn Any>, handle: Opened) -> Box<dyn Win>
where
    V: View + 'static,
    A: super::App<V> + 'static,
{
    let (view, mut app) = *ui.downcast::<(V, A)>().expect("the window's own");
    let handler = move |ui: &mut V, event: Event<'_>, ctl: &mut Control| {
        super::handle(&mut app, ui, event, ctl)
    };
    Box::new(Shell::new(config, view, handler, handle))
}

/// One of the app's windows, whatever its UI.
pub(crate) trait Win {
    fn id(&self) -> Option<WindowId>;
    /// Where in the page it goes, before it opens.
    #[cfg(target_family = "wasm")]
    fn draw_on(&mut self, canvas: Option<web_sys::HtmlCanvasElement>);
    /// Opens it, if it isn't yet.
    fn open(&mut self, event_loop: &ActiveEventLoop, proxy: &Proxy) -> Result<(), Error>;
    fn event(&mut self, event: WindowEvent);
    /// The system takes the window away for now: the app is in the background.
    fn pause(&mut self);
    /// A screen reader started, or wants something done.
    fn reader(&mut self, event: reader::Event);
    /// Background work has something, if it `rung`, or `ruvi dev` does.
    fn look(&mut self, rung: bool);
    /// Does what is due, and says when to do so again.
    fn due(&mut self) -> Option<Instant>;
    /// How it ended, if it did.
    fn end(&mut self) -> Option<End>;
}

/// Why a window is closed.
pub(crate) enum End {
    /// Only this one.
    Closed,
    /// The app ends.
    Exit,
    Failed(Error),
}

type Proxy = EventLoopProxy<Wake>;

/// All windows of the app: gives each event to the one it is for.
struct Windows {
    all: Vec<Box<dyn Win>>,
    proxy: Proxy,
    error: Option<Error>,
    /// Whether the system says when it turns dark or light.
    #[cfg(all(target_os = "linux", feature = "system-theme"))]
    follows: bool,
}

impl Windows {
    fn new(all: Vec<Box<dyn Win>>, proxy: Proxy) -> Self {
        Self {
            all,
            proxy,
            error: None,
            #[cfg(all(target_os = "linux", feature = "system-theme"))]
            follows: false,
        }
    }

    /// Asks the desktop for its mode once an app wants to have it. Elsewhere
    /// winit tells.
    fn follow_system(&mut self) {
        #[cfg(all(target_os = "linux", feature = "system-theme"))]
        if crate::theme::mode() == Mode::Auto && !std::mem::replace(&mut self.follows, true) {
            let proxy = self.proxy.clone();
            let (tell, told) = std::sync::mpsc::channel();
            super::system::watch_theme(move |dark| {
                let _ = tell.send(dark);
                let _ = proxy.send_event(Wake::Theme(dark));
            });
            // Long enough for an answer, so the first frame has it.
            if let Ok(dark) = told.recv_timeout(Duration::from_millis(200)) {
                crate::theme::system(dark);
            }
        }
    }

    /// After every event: opens and closes windows as the stores asked.
    fn update(&mut self, event_loop: &ActiveEventLoop) {
        self.follow_system();
        // A new one can open another as it starts.
        for new in std::iter::from_fn(|| Some(crate::asks::take_windows())).take(8) {
            if new.is_empty() {
                break;
            }
            for n in new {
                let mut w = (n.shell)(n.config, n.ui, n.handle.clone());
                #[cfg(target_family = "wasm")]
                w.draw_on(n.canvas);
                match w.open(event_loop, &self.proxy) {
                    Ok(()) => self.all.push(w),
                    // The app goes on with those it has.
                    Err(e) => {
                        crate::util::say(&format!("can't open {:?}: {e}", n.config.title));
                        n.handle.gone();
                    }
                }
            }
        }
        let mut exit = false;
        self.all.retain_mut(|w| match w.end() {
            None => true,
            Some(end) => {
                exit |= !matches!(end, End::Closed);
                if let End::Failed(e) = end {
                    // Nobody waits for it there.
                    if cfg!(target_family = "wasm") {
                        crate::util::say(&e.to_string());
                    }
                    self.error.get_or_insert(e);
                }
                false
            }
        });
        // In a browser the page stays, and may open others.
        if (exit || self.all.is_empty()) && !cfg!(target_family = "wasm") {
            event_loop.exit();
        }
    }

    /// Gives something to the window `id`, if it is still there.
    fn with(&mut self, event_loop: &ActiveEventLoop, id: WindowId, f: impl FnOnce(&mut dyn Win)) {
        if let Some(w) = self.all.iter_mut().find(|w| w.id() == Some(id)) {
            f(&mut **w);
        }
        self.update(event_loop);
    }
}

impl ApplicationHandler<Wake> for Windows {
    fn user_event(&mut self, event_loop: &ActiveEventLoop, wake: Wake) {
        match wake {
            Wake::Reader(e) => {
                self.with(event_loop, e.window_id, |w| w.reader(e));
            }
            // Each window sees it before the loop waits again.
            #[cfg(all(target_os = "linux", feature = "system-theme"))]
            Wake::Theme(dark) => crate::theme::system(dark),
            Wake::Look => {
                let rung = Bell::here().take();
                self.all.iter_mut().for_each(|w| w.look(rung));
                self.update(event_loop);
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let next = self.all.iter_mut().filter_map(|w| w.due()).min();
        event_loop.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
        self.update(event_loop);
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // The GPU surfaces must go while the display connection is still open.
        self.all.clear();
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.follow_system();
        for w in &mut self.all {
            if let Err(e) = w.open(event_loop, &self.proxy) {
                self.error = Some(e);
                event_loop.exit();
                return;
            }
        }
        self.update(event_loop);
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.all.iter_mut().for_each(|w| w.pause());
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        self.with(event_loop, id, |w| w.event(event));
    }
}

/// The most pixels a side of the window's icon.
const ICON_SIZE: u32 = 256;

/// Which side or corner of a window that is `size` big `at` is on.
fn edge_at(at: (f32, f32), size: (f32, f32)) -> Option<ResizeDirection> {
    use ResizeDirection::*;
    const EDGE: f32 = 5.0;
    const CORNER: f32 = 12.0;
    if !(0.0..=size.0).contains(&at.0) || !(0.0..=size.1).contains(&at.1) {
        return None;
    }
    let near = |by: f32| {
        let side = |at: f32, size: f32| (at < by, at > size - by);
        (side(at.0, size.0), side(at.1, size.1))
    };
    let ((left, right), (top, bottom)) = near(EDGE);
    if !(left || right || top || bottom) {
        return None;
    }
    // Along a side, a corner begins earlier.
    Some(match near(CORNER) {
        ((true, _), (true, _)) => NorthWest,
        ((true, _), (_, true)) => SouthWest,
        ((_, true), (true, _)) => NorthEast,
        ((_, true), (_, true)) => SouthEast,
        _ if left => West,
        _ if right => East,
        _ if top => North,
        _ => South,
    })
}

fn icon(bytes: &[u8]) -> Option<Icon> {
    let p = crate::render::decode(bytes, ICON_SIZE)?;
    Icon::from_rgba(p.rgba, p.width, p.height).ok()
}

/// Sets the app id on Wayland and the class on X11: both keep it in the same
/// place.
#[cfg(target_os = "linux")]
fn named(attrs: WindowAttributes, app_id: &str) -> WindowAttributes {
    use winit::platform::wayland::WindowAttributesExtWayland;
    attrs.with_name(app_id, app_id)
}

#[cfg(not(target_os = "linux"))]
fn named(attrs: WindowAttributes, _: &str) -> WindowAttributes {
    attrs
}

/// What wakes the event loop besides the window.
pub(crate) enum Wake {
    /// Background work has something, or `ruvi dev` does.
    Look,
    /// The desktop turned dark, or light.
    #[cfg(all(target_os = "linux", feature = "system-theme"))]
    Theme(bool),
    Reader(reader::Event),
}

impl From<reader::Event> for Wake {
    fn from(e: reader::Event) -> Self {
        Self::Reader(e)
    }
}

struct Shell<V, F> {
    config: WindowConfig,
    engine: Engine<V>,
    handler: F,
    /// Open while the window is.
    renderer: Option<Renderer>,
    window: Weak<Window>,
    /// The window while the app is in the background, on Android.
    paused: Option<Arc<Window>>,
    /// How much of the window there is to draw on.
    room: Room,
    /// Until when the phone's keyboard may be on its way.
    keyboard: Option<Instant>,
    /// To the desktop's screen reader, if one runs.
    reader: Option<reader::Reader>,
    /// When it was last told what is on screen.
    told: Option<Instant>,
    /// How often the GPU was opened again since a frame was last shown.
    reopened: u32,
    clipboard: SystemClipboard,
    /// When the last frame was, while something moves.
    last_frame: Option<Instant>,
    /// Nobody can see it: the system says so, or it has no size, as Windows
    /// does with one that is minimized. No frames are drawn then.
    covered: bool,
    empty: bool,
    /// When to give back what the GPU used for the last frames.
    rest: Option<Instant>,
    tick: Option<Duration>,
    next_tick: Option<Instant>,
    /// The hand cursor is shown.
    icon: crate::CursorIcon,
    /// What the title bar was told to look like, if the app says.
    dressed: Option<Option<Theme>>,
    /// Where the caret is, while a text box takes text from an input method.
    typing: Option<[f32; 4]>,
    /// When an overlay closes by itself.
    wake: Option<Instant>,
    end: Option<End>,
    /// What whoever opened it holds.
    handle: Opened,
    /// To `ruvi dev`, if it started the app.
    link: Option<Link>,
    /// For `ruvi dev`: where the button went down, and the line of a test that
    /// clicks there.
    pressed: (f32, f32),
    pressed_test: String,
    /// A frame was asked for and hasn't come. In a browser, asking again puts
    /// it off: next to a window that moves, it would never come.
    #[cfg(target_family = "wasm")]
    asked: bool,
    /// The part of the page it is on; without one it covers the page.
    #[cfg(target_family = "wasm")]
    canvas: Option<web_sys::HtmlCanvasElement>,
}

impl<V, F> Drop for Shell<V, F> {
    fn drop(&mut self) {
        self.handle.gone();
        // It has the window's place in the desktop, so it goes before that.
        self.reader = None;
    }
}

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Shell<V, F> {
    fn new(config: WindowConfig, view: V, handler: F, handle: Opened) -> Self {
        let size = (config.width as f32, config.height as f32);
        Shell {
            engine: Engine::new(view, size, reduced_motion()),
            config,
            handler,
            renderer: None,
            window: Weak::new(),
            paused: None,
            room: Room::default(),
            keyboard: None,
            reader: None,
            told: None,
            reopened: 0,
            clipboard: SystemClipboard::default(),
            last_frame: None,
            covered: false,
            empty: false,
            rest: None,
            tick: None,
            next_tick: None,
            icon: Default::default(),
            dressed: None,
            typing: None,
            wake: None,
            end: None,
            handle,
            link: None,
            pressed: (0.0, 0.0),
            pressed_test: String::new(),
            #[cfg(target_family = "wasm")]
            asked: false,
            #[cfg(target_family = "wasm")]
            canvas: None,
        }
    }

    /// From now on it is this window's turn: dialogs open over it.
    fn here(&self) {
        crate::files::open_over(self.window.clone());
        self.engine.its_turn();
    }

    fn window(&self) -> Option<&Window> {
        self.renderer.as_ref().and_then(Renderer::window)
    }

    fn deliver(&mut self, event: Option<Event<'_>>) {
        let Some(event) = event else { return };
        let closing = matches!(event, Event::Close);
        let control = self.engine.deliver(event, &mut self.handler);
        if let Some(tick) = control.tick {
            self.tick = tick;
            self.next_tick = tick.map(|d| Instant::now() + d);
        }
        if control.exit {
            self.end = Some(End::Exit);
        } else if control.close || (closing && !control.stay) {
            self.end.get_or_insert(End::Closed);
        }
    }

    /// After every event: does what the stores asked for, asks for a frame
    /// and shows the right cursor, if the engine wants them changed.
    fn update_window(&mut self) {
        let asked = crate::controls::take();
        if asked.moved {
            self.engine.let_go();
        }
        if asked.close {
            self.deliver(Some(Event::Close));
        }
        if crate::asks::take_close() {
            self.end.get_or_insert(End::Closed);
        }
        if crate::asks::take_exit() {
            self.end = Some(End::Exit);
        }
        if let Some(text) = crate::asks::take_copy() {
            self.clipboard.set(text);
        }
        if let Some(r) = &mut self.renderer {
            for path in crate::asks::take_preloads() {
                r.preload_image(crate::ImageSrc::Path(path.into()));
            }
        }
        let hidden = self.hidden();
        if let Some(r) = self.renderer.as_mut().filter(|_| hidden) {
            // Only the layout keeps up, which timeouts and scrolling go by.
            self.engine.layout(r.fonts());
            r.skip();
        }
        let Some(w) = self.renderer.as_ref().and_then(Renderer::window) else {
            return;
        };
        #[cfg(target_family = "wasm")]
        let ask = !self.asked && !hidden;
        #[cfg(target_family = "wasm")]
        {
            self.asked |= self.engine.redraw && ask;
        }
        #[cfg(not(target_family = "wasm"))]
        let ask = !hidden;
        if self.engine.redraw && ask {
            w.request_redraw();
        }
        let dress = crate::theme::asked().map(|mode| match mode {
            // On Linux it is ruvi that asks the system.
            Mode::Auto if !cfg!(target_os = "linux") => None,
            _ if crate::theme::is_dark() => Some(Theme::Dark),
            _ => Some(Theme::Light),
        });
        if dress != self.dressed {
            self.dressed = dress;
            w.set_theme(dress.flatten());
            if let (Some(None), Some(theme)) = (dress, w.theme()) {
                crate::theme::system(theme == Theme::Dark);
            }
        }
        let caret = self.engine.caret();
        if caret.is_some() != self.typing.is_some() {
            w.set_ime_allowed(caret.is_some());
            self.keyboard = PHONE.then(|| Instant::now() + KEYBOARD_MOVES);
        }
        if let Some([x, y, width, height]) = caret.filter(|_| caret != self.typing) {
            let at = LogicalPosition::new(x, y);
            w.set_ime_cursor_area(at, LogicalSize::new(width, height));
        }
        self.typing = caret;
        let icon = self.edge().map_or(self.engine.icon, Into::into);
        if icon != self.icon {
            self.icon = icon;
            w.set_cursor(self.icon);
        }
    }

    /// The side or corner of a window without a frame that the pointer is on:
    /// from there it is resized. macOS does that itself.
    fn edge(&self) -> Option<ResizeDirection> {
        let c = &self.config;
        if !c.frameless || !c.resizable || PHONE {
            return None;
        }
        if cfg!(any(target_os = "macos", target_family = "wasm")) {
            return None;
        }
        let edge = edge_at(self.engine.cursor(), self.engine.size())?;
        let w = self.window()?;
        (!w.is_maximized() && w.fullscreen().is_none()).then_some(edge)
    }

    fn hidden(&self) -> bool {
        self.covered || self.empty
    }

    /// Whether it can be seen changed.
    fn seen(&mut self, was_hidden: bool) {
        if was_hidden != self.hidden() {
            // Animations go on where they were.
            self.last_frame = None;
            self.engine.redraw = true;
        }
    }

    fn draw(&mut self) -> Result<(), Error> {
        let hidden = self.hidden();
        let Some(r) = self.renderer.as_mut().filter(|_| !hidden) else {
            return Ok(());
        };
        let now = Instant::now();
        let dt = self
            .last_frame
            .map_or(0.0, |t| (now - t).as_secs_f32().min(MAX_STEP));
        // Slow motion.
        let dt = dt * self.link.as_ref().map_or(1.0, Link::speed);
        let moving = make_frame(&mut self.engine, r, &self.config, dt);
        let made = self.link.as_ref().map(|_| Instant::now());
        if r.render(&self.engine.frame)? {
            self.reopened = 0;
        } else if let Some(why) = r.fault() {
            self.last_frame = None;
            return self.reopen(why);
        }
        if let (Some(link), Some(made)) = (&mut self.link, made) {
            link.drew(Instant::now(), made - now, made.elapsed());
        }
        self.last_frame = moving.then_some(now);
        self.rest = (!moving).then(|| now + REST);
        if !moving || self.told.is_none_or(|t| now - t > TELL) {
            self.tell_reader();
        }
        Ok(())
    }

    /// Tells a screen reader what is on screen. Costs nothing without one.
    fn tell_reader(&mut self) {
        let (Some(reader), Some(r)) = (&mut self.reader, &mut self.renderer) else {
            return;
        };
        let scale = r.scale();
        reader.tell(|| {
            self.told = Some(Instant::now());
            self.engine.access_tree(self.config.title, scale, r.fonts())
        });
    }

    fn ask(&mut self, event: reader::Event) {
        match reader::wants(event) {
            reader::Wants::Tree => self.tell_reader(),
            reader::Wants::Action(ask) => {
                let Some(r) = &mut self.renderer else { return };
                let out = self.engine.access(&ask, r.fonts());
                self.deliver(out);
            }
            reader::Wants::Nothing => {}
        }
    }

    /// Opens the GPU again for the same window, after it was lost. The state
    /// is all in the engine, so the next frame shows what the last one did.
    fn reopen(&mut self, why: String) -> Result<(), Error> {
        let window = self.renderer.take().and_then(Renderer::into_window);
        let window = window.ok_or(Error::NoAdapter)?;
        let renderer = loop {
            if self.reopened >= REOPENS {
                return Err(Error::Lost(why));
            }
            // A browser can't wait.
            if self.reopened > 0 && !cfg!(target_family = "wasm") {
                std::thread::sleep(REOPEN_WAIT);
            }
            self.reopened += 1;
            if let Ok(r) = Renderer::new(window.clone()) {
                break r;
            }
        };
        self.show(renderer);
        window.request_redraw();
        Ok(())
    }

    /// Looks how much of the window is free, and lays out again if that
    /// changed.
    fn fit(&mut self) {
        let Some(r) = &mut self.renderer else { return };
        let Some(room) = r.window().map(Room::of).filter(|&n| n != self.room) else {
            return;
        };
        self.room = room;
        r.resize(room);
        let (width, height) = r.size();
        self.engine.resize(width, height);
        self.deliver(Some(Event::Resize { width, height }));
        self.update_window();
    }

    /// When to look for the phone's keyboard again.
    fn look_for_keyboard(&mut self, now: Instant) -> Option<Instant> {
        if !PHONE {
            return None;
        }
        let moving = self.keyboard.is_some_and(|until| now < until);
        if !moving && self.typing.is_none() {
            // Once more, to see where it ended.
            if self.keyboard.take().is_some() {
                self.fit();
            }
            return None;
        }
        self.fit();
        Some(now + if moving { LOOK_SOON } else { LOOK_LATER })
    }

    /// The back button or gesture of Android: closes what Escape closes. With
    /// nothing to close the app goes to the background, as others do.
    fn back(&mut self) {
        let Some(r) = &mut self.renderer else { return };
        let escape = Key::Named(NamedKey::Escape);
        let left = self
            .engine
            .key(&escape, None, r.fonts(), &mut self.clipboard);
        if left.is_some() {
            self.deliver(left);
            #[cfg(target_os = "android")]
            super::android::leave();
        }
    }

    /// Draws with `renderer` from now on.
    fn show(&mut self, mut renderer: Renderer) {
        renderer.set_meta(self.engine.meta());
        let (w, h) = renderer.size();
        self.room = renderer.room();
        self.engine.resize(w, h);
        self.renderer = Some(renderer);
    }

    fn start(&mut self, event_loop: &ActiveEventLoop, proxy: &Proxy) -> Result<(), Error> {
        let c = &self.config;
        let attrs = Window::default_attributes()
            .with_title(c.title)
            .with_inner_size(LogicalSize::new(c.width, c.height))
            .with_min_inner_size(LogicalSize::new(c.min_width.max(1), c.min_height.max(1)))
            .with_resizable(c.resizable)
            .with_decorations(!c.frameless)
            // Until a screen reader can see into it.
            .with_visible(false)
            .with_window_icon(c.icon.and_then(icon));
        let attrs = named(attrs, c.app_id);
        #[cfg(target_family = "wasm")]
        let attrs = crate::web::placed(attrs, self.canvas.clone());
        let window = Arc::new(event_loop.create_window(attrs).map_err(Error::Window)?);
        self.reader = Some(reader::Reader::new(event_loop, &window, proxy.clone()));
        window.set_visible(true);
        if let Some(theme) = window.theme() {
            crate::theme::system(theme == Theme::Dark);
        }
        self.window = Arc::downgrade(&window);
        self.here();
        self.show(Renderer::new(window)?);
        self.deliver(Some(Event::Start));
        if let Some(link) = &mut self.link {
            link.hello(&self.engine);
        }
        Ok(())
    }
}

/// For `ruvi dev`; none of it runs in an app that it didn't start.
impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Shell<V, F> {
    /// While an element is being picked, the pointer doesn't use the app.
    /// Returns whether `event` was for that.
    fn pick(&mut self, event: &WindowEvent) -> bool {
        let (Some(link), Some(r)) = (&mut self.link, &mut self.renderer) else {
            return false;
        };
        match event {
            WindowEvent::KeyboardInput { event, .. } => {
                let m = self.engine.modifiers;
                let c =
                    matches!(&event.logical_key, Key::Character(c) if c.eq_ignore_ascii_case("c"));
                let ours = c && m.control_key() && m.shift_key();
                if ours && event.state == ElementState::Pressed && !event.repeat {
                    link.toggle_picking(&mut self.engine);
                }
                ours
            }
            WindowEvent::CursorMoved { position, .. } if link.picking() => {
                let scale = r.scale();
                let at = (position.x as f32 / scale, position.y as f32 / scale);
                link.point(&mut self.engine, at, r.fonts());
                true
            }
            WindowEvent::MouseInput { state, .. } if link.picking() => {
                // On release, so the app doesn't see half a click.
                if *state == ElementState::Released {
                    link.pick(&mut self.engine, r.fonts());
                }
                true
            }
            _ => false,
        }
    }

    /// `ruvi dev` asked for a window this big.
    fn resize_to(&mut self, (w, h): (f32, f32)) {
        let Some(window) = self.window() else { return };
        // Narrower than the app allows, to see what breaks.
        window.set_min_inner_size(None::<LogicalSize<f32>>);
        if let Some(size) = window.request_inner_size(LogicalSize::new(w, h)) {
            self.input(WindowEvent::Resized(size)); // no event comes then
        }
    }

    /// What `event` is, for the log, and the line of a test that does it.
    /// With a `~` if it is only worth a line when it changes something.
    fn name_of(&mut self, event: &WindowEvent) -> (String, String) {
        let Some(r) = &mut self.renderer else {
            return Default::default();
        };
        let mut test = String::new();
        let what = match event {
            WindowEvent::MouseInput { state, button, .. } if *state == ElementState::Pressed => {
                self.pressed = self.engine.cursor();
                // Before the click changes the page. A right click acts now.
                self.pressed_test = match button {
                    MouseButton::Right => self.engine.click_in_a_test(self.pressed, "right_click"),
                    _ => self.engine.click_in_a_test(self.pressed, "click"),
                };
                "~pointer".into()
            }
            WindowEvent::MouseInput { state, button, .. } if *state == ElementState::Released => {
                let on = self.engine.described(self.engine.cursor(), r.fonts());
                let (from, to) = (self.pressed, self.engine.cursor());
                test = std::mem::take(&mut self.pressed_test);
                if (from.0 - to.0).hypot(from.1 - to.1) > 4.0 && *button == MouseButton::Left {
                    let point = |p: (f32, f32)| format!("({:.1}, {:.1})", p.0, p.1);
                    test = format!("s.drag_at({}, {});", point(from), point(to));
                    return (format!("drag {on}"), test);
                }
                match button {
                    MouseButton::Right => format!("right click {on}"),
                    _ => format!("click {on}"),
                }
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let m = self.engine.modifiers;
                let held = [
                    (m.control_key(), "Ctrl+"),
                    (m.alt_key(), "Alt+"),
                    (m.shift_key(), "Shift+"),
                ];
                let held: String = held.iter().filter(|h| h.0).map(|h| h.1).collect();
                let state = [
                    (m.control_key(), "CONTROL"),
                    (m.alt_key(), "ALT"),
                    (m.shift_key(), "SHIFT"),
                ];
                let state = state.iter().filter(|h| h.0);
                let state: Vec<String> =
                    state.map(|h| format!("ModifiersState::{}", h.1)).collect();
                // The keys held for others come as keys, too.
                let held_key = |n: &NamedKey| {
                    use NamedKey::{Alt, AltGraph, Control, Shift, Super};
                    matches!(n, Alt | AltGraph | Control | Shift | Super)
                };
                test = match &event.logical_key {
                    Key::Named(n) if held_key(n) => String::new(),
                    Key::Character(c) if !m.control_key() && !m.alt_key() => {
                        format!("s.type_text({:?});", c.as_str())
                    }
                    Key::Named(key) if state.is_empty() => match key {
                        NamedKey::Space => "s.type_text(\" \");".into(),
                        key => format!("s.press(NamedKey::{key:?});"),
                    },
                    Key::Character(c) => format!(
                        "s.press_with({}, Key::Character({:?}.into()));",
                        state.join(" | "),
                        c.as_str()
                    ),
                    Key::Named(n) => format!(
                        "s.press_with({}, Key::Named(NamedKey::{n:?}));",
                        state.join(" | ")
                    ),
                    _ => String::new(),
                };
                match &event.logical_key {
                    Key::Character(c) => format!("key {held}{c}"),
                    Key::Named(n) => format!("key {held}{n:?}"),
                    _ => "~key".into(),
                }
            }
            WindowEvent::Resized(_) => {
                let (w, h) = self.engine.size();
                test = format!("s.resize({w:.1}, {h:.1});");
                format!("resize {w} x {h}")
            }
            _ => "~pointer".into(),
        };
        (what, test)
    }

    /// Runs `f` and logs it as `what`.
    fn logged(
        &mut self,
        what: impl FnOnce(&mut Self) -> (String, String),
        f: impl FnOnce(&mut Self),
    ) {
        if self.link.is_none() {
            return f(self);
        }
        let (what, test) = what(self);
        if let Some(link) = self.link.as_mut().filter(|_| !what.starts_with('~')) {
            link.catch_up(&self.engine);
        }
        let began = Instant::now();
        f(self);
        let took = began.elapsed();
        if let Some(link) = &mut self.link {
            link.changed(&self.engine, &what, &test, took);
        }
    }
}

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Win for Shell<V, F> {
    fn id(&self) -> Option<WindowId> {
        self.window().map(Window::id)
    }

    #[cfg(target_family = "wasm")]
    fn draw_on(&mut self, canvas: Option<web_sys::HtmlCanvasElement>) {
        self.canvas = canvas;
    }

    fn open(&mut self, event_loop: &ActiveEventLoop, proxy: &Proxy) -> Result<(), Error> {
        if let Some(window) = self.paused.take() {
            // The state is as it was, so the next frame shows that.
            self.show(Renderer::new(window)?);
            self.engine.redraw = true;
            self.update_window();
        } else if self.renderer.is_none() {
            self.start(event_loop, proxy)?;
            self.update_window();
        }
        Ok(())
    }

    fn pause(&mut self) {
        // Elsewhere the surface stays, and winit says so once, at the start.
        if cfg!(target_os = "android") {
            self.last_frame = None;
            self.typing = None;
            self.paused = self.renderer.take().and_then(Renderer::into_window);
        }
    }

    fn event(&mut self, event: WindowEvent) {
        self.here();
        let window = self.renderer.as_ref().and_then(Renderer::window);
        if let (Some(reader), Some(w)) = (&mut self.reader, window) {
            reader.window_event(w, &event);
        }
        if self.pick(&event) {
            self.update_window();
        } else if matches!(event, WindowEvent::RedrawRequested) {
            self.input(event);
        } else {
            let what = self.link.is_some().then(|| self.name_of(&event));
            self.logged(|_| what.unwrap_or_default(), |s| s.input(event));
        }
    }

    fn reader(&mut self, event: reader::Event) {
        self.here();
        self.logged(
            |_| ("screen reader".into(), String::new()),
            |s| s.ask(event),
        );
        self.update_window();
    }

    fn look(&mut self, rung: bool) {
        self.here();
        if rung {
            self.logged(
                |_| ("background".into(), String::new()),
                |s| s.engine.background(),
            );
        }
        if self.renderer.as_mut().is_some_and(Renderer::collect_images) {
            self.engine.redraw = true;
        }
        let mut size = None;
        if let (Some(link), Some(r)) = (&mut self.link, &mut self.renderer) {
            link.answer(&mut self.engine, r.fonts());
            size = link.take_size();
        }
        if let Some(size) = size {
            self.resize_to(size);
        }
        self.update_window();
    }

    fn due(&mut self) -> Option<Instant> {
        self.here();
        let now = Instant::now();
        // Another window may have changed it.
        self.engine.retheme();
        self.wake = self.engine.timers(now);
        if self.engine.redraw {
            self.update_window();
        }
        let frozen = self.link.as_ref().is_some_and(Link::frozen);
        if frozen {
            // Time goes on from here once it isn't.
            self.next_tick = self.tick.map(|every| now + every);
        }
        if self.next_tick.is_some_and(|next| now >= next) {
            if let Some(every) = self.tick {
                self.next_tick = Some(now + every);
            }
            self.logged(
                |_| ("~timer".into(), String::new()),
                |s| s.deliver(Some(Event::Tick)),
            );
            self.update_window();
        }
        let mut look = None;
        if let (Some(link), Some(r)) = (&mut self.link, &mut self.renderer) {
            look = link.look(&mut self.engine, r.fonts(), now);
        }
        if self.engine.redraw {
            self.update_window();
        }
        if self.rest.is_some_and(|at| at <= now) {
            self.rest = None;
            if let Some(r) = &self.renderer {
                r.rest();
            }
        }
        let keyboard = self.look_for_keyboard(now);
        let tick = self.next_tick.filter(|_| !frozen);
        let all = [tick, self.wake, look, keyboard, self.rest];
        all.into_iter().flatten().min()
    }

    fn end(&mut self) -> Option<End> {
        if self.handle.take_focus() {
            if let Some(w) = self.window() {
                w.set_minimized(false);
                w.focus_window();
            }
        }
        if self.handle.closing() {
            self.end.get_or_insert(End::Closed);
        }
        self.end.take()
    }
}

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Shell<V, F> {
    fn input(&mut self, event: WindowEvent) {
        if let WindowEvent::MouseInput {
            state: ElementState::Pressed,
            button: MouseButton::Left,
            ..
        } = event
        {
            let to = self.edge();
            if to.is_some_and(|to| {
                self.window()
                    .is_some_and(|w| w.drag_resize_window(to).is_ok())
            }) {
                return;
            }
        }
        let Some(r) = &mut self.renderer else { return };
        let engine = &mut self.engine;
        let event = match event {
            WindowEvent::CloseRequested => Some(Event::Close),
            WindowEvent::Occluded(covered) => {
                let was = self.hidden();
                self.covered = covered;
                self.seen(was);
                None
            }
            WindowEvent::Resized(size) => {
                let was = self.covered || self.empty;
                self.empty = size.width == 0 || size.height == 0;
                if was != (self.covered || self.empty) {
                    self.last_frame = None;
                }
                let room = Room::new((size.width, size.height), [0; 4]);
                self.room = match PHONE {
                    true => r.window().map_or(room, Room::of),
                    false => room,
                };
                r.resize(self.room);
                let (width, height) = r.size();
                engine.resize(width, height);
                Some(Event::Resize { width, height })
            }
            WindowEvent::ThemeChanged(theme) => {
                // While the app has a mode of its own, this only says that.
                if crate::theme::mode() == Mode::Auto {
                    crate::theme::system(theme == Theme::Dark);
                }
                None
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                let (width, height) = r.size();
                engine.resize(width, height);
                None
            }
            WindowEvent::RedrawRequested => {
                #[cfg(target_family = "wasm")]
                {
                    self.asked = false;
                }
                if let Err(e) = self.draw() {
                    self.end = Some(End::Failed(e));
                    return;
                }
                self.engine.hover_after_frame()
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (dx, dy) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (-x * WHEEL_LINE, -y * WHEEL_LINE),
                    MouseScrollDelta::PixelDelta(p) => {
                        (-(p.x as f32) / r.scale(), -(p.y as f32) / r.scale())
                    }
                };
                // Shift turns a plain wheel sideways.
                let (dx, dy) = match engine.modifiers.shift_key() && dx == 0.0 {
                    true => (dy, 0.0),
                    false => (dx, dy),
                };
                let mut used = dx != 0.0 && engine.wheel_sideways(dx);
                if dy != 0.0 {
                    used |= engine.wheel(dy);
                }
                #[cfg(target_family = "wasm")]
                crate::web::wheel_was(used);
                let _ = used;
                None
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = r.scale();
                let at = (position.x as f32 / scale, position.y as f32 / scale);
                engine.pointer_moved(at, Instant::now(), r.fonts())
            }
            WindowEvent::Touch(t) => {
                let phase = match t.phase {
                    TouchPhase::Started => Phase::Down,
                    TouchPhase::Moved => Phase::Moved,
                    TouchPhase::Ended => Phase::Up,
                    TouchPhase::Cancelled => Phase::Lost,
                };
                let [left, top, ..] = self.room.covered.map(|v| v as f32);
                let scale = r.scale();
                let at = (
                    (t.location.x as f32 - left) / scale,
                    (t.location.y as f32 - top) / scale,
                );
                let out = engine.touch(phase, t.id, at, Instant::now(), r.fonts());
                // A tap in the field brings back a keyboard that was closed.
                if PHONE && matches!(out, Some(Event::Click { .. })) && self.typing.is_some() {
                    if let Some(w) = r.window() {
                        w.set_ime_allowed(true);
                        self.keyboard = Some(Instant::now() + KEYBOARD_MOVES);
                    }
                }
                out
            }
            WindowEvent::CursorLeft { .. } => engine.pointer_left(),
            // They come one by one; `Engine::timers` takes them together.
            WindowEvent::DroppedFile(path) => {
                engine.file_dropped(path);
                None
            }
            WindowEvent::HoveredFile(_) => {
                engine.files_held(true);
                None
            }
            WindowEvent::HoveredFileCancelled => {
                engine.files_held(false);
                None
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                ElementState::Pressed => {
                    engine.pointer_pressed(Instant::now(), r.fonts());
                    None
                }
                ElementState::Released => engine.pointer_released(Instant::now()),
            },
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => {
                engine.context_pressed();
                None
            }
            WindowEvent::Ime(Ime::Commit(text)) => {
                engine.ime_commit(&text);
                None
            }
            WindowEvent::Ime(Ime::Preedit(text, _)) => {
                engine.ime_preedit(&text);
                None
            }
            // It was switched off while composing.
            WindowEvent::Ime(Ime::Disabled) => {
                engine.ime_preedit("");
                None
            }
            WindowEvent::ModifiersChanged(m) => {
                engine.modifiers = shortcuts(m.state());
                None
            }
            // winit doesn't say on Android which of these are down.
            WindowEvent::KeyboardInput { event, .. }
                if cfg!(target_os = "android") && modifier(&event.logical_key).is_some() =>
            {
                let key = modifier(&event.logical_key).unwrap_or_default();
                engine
                    .modifiers
                    .set(key, event.state == ElementState::Pressed);
                None
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.logical_key == Key::Named(NamedKey::BrowserBack)
                    && cfg!(target_os = "android") =>
            {
                if event.state == ElementState::Pressed {
                    self.back();
                }
                None
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let text = event.text.as_deref();
                let out = engine.key(&event.logical_key, text, r.fonts(), &mut self.clipboard);
                self.deliver(out);
                None
            }
            _ => return,
        };
        self.deliver(event);
        self.update_window();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_without_a_frame_has_edges() {
        use ResizeDirection::*;
        let size = (400.0, 300.0);
        for (at, want) in [
            ((200.0, 150.0), None),
            ((8.0, 8.0), None),
            ((2.0, 150.0), Some(West)),
            ((399.0, 150.0), Some(East)),
            ((200.0, 0.0), Some(North)),
            ((200.0, 300.0), Some(South)),
            ((2.0, 10.0), Some(NorthWest)),
            ((390.0, 1.0), Some(NorthEast)),
            ((10.0, 298.0), Some(SouthWest)),
            ((398.0, 291.0), Some(SouthEast)),
            // It left the window.
            ((-1.0, 150.0), None),
            ((200.0, 301.0), None),
        ] {
            assert_eq!(edge_at(at, size), want, "{at:?}");
        }
    }
}
