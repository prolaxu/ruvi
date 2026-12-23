//! The real window: turns `winit` events into calls on the [`Engine`] and
//! draws its frames. Nothing is decided here, so it stays small: this is the
//! part tests can't run.

use super::link::Link;
use super::snapshot::{make_frame, pair, Snapshot};
use super::{Control, Event, View, WindowConfig};
use crate::background::Bell;
use crate::engine::{Clipboard, Engine};
use crate::render::Renderer;
use crate::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::keyboard::{Key, NamedKey};
use winit::window::{CursorIcon, Icon, Window, WindowAttributes, WindowId};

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

pub(super) fn run<V, F>(mut config: WindowConfig, view: V, mut handler: F) -> Result<(), Error>
where
    V: View + 'static,
    F: FnMut(&mut V, Event<'_>, &mut Control) + 'static,
{
    crate::render::select_vulkan_drivers();
    let size = std::env::var("RUI_WINDOW_SIZE").ok();
    if let Some((w, h)) = size.and_then(|v| pair(&v, 'x')) {
        (config.width, config.height) = (w, h);
    }
    let reduced = std::env::var_os("RUI_REDUCED_MOTION").is_some_and(|v| v != "0");
    let size = (config.width as f32, config.height as f32);
    if let Some(snapshot) = Snapshot::from_env() {
        return snapshot.take(&config, Engine::new(view, size, reduced), &mut handler);
    }
    if let Some(frames) = super::bench::frames() {
        let engine = Engine::new(view, size, reduced);
        return super::bench::run(frames, &config, engine, &mut handler);
    }
    if cfg!(debug_assertions) && std::env::var_os("RUI_DEV_HEADLESS").is_some() {
        super::link::headless(Engine::new(view, size, true), &mut handler);
        return Ok(());
    }
    let event_loop = EventLoop::with_user_event().build();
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
    let mut shell = Shell {
        engine: Engine::new(view, size, reduced),
        config,
        handler,
        renderer: None,
        reader: None,
        proxy,
        told: None,
        reopened: 0,
        clipboard: SystemClipboard(None),
        last_frame: None,
        tick: None,
        next_tick: None,
        pointer: false,
        typing: None,
        wake: None,
        error: None,
        link,
        pressed: (0.0, 0.0),
        pressed_test: String::new(),
    };
    event_loop.run_app(&mut shell).map_err(Error::EventLoop)?;
    shell.error.map_or(Ok(()), Err)
}

/// The most pixels a side of the window's icon.
const ICON_SIZE: u32 = 256;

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

/// The desktop's clipboard, opened when first used.
struct SystemClipboard(Option<arboard::Clipboard>);

impl SystemClipboard {
    fn open(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.0.is_none() {
            self.0 = arboard::Clipboard::new().ok();
        }
        self.0.as_mut()
    }
}

impl Clipboard for SystemClipboard {
    fn get(&mut self) -> Option<String> {
        self.open()?.get_text().ok()
    }

    fn set(&mut self, text: String) {
        if let Some(c) = self.open() {
            let _ = c.set_text(text);
        }
    }
}

/// What wakes the event loop besides the window.
enum Wake {
    /// Background work has something, or `rui-dev` does.
    Look,
    Reader(accesskit_winit::Event),
}

impl From<accesskit_winit::Event> for Wake {
    fn from(e: accesskit_winit::Event) -> Self {
        Self::Reader(e)
    }
}

struct Shell<V, F> {
    config: WindowConfig,
    engine: Engine<V>,
    handler: F,
    /// Open while the window is.
    renderer: Option<Renderer>,
    /// To the desktop's screen reader, if one runs.
    reader: Option<accesskit_winit::Adapter>,
    proxy: EventLoopProxy<Wake>,
    /// When it was last told what is on screen.
    told: Option<Instant>,
    /// How often the GPU was opened again since a frame was last shown.
    reopened: u32,
    clipboard: SystemClipboard,
    /// When the last frame was, while something moves.
    last_frame: Option<Instant>,
    tick: Option<Duration>,
    next_tick: Option<Instant>,
    /// The hand cursor is shown.
    pointer: bool,
    /// Where the caret is, while a text box takes text from an input method.
    typing: Option<[f32; 4]>,
    /// When an overlay closes by itself.
    wake: Option<Instant>,
    error: Option<Error>,
    /// To `rui-dev`, if it started the app.
    link: Option<Link>,
    /// For `rui-dev`: where the button went down, and the line of a test that
    /// clicks there.
    pressed: (f32, f32),
    pressed_test: String,
}

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Shell<V, F> {
    fn deliver(&mut self, event_loop: &ActiveEventLoop, event: Option<Event<'_>>) {
        let Some(event) = event else { return };
        let closing = matches!(event, Event::Close);
        let control = self.engine.deliver(event, &mut self.handler);
        if let Some(tick) = control.tick {
            self.tick = tick;
            self.next_tick = tick.map(|d| Instant::now() + d);
        }
        if control.exit || (closing && !control.stay) {
            event_loop.exit();
        }
    }

    /// After every event: does what the stores asked for, asks for a frame
    /// and shows the right cursor, if the engine wants them changed.
    fn update_window(&mut self, event_loop: &ActiveEventLoop) {
        if crate::asks::take_exit() {
            event_loop.exit();
        }
        if let Some(text) = crate::asks::take_copy() {
            self.clipboard.set(text);
        }
        let Some(w) = self.renderer.as_ref().and_then(Renderer::window) else {
            return;
        };
        if self.engine.redraw {
            w.request_redraw();
        }
        let caret = self.engine.caret();
        if caret.is_some() != self.typing.is_some() {
            w.set_ime_allowed(caret.is_some());
        }
        if let Some([x, y, width, height]) = caret.filter(|_| caret != self.typing) {
            let at = LogicalPosition::new(x, y);
            w.set_ime_cursor_area(at, LogicalSize::new(width, height));
        }
        self.typing = caret;
        if self.engine.pointer != self.pointer {
            self.pointer = self.engine.pointer;
            w.set_cursor(if self.pointer {
                CursorIcon::Pointer
            } else {
                CursorIcon::Default
            });
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: Error) {
        self.error = Some(error);
        event_loop.exit();
    }

    fn draw(&mut self) -> Result<(), Error> {
        let Some(r) = &mut self.renderer else {
            return Ok(());
        };
        let now = Instant::now();
        let dt = self
            .last_frame
            .map_or(0.0, |t| (now - t).as_secs_f32().min(MAX_STEP));
        let moving = make_frame(&mut self.engine, r, dt);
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
        reader.update_if_active(|| {
            self.told = Some(Instant::now());
            self.engine.access_tree(self.config.title, scale, r.fonts())
        });
    }

    /// A screen reader started, or wants something done.
    fn ask(&mut self, event_loop: &ActiveEventLoop, event: accesskit_winit::WindowEvent) {
        match event {
            accesskit_winit::WindowEvent::InitialTreeRequested => self.tell_reader(),
            accesskit_winit::WindowEvent::ActionRequested(ask) => {
                let Some(r) = &mut self.renderer else { return };
                let out = self.engine.access(&ask, r.fonts());
                self.deliver(event_loop, out);
            }
            accesskit_winit::WindowEvent::AccessibilityDeactivated => {}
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
            if self.reopened > 0 {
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

    /// Draws with `renderer` from now on.
    fn show(&mut self, mut renderer: Renderer) {
        renderer.set_background(self.config.background);
        renderer.set_meta(self.engine.meta());
        let (w, h) = renderer.size();
        self.engine.resize(w, h);
        self.renderer = Some(renderer);
    }

    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<(), Error> {
        let c = &self.config;
        let attrs = Window::default_attributes()
            .with_title(c.title)
            .with_inner_size(LogicalSize::new(c.width, c.height))
            .with_min_inner_size(LogicalSize::new(c.min_width.max(1), c.min_height.max(1)))
            .with_resizable(c.resizable)
            // Until a screen reader can see into it.
            .with_visible(false)
            .with_window_icon(c.icon.and_then(icon));
        let attrs = named(attrs, c.app_id);
        let window = Arc::new(event_loop.create_window(attrs).map_err(Error::Window)?);
        self.reader = Some(accesskit_winit::Adapter::with_event_loop_proxy(
            event_loop,
            &window,
            self.proxy.clone(),
        ));
        window.set_visible(true);
        crate::files::open_over(&window);
        self.show(Renderer::new(window)?);
        self.deliver(event_loop, Some(Event::Start));
        if let Some(link) = &mut self.link {
            link.hello(&self.engine);
        }
        Ok(())
    }
}

/// For `rui-dev`; none of it runs in an app that it didn't start.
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

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> ApplicationHandler<Wake> for Shell<V, F> {
    fn user_event(&mut self, event_loop: &ActiveEventLoop, wake: Wake) {
        if let Wake::Reader(e) = wake {
            self.logged(
                |_| ("screen reader".into(), String::new()),
                |s| s.ask(event_loop, e.window_event),
            );
            self.update_window(event_loop);
            return;
        }
        if Bell::here().take() {
            self.logged(
                |_| ("background".into(), String::new()),
                |s| s.engine.background(),
            );
        }
        if self.renderer.as_mut().is_some_and(Renderer::collect_images) {
            self.engine.redraw = true;
        }
        if let (Some(link), Some(r)) = (&mut self.link, &mut self.renderer) {
            link.answer(&mut self.engine, r.fonts());
        }
        self.update_window(event_loop);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        self.wake = self.engine.timers(now);
        if self.engine.redraw {
            self.update_window(event_loop);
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
                |s| s.deliver(event_loop, Some(Event::Tick)),
            );
            self.update_window(event_loop);
        }
        let mut look = None;
        if let (Some(link), Some(r)) = (&mut self.link, &mut self.renderer) {
            look = link.look(&mut self.engine, r.fonts(), now);
        }
        let next = self
            .next_tick
            .filter(|_| !frozen)
            .into_iter()
            .chain(self.wake)
            .chain(look)
            .min();
        event_loop.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // The GPU surface must go while the display connection is still open.
        self.reader = None;
        self.renderer = None;
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_none() {
            if let Err(e) = self.open(event_loop) {
                self.fail(event_loop, e);
            }
            self.update_window(event_loop);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let window = self.renderer.as_ref().and_then(Renderer::window);
        if let (Some(reader), Some(w)) = (&mut self.reader, window) {
            reader.process_event(w, &event);
        }
        if self.pick(&event) {
            self.update_window(event_loop);
        } else if matches!(event, WindowEvent::RedrawRequested) {
            self.input(event_loop, event);
        } else {
            let what = self.link.is_some().then(|| self.name_of(&event));
            self.logged(|_| what.unwrap_or_default(), |s| s.input(event_loop, event));
        }
    }
}

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Shell<V, F> {
    fn input(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) {
        let Some(r) = &mut self.renderer else { return };
        let engine = &mut self.engine;
        let event = match event {
            WindowEvent::CloseRequested => Some(Event::Close),
            WindowEvent::Resized(size) => {
                r.resize(size.width, size.height);
                let (width, height) = r.size();
                engine.resize(width, height);
                Some(Event::Resize { width, height })
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                let (width, height) = r.size();
                engine.resize(width, height);
                None
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.draw() {
                    self.fail(event_loop, e);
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
                engine.wheel_sideways(dx);
                if dy != 0.0 {
                    engine.wheel(dy);
                }
                None
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = r.scale();
                let at = (position.x as f32 / scale, position.y as f32 / scale);
                engine.pointer_moved(at, r.fonts())
            }
            WindowEvent::CursorLeft { .. } => engine.pointer_left(),
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                ElementState::Pressed => {
                    engine.pointer_pressed(Instant::now(), r.fonts());
                    None
                }
                ElementState::Released => engine.pointer_released(),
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
            WindowEvent::ModifiersChanged(m) => {
                engine.modifiers = m.state();
                None
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                let text = event.text.as_deref();
                let out = engine.key(&event.logical_key, text, r.fonts(), &mut self.clipboard);
                self.deliver(event_loop, out);
                None
            }
            _ => return,
        };
        self.deliver(event_loop, event);
        self.update_window(event_loop);
    }
}
