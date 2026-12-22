//! The real window: turns `winit` events into calls on the [`Engine`] and
//! draws its frames. Nothing is decided here, so it stays small: this is the
//! part tests can't run.

use super::snapshot::Snapshot;
use super::{Control, Event, View, WindowConfig};
use crate::engine::{Clipboard, Engine};
use crate::render::Renderer;
use crate::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{CursorIcon, Window, WindowId};

/// Pixels one notch of a wheel scrolls.
const WHEEL_LINE: f32 = 60.0;
/// The longest step an animation takes, after a stall.
const MAX_STEP: f32 = 1.0 / 20.0;

pub(super) fn run<V, F>(config: WindowConfig, view: V, handler: F) -> Result<(), Error>
where
    V: View + 'static,
    F: FnMut(&mut V, Event<'_>, &mut Control) + 'static,
{
    crate::render::select_vulkan_drivers();
    let event_loop = EventLoop::new().map_err(Error::EventLoop)?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let reduced = std::env::var_os("RUI_REDUCED_MOTION").is_some_and(|v| v != "0");
    let size = (config.width as f32, config.height as f32);
    let mut shell = Shell {
        engine: Engine::new(view, size, reduced),
        config,
        handler,
        renderer: None,
        clipboard: SystemClipboard(None),
        last_frame: None,
        tick: None,
        next_tick: None,
        pointer: false,
        typing: None,
        wake: None,
        error: None,
    };
    event_loop.run_app(&mut shell).map_err(Error::EventLoop)?;
    shell.error.map_or(Ok(()), Err)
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

struct Shell<V, F> {
    config: WindowConfig,
    engine: Engine<V>,
    handler: F,
    /// Open while the window is.
    renderer: Option<Renderer>,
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
}

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Shell<V, F> {
    fn deliver(&mut self, event_loop: &ActiveEventLoop, event: Option<Event<'_>>) {
        let Some(event) = event else { return };
        let control = self.engine.deliver(event, &mut self.handler);
        if let Some(tick) = control.tick {
            self.tick = tick;
            self.next_tick = tick.map(|d| Instant::now() + d);
        }
        if control.exit {
            event_loop.exit();
        }
    }

    /// After every event: asks for a frame and shows the right cursor, if
    /// the engine wants them changed.
    fn update_window(&mut self) {
        let Some(r) = &self.renderer else { return };
        if self.engine.redraw {
            r.window().request_redraw();
        }
        let caret = self.engine.caret();
        if caret.is_some() != self.typing.is_some() {
            r.window().set_ime_allowed(caret.is_some());
        }
        if let Some([x, y, w, h]) = caret.filter(|_| caret != self.typing) {
            let at = LogicalPosition::new(x, y);
            r.window().set_ime_cursor_area(at, LogicalSize::new(w, h));
        }
        self.typing = caret;
        if self.engine.pointer != self.pointer {
            self.pointer = self.engine.pointer;
            r.window().set_cursor(if self.pointer {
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

    /// Makes a frame `dt` seconds after the last one and hands the renderer
    /// its pictures. Returns true while something is moving.
    fn make_frame(engine: &mut Engine<V>, r: &mut Renderer, dt: f32) -> bool {
        let moving = engine.frame(dt, r.fonts());
        r.begin_images();
        engine.images(|index, src, fit| r.show_image(index, src, fit));
        moving
    }

    fn draw(&mut self) -> Result<(), Error> {
        let Some(r) = &mut self.renderer else {
            return Ok(());
        };
        let now = Instant::now();
        let dt = self
            .last_frame
            .map_or(0.0, |t| (now - t).as_secs_f32().min(MAX_STEP));
        let moving = Self::make_frame(&mut self.engine, r, dt);
        r.render(&self.engine.frame)?;
        self.last_frame = moving.then_some(now);
        Ok(())
    }

    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<(), Error> {
        let c = &self.config;
        let (w, h) = std::env::var("RUI_WINDOW_SIZE")
            .ok()
            .and_then(|v| super::snapshot::pair(&v, 'x'))
            .unwrap_or((c.width, c.height));
        let attrs = Window::default_attributes()
            .with_title(c.title)
            .with_inner_size(LogicalSize::new(w, h))
            .with_min_inner_size(LogicalSize::new(c.min_width.max(1), c.min_height.max(1)))
            .with_resizable(c.resizable);
        let window = Arc::new(event_loop.create_window(attrs).map_err(Error::Window)?);
        let mut renderer = Renderer::new(window)?;
        renderer.set_background(c.background);
        renderer.set_layers(self.engine.meta().layers);
        let (w, h) = renderer.size();
        self.engine.resize(w, h);
        self.renderer = Some(renderer);
        self.deliver(event_loop, Some(Event::Start));

        if let (Some(snapshot), Some(r)) = (Snapshot::from_env(), &mut self.renderer) {
            snapshot.set_up(&mut self.engine, r.fonts());
            Self::make_frame(&mut self.engine, r, 0.0);
            r.capture(&self.engine.frame)?.write_ppm(&snapshot.path)?;
            event_loop.exit();
        }
        Ok(())
    }
}

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> ApplicationHandler for Shell<V, F> {
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = Instant::now();
        self.wake = self.engine.timers(now);
        if self.engine.redraw {
            self.update_window();
        }
        if self.next_tick.is_some_and(|next| now >= next) {
            if let Some(every) = self.tick {
                self.next_tick = Some(now + every);
            }
            self.deliver(event_loop, Some(Event::Tick));
            self.update_window();
        }
        let next = self.next_tick.into_iter().chain(self.wake).min();
        event_loop.set_control_flow(next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // The GPU surface must go while the display connection is still open.
        self.renderer = None;
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_none() {
            if let Err(e) = self.open(event_loop) {
                self.fail(event_loop, e);
            }
            self.update_window();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(r) = &mut self.renderer else { return };
        let engine = &mut self.engine;
        let event = match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
                None
            }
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
                engine.wheel(match delta {
                    MouseScrollDelta::LineDelta(_, y) => -y * WHEEL_LINE,
                    MouseScrollDelta::PixelDelta(p) => -(p.y as f32) / r.scale(),
                });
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
        self.update_window();
    }
}
