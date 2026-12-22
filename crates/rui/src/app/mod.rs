//! The window and event loop: [`run`] and [`launch`] open a window, lay out
//! and draw a [`View`] (the generated `UiState`), and turn input into its
//! actions and the app's [`Event`]s.
//!
//! - `pointer`: what is under the pointer, hover, tooltips and dragging
//! - `scrolling`: `<scroll>` areas and virtual lists
//! - `text`: text fields, the caret and the clipboard
//! - `keyboard`: focus and keys

use crate::motion::{Meta, Motion};
use crate::render::Renderer;
use crate::scroll::Scroll;
use crate::{BoxInstance, Error, TextLabel};
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{CursorIcon, Window, WindowId};

mod keyboard;
mod pointer;
mod scrolling;
mod text;

/// Window settings, generated from the `<ui>` element as `WINDOW`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowConfig {
    pub title: &'static str,
    /// Initial inner size in logical pixels.
    pub width: u32,
    pub height: u32,
    /// Smallest inner size the window can be resized to.
    pub min_width: u32,
    pub min_height: u32,
    /// sRGB clear color.
    pub background: [f32; 4],
    pub resizable: bool,
}

/// What the generated `UiState` gives the runtime. You do not implement this
/// yourself: `rui-build` does, from the `.rui` file.
pub trait View {
    /// Places every box and label for a window of `width` x `height` logical
    /// pixels and returns the content height (more than `height` when the page
    /// scrolls). `measure(text, size, weight, wrap)` returns real text sizes.
    fn layout(
        &mut self,
        width: f32,
        height: f32,
        measure: &mut dyn FnMut(&str, f32, u16, f32) -> [f32; 2],
    ) -> f32;
    fn boxes(&self) -> &[BoxInstance];
    fn texts(&self) -> &[TextLabel];
    fn meta(&self) -> &'static Meta;
    /// True when the state changed since the last layout.
    fn dirty(&self) -> bool;
    /// Brings what is shown up to date with the state; called after every
    /// event. Returns true if anything changed.
    fn sync(&mut self) -> bool {
        false
    }
    /// Runs the `@click` action of the element with this id, if it has one.
    /// `id` is empty for a click on nothing in particular.
    fn action(&mut self, id: &str, item: Option<usize>) -> bool {
        let _ = (id, item);
        false
    }
    /// Runs the `@drag` handler of the element with this id, with the
    /// pointer at `x`, `y` across it (0 to 1). Returns true if it has one.
    fn drag(&mut self, id: &str, x: f32, y: f32, item: Option<usize>) -> bool {
        let _ = (id, x, y, item);
        false
    }
    /// Gives a key to the focused `input` box, if any. Returns true if it
    /// used the key; then the app does not see it.
    fn key(&mut self, key: &crate::KeyPress) -> bool {
        let _ = key;
        false
    }
    /// The focused text box: its text, caret and label.
    fn editing(&mut self) -> Option<crate::Editing<'_>> {
        None
    }
    /// The runtime changed the focused text (paste, cut): runs its `@change`.
    fn edited(&mut self) {}
    /// The first row a virtual list (`Meta::lists` index) shows.
    fn window(&self, list: usize) -> usize {
        let _ = list;
        0
    }
    /// Shows rows from `first` on in a virtual list. Returns true if that
    /// changed what it shows.
    fn set_window(&mut self, list: usize, first: usize) -> bool {
        let _ = (list, first);
        false
    }
    /// The content height of `<scroll>` area `area`, from the last layout.
    fn extent(&self, area: usize) -> f32 {
        let _ = area;
        0.0
    }
    /// What `<img>` box `index` shows.
    fn image(&self, index: usize) -> Option<crate::ImageSrc<'_>> {
        let _ = index;
        None
    }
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
}

/// Lets the handler control the app.
#[derive(Debug, Default)]
pub struct Control {
    exit: bool,
    tick: Option<Option<Duration>>,
}

impl Control {
    /// Closes the window and returns from [`run`] once the handler returns.
    pub fn exit(&mut self) {
        self.exit = true;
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
/// impl rui::App<ui::UiState> for Counter {
///     fn click(&mut self, _: &mut ui::UiState, click: rui::Click, _: &mut rui::Control) {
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
/// fn main() -> Result<(), rui::Error> {
///     rui::launch(ui::WINDOW, ui::UiState::new(), Counter { n: 0 })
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
    /// Copies the app's own state into the UI state, after `start`, `tick`,
    /// `click` and `key`. Write everything every time: rui compares with what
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
        match event {
            Event::Start => app.start(ui, ctl),
            Event::Tick => app.tick(ui, ctl),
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
    })
}

/// What is under the cursor: a box `id`, and its list item if it is in a `<list>` row.
type Target = Option<(&'static str, Option<usize>)>;

/// Opens a window for `view` and runs until it is closed.
///
/// `handler` gets every [`Event`]; change the view's state fields to change
/// what is shown. After each event the view syncs, and the window redraws if
/// anything changed or while an animation runs; otherwise it sleeps.
///
/// Content taller than the window scrolls with the wheel, Page Up/Down and
/// Home/End, and Tab scrolls the focused element into view.
///
/// Environment: `RUI_SNAPSHOT=out.ppm` renders one frame to that file and
/// exits (`RUI_SNAPSHOT_SCROLL=px` scrolls it first);
/// `RUI_WINDOW_SIZE=800x600` overrides the initial size;
/// `RUI_REDUCED_MOTION=1` turns animations off.
pub fn run<V, F>(config: WindowConfig, view: V, handler: F) -> Result<(), Error>
where
    V: View + 'static,
    F: FnMut(&mut V, Event<'_>, &mut Control) + 'static,
{
    crate::render::select_vulkan_drivers();
    let event_loop = EventLoop::new().map_err(Error::EventLoop)?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let motion = Motion::new(view.meta());
    let mut scroll = Scroll::default();
    scroll.reduced = std::env::var_os("RUI_REDUCED_MOTION").is_some_and(|v| v != "0");
    let mut runner = Runner {
        scroll,
        config,
        view,
        handler,
        renderer: None,
        motion,
        frame_boxes: Vec::new(),
        frame_texts: Vec::new(),
        last_frame: None,
        resized: true,
        cursor: (-1.0, -1.0),
        hover: None,
        press_target: None,
        tick: None,
        next_tick: None,
        pressing: false,
        dragging: None,
        areas: Vec::new(),
        selecting: false,
        last_press: None,
        hscroll: (None, 0.0),
        marks: false,
        clipboard: None,
        tips: 0,
        pointer: false,
        hover_dirty: false,
        modifiers: ModifiersState::empty(),
        error: None,
    };
    event_loop.run_app(&mut runner).map_err(Error::EventLoop)?;
    match runner.error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

struct Runner<V, F> {
    config: WindowConfig,
    view: V,
    handler: F,
    renderer: Option<Renderer>,
    motion: Motion,
    scroll: Scroll,
    frame_boxes: Vec<BoxInstance>,
    frame_texts: Vec<TextLabel>,
    last_frame: Option<Instant>,
    /// The window size changed since the last layout: relayout and skip transitions.
    resized: bool,
    cursor: (f32, f32),
    hover: Target,
    press_target: Target,
    tick: Option<Duration>,
    next_tick: Option<Instant>,
    pressing: bool,
    /// The interactive box being dragged (`@drag`), while the button is down.
    dragging: Option<usize>,
    /// Each `<scroll>` area's own scrolling.
    areas: Vec<Scroll>,
    /// Selecting text with the mouse in the focused text box.
    selecting: bool,
    /// When and where the last press was, for double-clicks.
    last_press: Option<(Instant, (f32, f32))>,
    /// How far the focused one-line text is scrolled left, and its label.
    hscroll: (Option<usize>, f32),
    /// A caret or selection is drawn.
    marks: bool,
    clipboard: Option<arboard::Clipboard>,
    /// Which tooltips the pointer is over, a bit each.
    tips: u64,
    pointer: bool,
    /// Re-check what is under the cursor on the next event (content scrolled).
    hover_dirty: bool,
    modifiers: ModifiersState,
    error: Option<Error>,
}

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> Runner<V, F> {
    fn request_redraw(&self) {
        if let Some(r) = &self.renderer {
            r.window().request_redraw();
        }
    }

    fn dispatch(&mut self, event_loop: &ActiveEventLoop, event: Event<'_>) {
        let mut control = Control::default();
        if let Event::Click { target, item, .. } = event {
            self.view.action(target.unwrap_or(""), item);
        }
        (self.handler)(&mut self.view, event, &mut control);
        self.view.sync();
        if let Some(tick) = control.tick {
            self.tick = tick;
            self.next_tick = tick.map(|d| Instant::now() + d);
        }
        if control.exit {
            event_loop.exit();
        } else if self.view.dirty() {
            self.request_redraw();
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: Error) {
        self.error = Some(error);
        event_loop.exit();
    }

    /// Runs the generated layout if the size or the state changed.
    fn layout(&mut self) {
        let mut snap = false;
        if !self.resized && !self.view.dirty() {
            if !self.update_windows() {
                return;
            }
            snap = true;
        }
        let Some(r) = &mut self.renderer else { return };
        let (w, h) = r.size();
        let content_h = self
            .view
            .layout(w, h, &mut |t, s, wt, wrap| r.measure(t, s, wt, wrap));
        self.scroll.set_extent(h, content_h);
        self.motion
            .retarget(self.view.boxes(), self.resized || snap);
        self.resized = false;
        self.set_area_extents();
        // Rows came into view that the window does not cover yet.
        if self.update_windows() {
            let Some(r) = &mut self.renderer else { return };
            let (w, h) = r.size();
            self.view
                .layout(w, h, &mut |t, s, wt, wrap| r.measure(t, s, wt, wrap));
            self.motion.retarget(self.view.boxes(), true);
            self.set_area_extents();
        }
    }

    fn frame(&mut self) -> Result<(), Error> {
        self.layout();
        let now = Instant::now();
        let dt = self
            .last_frame
            .map_or(0.0, |t| (now - t).as_secs_f32())
            .min(1.0 / 20.0);
        let meta = self.view.meta();
        let mut moving = self.motion.step(dt, self.view.boxes(), meta);
        let was = self.scroll.offset;
        moving |= self.scroll.step(dt);
        for a in &mut self.areas {
            let before = a.offset;
            moving |= a.step(dt);
            if a.offset != before {
                self.hover_dirty = true;
            }
        }
        self.motion.compose(
            self.view.texts(),
            meta,
            &mut self.frame_boxes,
            &mut self.frame_texts,
        );
        self.hide_tooltips();
        let Some(r) = &mut self.renderer else {
            return Ok(());
        };
        self.scroll.apply(
            r.size().0,
            &mut self.frame_boxes,
            &mut self.frame_texts,
            self.view.meta().layers,
        );
        if self.scroll.offset != was {
            // Content moved under a still cursor.
            self.hover_dirty = true;
        }
        self.apply_areas();
        self.place_caret();
        self.show_images();
        let Some(r) = &mut self.renderer else {
            return Ok(());
        };
        r.render(&self.frame_boxes, &self.frame_texts)?;
        if moving {
            self.last_frame = Some(now);
            r.window().request_redraw();
        } else {
            self.last_frame = None;
        }
        Ok(())
    }

    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<(), Error> {
        let c = &self.config;
        let (w, h) = std::env::var("RUI_WINDOW_SIZE")
            .ok()
            .and_then(|v| {
                v.split_once('x')
                    .and_then(|(w, h)| Some((w.trim().parse().ok()?, h.trim().parse().ok()?)))
            })
            .unwrap_or((c.width, c.height));
        let attrs = Window::default_attributes()
            .with_title(c.title)
            .with_inner_size(LogicalSize::new(w, h))
            .with_min_inner_size(LogicalSize::new(c.min_width.max(1), c.min_height.max(1)))
            .with_resizable(c.resizable);
        let window = Arc::new(event_loop.create_window(attrs).map_err(Error::Window)?);
        let mut renderer = Renderer::new(window)?;
        renderer.set_background(self.config.background);
        renderer.set_layers(self.view.meta().layers);
        self.renderer = Some(renderer);
        self.resized = true;
        self.dispatch(event_loop, Event::Start);

        if let Some(path) = std::env::var_os("RUI_SNAPSHOT") {
            self.layout();
            // RUI_SNAPSHOT_AREA=300: every <scroll> area scrolled that far.
            if let Some(y) = std::env::var("RUI_SNAPSHOT_AREA")
                .ok()
                .and_then(|v| v.trim().parse::<f32>().ok())
            {
                for a in &mut self.areas {
                    a.offset = y.clamp(0.0, a.max());
                    a.scroll_to(a.offset);
                }
                self.layout();
            }
            let meta = self.view.meta();
            self.motion.step(0.0, self.view.boxes(), meta);
            self.motion.compose(
                self.view.texts(),
                meta,
                &mut self.frame_boxes,
                &mut self.frame_texts,
            );
            // RUI_SNAPSHOT_CURSOR=x,y: the pointer there, for hover states.
            if let Some((x, y)) = std::env::var("RUI_SNAPSHOT_CURSOR").ok().and_then(|v| {
                let (x, y) = v.split_once(',')?;
                Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
            }) {
                self.cursor = (x, y);
            }
            // RUI_SNAPSHOT_SCROLL=600: the frame scrolled down that far.
            let scroll = std::env::var("RUI_SNAPSHOT_SCROLL")
                .ok()
                .and_then(|v| v.trim().parse::<f32>().ok());
            if let Some(y) = scroll {
                self.scroll.offset = y.clamp(0.0, self.scroll.max());
            }
            self.hide_tooltips();
            let r = self.renderer.as_mut().expect("just set");
            if scroll.is_some() {
                self.scroll.apply(
                    r.size().0,
                    &mut self.frame_boxes,
                    &mut self.frame_texts,
                    self.view.meta().layers,
                );
            }
            self.apply_areas();
            self.place_caret();
            self.show_images();
            let r = self.renderer.as_mut().expect("just set");
            r.capture(&self.frame_boxes, &self.frame_texts)?
                .write_ppm(&path)?;
            event_loop.exit();
            return Ok(());
        }
        self.request_redraw();
        Ok(())
    }

    /// Tells the renderer which `<img>` boxes on screen show what. A path
    /// is only read once its box first comes into view.
    fn show_images(&mut self) {
        let meta = self.view.meta();
        let Some(r) = self.renderer.as_mut() else {
            return;
        };
        r.begin_images();
        if meta.images.is_empty() {
            return;
        }
        let (_, wh) = r.size();
        for im in meta.images {
            for i in meta.copies(im.index, im.list) {
                let Some(b) = self.frame_boxes.get(i) else {
                    continue;
                };
                let [_, y, w, h] = b.rect;
                if w <= 0.0 || h <= 0.0 || y > wh || y + h < 0.0 {
                    continue;
                }
                if let Some(src) = self.view.image(i) {
                    r.show_image(i, src, im.fit);
                }
            }
        }
    }
}

impl<V: View, F: FnMut(&mut V, Event<'_>, &mut Control)> ApplicationHandler for Runner<V, F> {
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(next) = self.next_tick else {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        };
        let now = Instant::now();
        if now >= next {
            if let Some(every) = self.tick {
                self.next_tick = Some(now + every);
            }
            self.dispatch(event_loop, Event::Tick);
        }
        if let Some(next) = self.next_tick {
            event_loop.set_control_flow(ControlFlow::WaitUntil(next));
        }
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
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                let Some(r) = &mut self.renderer else { return };
                r.resize(size.width, size.height);
                self.resized = true;
                let (width, height) = r.size();
                r.window().request_redraw();
                self.dispatch(event_loop, Event::Resize { width, height });
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                self.resized = true;
                self.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.frame() {
                    self.fail(event_loop, e);
                } else if std::mem::take(&mut self.hover_dirty) && self.cursor.0 >= 0.0 {
                    self.update_hover(event_loop);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => -y * 60.0,
                    MouseScrollDelta::PixelDelta(p) => {
                        -(p.y as f32) / self.renderer.as_ref().map_or(1.0, |r| r.scale())
                    }
                };
                if let Some(k) = self.area_for_wheel(dy) {
                    self.areas[k].scroll_by(dy);
                    self.request_redraw();
                } else if self.scroll.can_scroll() {
                    self.scroll.scroll_by(dy);
                    self.request_redraw();
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let scale = self.renderer.as_ref().map_or(1.0, |r| r.scale());
                self.cursor = (position.x as f32 / scale, position.y as f32 / scale);
                if self.dragging.is_some() {
                    self.drag_to();
                }
                if self.selecting && self.pressing {
                    if let Some(c) = self.text_hit() {
                        if let Some(e) = self.view.editing() {
                            e.sel.caret = c;
                        }
                        self.request_redraw();
                    }
                }
                self.update_hover(event_loop);
            }
            WindowEvent::CursorLeft { .. } => {
                self.cursor = (-1.0, -1.0);
                self.update_hover(event_loop);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => match state {
                ElementState::Pressed => {
                    self.pressing = true;
                    self.press_target = self.target_at(self.cursor);
                    self.motion.focus_visible = false;
                    if let Some(k) = self.interactive_at(self.cursor) {
                        let meta = self.view.meta();
                        self.motion.press(
                            meta,
                            k,
                            self.cursor.0,
                            self.cursor.1 + self.scroll.offset,
                        );
                        if meta.interactive[k].id.is_some() {
                            self.motion.focus = Some(k);
                        }
                        if meta.interactive[k].drag {
                            self.dragging = Some(k);
                            self.drag_to();
                        }
                        if meta.interactive[k].edit {
                            self.press_text(k);
                        }
                    }
                    self.request_redraw();
                }
                ElementState::Released => {
                    self.dragging = None;
                    self.selecting = false;
                    self.motion.release();
                    self.request_redraw();
                    if std::mem::take(&mut self.pressing) {
                        let target = self.target_at(self.cursor);
                        if target == self.press_target {
                            let (x, y) = self.cursor;
                            let (target, item) = (target.map(|t| t.0), target.and_then(|t| t.1));
                            self.dispatch(event_loop, Event::Click { x, y, target, item });
                        }
                    }
                }
            },
            WindowEvent::ModifiersChanged(m) => self.modifiers = m.state(),
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                self.key(event_loop, &event.logical_key, event.text.as_deref());
            }
            _ => {}
        }
    }
}
