//! Drawing [`Frame`]s with `wgpu`: boxes as instanced quads shaded by a signed
//! distance field (`shaders/box.wgsl`), text with `glyphon`, and pictures in
//! between, in document order.
//!
//! - `types`: boxes and labels
//! - `frame`: what to draw, and in which order
//! - `fonts`: fonts and shaped text
//! - `image`: `<img>` pictures
//! - `capture`: screenshots
//! - `drivers`: which Vulkan drivers to load

use crate::app::system::Room;
use crate::Error;
use bytemuck::{Pod, Zeroable};
use glyphon::{
    Cache, Color, ColorMode, Resolution, SwashCache, TextArea, TextAtlas, TextBounds, TextRenderer,
    Viewport,
};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use wgpu::CurrentSurfaceTexture;
use winit::window::Window;

mod capture;
mod drivers;
mod fonts;

/// The system's fonts and the app's own, to measure text without a GPU.
#[cfg_attr(target_family = "wasm", allow(dead_code))]
pub(crate) fn fonts(theme: &crate::theme::Theme) -> impl crate::engine::Fonts {
    let mut text = fonts::Text::new();
    text.use_icons(theme.icons);
    text.use_own(theme.fonts);
    text
}

mod frame;
mod image;
mod shelf;
mod types;

pub(crate) use drivers::select_vulkan_drivers;
pub(crate) use frame::{Extra, Frame, Groups, Paint};
pub(crate) use image::decode;
pub use image::{ImageMeta, ImageSrc};
pub use types::{
    BoxInstance, Highlight, Look, Rect, TextLabel, ITALIC, LINE, MONO, NAMED, TRACKING,
};

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Globals {
    screen_size: [f32; 2],
    _pad: [f32; 2],
}

/// Draws the generated boxes and text into a window with `wgpu`.
///
/// Coordinates are logical pixels: the renderer applies the window's scale
/// factor, so the same layout is sharp on HiDPI screens. Colors are sRGB, like
/// CSS hex colors, whatever the surface format.
pub(crate) struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    middle_pipeline: wgpu::RenderPipeline,
    /// For arcs, lines and gradients to a side.
    fancy_pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    globals_buf: wgpu::Buffer,
    instance_buf: wgpu::Buffer,
    instance_cap: usize,
    scratch: Vec<Quad>,
    /// The fewest pixels for a middle to be drawn on its own.
    least_middle: f32,
    /// True when the surface is sRGB, so the sRGB input colors must be linearized first.
    linearize: bool,
    background: [f32; 4],
    fonts: fonts::Text,
    swash: SwashCache,
    viewport: Viewport,
    atlas: TextAtlas,
    /// One for each time labels are drawn in a frame: those of the page, of
    /// each open overlay, and those that something later covers.
    text: Vec<TextRenderer>,
    /// What `text` has, as a hash.
    written: Option<u64>,
    /// Some of it had no room on the GPU.
    left_out: bool,
    /// Box and label ranges drawn after everything else, in order.
    /// `Meta::raised`.
    raised: &'static [crate::Raised],
    groups: Groups,
    images: image::Images,
    /// The window it draws to; `None` for screenshots.
    shown: Option<Shown>,
    /// Physical pixels per logical one, without a window to say.
    scale: f32,
    fault: Fault,
    /// Last, so it is let go when the rest is gone.
    _alone: Option<MutexGuard<'static, ()>>,
    /// What the system covers of the window, and nothing is drawn on but the
    /// background: left, top, right, bottom.
    covered: [u32; 4],
}

/// A box as the GPU gets it, in physical pixels.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Quad {
    shape: BoxInstance,
    /// The even middle: left, top, right, bottom. `shaders/box.wgsl` leaves
    /// it out and `shaders/middle.wgsl` fills it, as most of a box's pixels
    /// are there and need none of the work an edge does. Empty: no middle.
    middle: [f32; 4],
}

impl Quad {
    /// Whether its middle has a color: that of one with just a border hasn't.
    fn fills(&self) -> bool {
        let b = &self.shape;
        self.middle[2] > 0.0 && b.bg_color_start[3] + b.bg_color_end[3] + b.shadow_color[3] > 0.0
    }
}

/// Middles smaller than this many pixels aren't worth a draw of their own.
const MIDDLE: f32 = 4096.0;

/// Whether a box has any color of its own.
fn shows(b: &BoxInstance) -> bool {
    let fill = b.bg_color_start[3] > 0.0 || b.bg_color_end[3] > 0.0;
    // Lines and arcs are borders too.
    let border = b.border_color[3] > 0.0 && b.extra[0] > 0.0;
    fill || border || b.shadow_color[3] > 0.0
}

/// The part of `b` that is away from its edges, border and corners, from the
/// soft part of its shadow and from the end of its clip.
fn middle(b: &BoxInstance, least: f32) -> Option<[f32; 4]> {
    let ([x, y, w, h], [radius, blur, dx, dy]) = (b.rect, b.style);
    let [border, clip_radius, _, turns] = b.extra;
    // Not of lines, arcs and gradients that aren't from top to bottom.
    let plain = turns > 8.5 && (turns - 8.0) as u8 & 48 == 0;
    if turns != 0.0 && !plain {
        return None;
    }
    let radius = radius.clamp(0.0, (w.min(h) / 2.0).max(0.0));
    let inside = |[x, y, w, h]: [f32; 4], by: f32| [x + by, y + by, x + w - by, y + h - by];
    let both = |a: [f32; 4], b: [f32; 4]| {
        let ([l, t, r, u], [l2, t2, r2, u2]) = (a, b);
        [l.max(l2), t.max(t2), r.min(r2), u.min(u2)]
    };
    let mut m = inside(b.rect, radius.max(border) + 1.0);
    let solid = b.bg_color_start[3].min(b.bg_color_end[3]) >= 1.0;
    if b.shadow_color[3] > 0.0 && !solid {
        // The shadow shows through, and its color mixes evenly with one only.
        if b.bg_color_start != b.bg_color_end {
            return None;
        }
        m = both(m, inside([x + dx, y + dy, w, h], radius.max(blur) + 1.0));
    }
    let [_, _, cw, ch] = b.clip;
    if cw > 0.0 {
        m = both(
            m,
            inside(b.clip, clip_radius.min(cw / 2.0).min(ch / 2.0) + 1.0),
        );
    }
    // Whole pixels, so each belongs to one of the two.
    let m = [m[0].ceil(), m[1].ceil(), m[2].floor(), m[3].floor()];
    let (w, h) = (m[2] - m[0], m[3] - m[1]);
    (w > 0.0 && h > 0.0 && w * h >= least).then_some(m)
}

/// Held by the only off-screen renderer there is. Tests run in threads, and
/// the Vulkan loader can crash when one opens it while another closes it.
static OFFSCREEN: Mutex<()> = Mutex::new(());

struct Shown {
    /// First, so it is dropped before the window it draws to.
    surface: wgpu::Surface<'static>,
    window: Arc<Window>,
}

const INITIAL_INSTANCES: usize = 256;

impl Renderer {
    /// Opens the GPU for `window`.
    pub fn new(window: Arc<Window>) -> Result<Self, Error> {
        first_that_opens(|backends| Self::on(backends, window.clone()))
    }

    /// Opens a GPU for `window` with one of `backends`.
    fn on(backends: wgpu::Backends, window: Arc<Window>) -> Result<Self, Error> {
        let instance = instance(backends, Some(window.clone()));
        let surface = instance
            .create_surface(window.clone())
            .map_err(Error::Surface)?;
        let adapter = adapter(&instance, Some(&surface))?;
        let (device, queue, fault) = open_device(&adapter)?;
        // Prefer a non-sRGB surface so sRGB colors can be written as-is.
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .or_else(|| caps.formats.first().copied())
            .ok_or(Error::NoAdapter)?;
        let alpha_mode = caps.alpha_modes.first().copied();
        let room = Room::of(&window);
        let config = config(
            within(room.size, &device),
            format,
            alpha_mode.unwrap_or(wgpu::CompositeAlphaMode::Auto),
        );
        // A driver can offer a surface that then turns out not to work, like
        // Vulkan on an X server without DRI3.
        if !configured(&surface, &device, &config) {
            return Err(Error::NoAdapter);
        }
        let shown = Some(Shown { surface, window });
        let mut new = Self::with((device, queue, fault), config, shown, 1.0);
        new.covered = room.covered;
        Ok(new)
    }

    /// Opens the GPU without a window or a desktop, to [`Renderer::capture`]
    /// frames of `size` logical pixels.
    pub fn offscreen(size: (f32, f32), scale: f32) -> Result<Self, Error> {
        // One that panicked left nothing half done: its renderer was dropped.
        let alone = OFFSCREEN.lock().unwrap_or_else(PoisonError::into_inner);
        let gpu = first_that_opens(|b| open_device(&adapter(&instance(b, None), None)?))?;
        let config = config(
            ((size.0 * scale) as u32, (size.1 * scale) as u32),
            wgpu::TextureFormat::Rgba8Unorm,
            wgpu::CompositeAlphaMode::Auto,
        );
        let mut new = Self::with(gpu, config, None, scale);
        new._alone = Some(alone);
        Ok(new)
    }

    fn with(
        (device, queue, fault): Gpu,
        config: wgpu::SurfaceConfiguration,
        shown: Option<Shown>,
        scale: f32,
    ) -> Self {
        let format = config.format;
        let linearize = format.is_srgb();
        let globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ruvi globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ruvi globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ruvi globals"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buf.as_entire_binding(),
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ruvi boxes"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let pipeline = |label, source: &'static str, constants: &[(&str, f64)]| {
            let options = wgpu::PipelineCompilationOptions {
                constants,
                ..Default::default()
            };
            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Quad>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4,
                            4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4,
                            8 => Float32x4
                        ],
                    })],
                    compilation_options: options.clone(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: options,
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        let boxes = include_str!("shaders/box.wgsl");
        let fancy_pipeline = pipeline("ruvi fancy boxes", boxes, &[("FANCY", 1.0)]);
        let middles = include_str!("shaders/middle.wgsl");
        let middle_pipeline = pipeline("ruvi middles", middles, &[]);
        let pipeline = pipeline("ruvi boxes", boxes, &[("FANCY", 0.0)]);

        let images = image::Images::new(&device, &bgl, format, linearize, shown.is_none());
        let instance_buf = make_instance_buf(&device, INITIAL_INSTANCES);
        let cache = Cache::new(&device);
        let viewport = Viewport::new(&device, &cache);
        let color_mode = if linearize {
            ColorMode::Accurate
        } else {
            ColorMode::Web
        };
        let atlas = TextAtlas::with_color_mode(&device, &queue, &cache, format, color_mode);

        Self {
            shown,
            scale,
            fault,
            device,
            queue,
            config,
            pipeline,
            middle_pipeline,
            fancy_pipeline,
            bind_group,
            globals_buf,
            instance_buf,
            instance_cap: INITIAL_INSTANCES,
            scratch: Vec::new(),
            least_middle: MIDDLE,
            linearize,
            background: [0.0, 0.0, 0.0, 1.0],
            fonts: fonts::Text::new(),
            swash: SwashCache::new(),
            viewport,
            atlas,
            text: Vec::new(),
            written: None,
            left_out: false,
            raised: &[],
            groups: Groups::default(),
            images,
            _alone: None,
            covered: [0; 4],
        }
    }

    /// The window it draws to, unless it is off-screen.
    pub fn window(&self) -> Option<&Window> {
        self.shown.as_ref().map(|s| &*s.window)
    }

    /// Why the GPU can't be used any more, if so: after a driver reset, an
    /// update of the driver or some suspends. Nothing is drawn from then on;
    /// open another renderer for [`Renderer::into_window`].
    pub fn fault(&self) -> Option<String> {
        self.fault.get()
    }

    /// Closes the GPU and gives the window back.
    pub fn into_window(self) -> Option<Arc<Window>> {
        self.shown.map(|s| s.window)
    }

    /// Prepares the surface again, after it changed.
    fn configure(&self) {
        let Some(s) = &self.shown else { return };
        if !configured(&s.surface, &self.device, &self.config) {
            self.fault.set("the surface can't be used any more".into());
        }
    }

    /// The window's scale factor (physical pixels per logical pixel).
    pub fn scale(&self) -> f32 {
        self.window()
            .map_or(self.scale, |w| w.scale_factor() as f32)
    }

    /// The window's size and what is covered of it.
    pub fn room(&self) -> Room {
        Room::new((self.config.width, self.config.height), self.covered)
    }

    /// The drawable size in logical pixels.
    pub fn size(&self) -> (f32, f32) {
        let (s, (w, h)) = (self.scale(), self.room().free());
        (w as f32 / s, h as f32 / s)
    }

    /// Sets the sRGB color the window is cleared to before each frame.
    pub fn set_background(&mut self, color: [f32; 4]) {
        self.background = color;
    }

    /// Call when the window's physical size, or what is covered, changes.
    pub fn resize(&mut self, room: Room) {
        let (width, height) = within(room.size, &self.device);
        self.covered = room.covered;
        if width > 0 && height > 0 && (width, height) != (self.config.width, self.config.height) {
            self.config.width = width;
            self.config.height = height;
            self.configure();
        }
    }

    /// Measures text with the real fonts.
    pub fn fonts(&mut self) -> &mut dyn crate::engine::Fonts {
        &mut self.fonts
    }

    /// Forgets text no layout uses any more, when nothing is drawn.
    pub fn skip(&mut self) {
        self.fonts.end();
    }

    /// Nothing is drawn for now: gives back what the GPU is done with, like
    /// the memory pictures were sent in. Otherwise that waits for the next
    /// frame.
    pub fn rest(&self) {
        // An error is one of the GPU, which `fault` has too.
        let _ = self.device.poll(wgpu::PollType::Poll);
    }

    /// Starts the list of pictures to draw this frame.
    pub fn begin_images(&mut self) {
        self.images.begin();
    }

    /// Box `index` shows `src` this frame (loaded the first time).
    pub fn show_image(&mut self, index: usize, src: crate::ImageSrc<'_>, fit: u8) {
        self.images.show(&self.device, &self.queue, index, src, fit);
    }

    /// Reads `src` in the background, to have it when it is shown.
    pub fn preload_image(&mut self, src: crate::ImageSrc<'_>) {
        self.images.preload(&self.device, src);
    }

    /// Takes the pictures read since the last call. True if there are any:
    /// the window needs another frame to show them.
    pub fn collect_images(&mut self) -> bool {
        self.images.collect(&self.device, &self.queue)
    }

    /// Draws one frame to the window and presents it. False if it wasn't
    /// shown: check [`Renderer::fault`].
    pub fn render(&mut self, frame: &Frame) -> Result<bool, Error> {
        let Some(shown) = self.shown.as_ref().filter(|_| self.fault().is_none()) else {
            return Ok(false);
        };
        let surface = match shown.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(f) | CurrentSurfaceTexture::Suboptimal(f) => f,
            CurrentSurfaceTexture::Lost => {
                self.fault.set("the surface was lost".into());
                return Ok(false);
            }
            CurrentSurfaceTexture::Outdated => {
                // The compositor changed something under us: reconfigure and try again next frame.
                self.configure();
                shown.window.request_redraw();
                return Ok(false);
            }
            // It took too long. Nothing else may ask for a frame, so what
            // changed would never show.
            CurrentSurfaceTexture::Timeout => {
                shown.window.request_redraw();
                return Ok(false);
            }
            // Nobody sees it now: the window says when that changes.
            _ => return Ok(false),
        };
        let view = surface.texture.create_view(&Default::default());
        self.draw(frame, &view)?;
        if let Some(w) = self.window() {
            w.pre_present_notify();
        }
        self.queue.present(surface);
        Ok(self.fault().is_none())
    }

    /// The app's own fonts, and what is drawn above the rest: overlays, and
    /// elements placed freely.
    pub fn set_meta(&mut self, meta: &crate::Meta) {
        self.fonts.use_icons(meta.theme.icons);
        self.fonts.use_own(meta.theme.fonts);
        self.raised = meta.raised;
        self.groups = Groups::of(meta);
    }

    fn draw(&mut self, frame: &Frame, target: &wgpu::TextureView) -> Result<(), Error> {
        let texts = &frame.texts;
        let scale = self.scale();
        let (pw, ph) = self.room().free();
        let (lw, lh) = (pw as f32 / scale, ph as f32 / scale);

        // Shape any text not seen before, then borrow the cached buffers for this frame.
        let visible = |t: &&TextLabel| {
            let clip = t.clip.unwrap_or(Rect::new(0.0, 0.0, lw, lh));
            !t.text.is_empty() && clip.w > 0.0 && clip.h > 0.0 && t.y < lh.min(clip.y + clip.h)
        };
        for t in texts.iter().filter(visible) {
            self.fonts.shape_label(t);
        }
        let (system, shaped) = self.fonts.split();
        // Drop labels whose (now known) height is above the window.
        let visible = |t: &&TextLabel| {
            visible(t) && {
                let h = shaped.get(t).height.max(t.size * 1.5);
                t.y + h * t.scale > t.clip.map_or(0.0, |c| c.y.max(0.0))
            }
        };
        // The labels to draw, each with what it is painted with.
        let groups = &self.groups;
        let mut labels: Vec<(usize, usize)> = texts
            .iter()
            .enumerate()
            .filter(|(_, t)| visible(t))
            .map(|(i, _)| (i, groups.of_text(i)))
            .collect();

        // Logical -> physical pixels, and sRGB -> linear when the surface needs it.
        self.scratch.clear();
        let on_screen = |b: &BoxInstance| {
            let [x, y, w, h] = b.rect;
            // Room for the shadow, which reaches past the box.
            let m = b.style[1] * 2.0 + b.style[2].abs() + b.style[3].abs();
            w > 0.0 && h > 0.0 && x - m < lw && y - m < lh && x + w + m > 0.0 && y + h + m > 0.0
        };
        let convert = |b: &BoxInstance| {
            let mut b = *b;
            for v in b
                .rect
                .iter_mut()
                .chain(b.style.iter_mut())
                .chain(b.clip.iter_mut())
                .chain(b.extra[..2].iter_mut())
            {
                *v *= scale;
            }
            if self.linearize {
                b.bg_color_start = srgb_to_linear(b.bg_color_start);
                b.bg_color_end = srgb_to_linear(b.bg_color_end);
                b.shadow_color = srgb_to_linear(b.shadow_color);
                b.border_color = srgb_to_linear(b.border_color);
            }
            b
        };
        // Where pictures go between the boxes: (boxes before it, instance).
        let mut splits: Vec<(usize, usize)> = Vec::new();
        let (scratch, images) = (&mut self.scratch, &mut self.images);
        let least = self.least_middle;
        let covers = |b: &BoxInstance, t: &TextLabel| {
            let ([x, y, w, h], s) = (b.rect, shaped.get(t));
            t.x < x + w
                && t.y < y + h
                && t.x + s.width * t.scale > x
                && t.y + s.height * t.scale > y
        };
        // Lines under and through labels, drawn right after them.
        let lines = |which: &[usize], out: &mut Vec<Quad>| {
            for t in which.iter().map(|&i| &texts[i]) {
                if !(t.look.underline || t.look.strike) {
                    continue;
                }
                let thick = (t.size / 14.0).max(1.0) * t.scale;
                for run in shaped.get(t).buffer.layout_runs() {
                    let from = run.glyphs.iter().map(|g| g.x).fold(f32::MAX, f32::min);
                    if run.glyphs.is_empty() {
                        continue;
                    }
                    let parts = [(t.look.underline, 0.12), (t.look.strike, -0.28)];
                    for (_, off) in parts.iter().filter(|p| p.0) {
                        let y = t.y + (run.line_y + t.size * off) * t.scale;
                        let x = t.x + from * t.scale;
                        let b = BoxInstance {
                            rect: [x, y, run.line_w * t.scale, thick],
                            bg_color_start: t.color,
                            bg_color_end: t.color,
                            clip: t.clip.map_or([0.0; 4], |c| [c.x, c.y, c.w.max(0.01), c.h]),
                            ..Default::default()
                        };
                        out.push(Quad {
                            shape: convert(&b),
                            middle: [0.0; 4],
                        });
                    }
                }
            }
        };
        // When labels are drawn: (boxes before them, which).
        let mut writes: Vec<(usize, Vec<usize>)> = Vec::new();
        let mut raised = self.raised.iter().peekable();
        frame.paint(groups, &mut |step| match step {
            Paint::Box(index, b) => {
                if !on_screen(b) {
                    return;
                }
                if let Some(i) = index {
                    while raised.next_if(|r| r.boxes.0 < i).is_some() {}
                    // It covers labels that come before it: they go first.
                    if let Some(up) = raised.peek().filter(|r| r.boxes.0 == i) {
                        let first = up.texts.0;
                        let group = groups.of_box(i);
                        let under = |l: &(usize, usize)| l.0 < first && l.1 == group;
                        if labels.iter().any(|l| under(l) && covers(b, &texts[l.0])) {
                            let now = labels.iter().filter(|l| under(l)).map(|l| l.0);
                            let now: Vec<usize> = now.collect();
                            let at = scratch.len();
                            lines(&now, scratch);
                            writes.push((at, now));
                            labels.retain(|l| !under(l));
                        }
                    }
                }
                let c = convert(b);
                let picture = index.and_then(|i| images.push(i, &c));
                // Many boxes only lay others out, and have nothing to show.
                // One with a picture keeps its place.
                if !shows(&c) && picture.is_none() {
                    return;
                }
                scratch.push(Quad {
                    shape: c,
                    middle: middle(&c, least).unwrap_or_default(),
                });
                if let Some(k) = picture {
                    splits.push((scratch.len(), k));
                }
            }
            Paint::Labels(group) => {
                let now: Vec<usize> = labels
                    .iter()
                    .filter(|l| l.1 == group)
                    .map(|l| l.0)
                    .collect();
                labels.retain(|l| l.1 != group);
                if !now.is_empty() {
                    let at = scratch.len();
                    lines(&now, scratch);
                    writes.push((at, now));
                }
                // What comes next starts again among the boxes.
                raised = self.raised.iter().peekable();
            }
        });
        self.images.prepare(&self.device, &self.queue);
        if self.scratch.len() > self.instance_cap {
            self.instance_cap = self.scratch.len().next_power_of_two();
            self.instance_buf = make_instance_buf(&self.device, self.instance_cap);
        }
        if !self.scratch.is_empty() {
            self.queue
                .write_buffer(&self.instance_buf, 0, bytemuck::cast_slice(&self.scratch));
        }
        self.queue.write_buffer(
            &self.globals_buf,
            0,
            bytemuck::bytes_of(&Globals {
                screen_size: [pw as f32, ph as f32],
                _pad: [0.0; 2],
            }),
        );

        let area = |t: &TextLabel| {
            let buffer = &shaped.get(t).buffer;
            let clip = t.clip.unwrap_or(Rect::new(0.0, 0.0, lw, lh));
            TextArea {
                buffer,
                left: t.x * scale,
                top: t.y * scale,
                scale: scale * t.scale,
                bounds: TextBounds {
                    left: (clip.x * scale).floor() as i32,
                    top: (clip.y * scale).floor() as i32,
                    right: ((clip.x + clip.w) * scale).ceil() as i32,
                    bottom: ((clip.y + clip.h) * scale).ceil() as i32,
                },
                default_color: to_color(t.color),
                custom_glyphs: &[],
            }
        };
        self.viewport.update(
            &self.queue,
            Resolution {
                width: pw,
                height: ph,
            },
        );
        while self.text.len() < writes.len() {
            let sampling = wgpu::MultisampleState::default();
            let one = TextRenderer::new(&mut self.atlas, &self.device, sampling, None);
            self.text.push(one);
        }
        // Most frames of an animation have the same text as the one before,
        // and the GPU still has it.
        let mut now = DefaultHasher::new();
        (pw, ph, scale.to_bits()).hash(&mut now);
        for (_, which) in &writes {
            which.len().hash(&mut now);
            which.iter().for_each(|&i| texts[i].hash(&mut now));
        }
        let now = Some(now.finish());
        if self.written != now {
            self.written = None; // if it fails
            for ((_, which), text) in writes.iter().zip(&mut self.text) {
                let done = text.prepare(
                    &self.device,
                    &self.queue,
                    system,
                    &mut self.atlas,
                    &self.viewport,
                    which.iter().map(|&i| area(&texts[i])),
                    &mut self.swash,
                );
                if done.is_ok() {
                    continue;
                }
                // Letters too big, or too many different ones. No reason to
                // end the app: it goes on without them.
                if !std::mem::replace(&mut self.left_out, true) {
                    eprintln!("ruvi: some text doesn't fit on the GPU and isn't drawn");
                }
                let sampling = wgpu::MultisampleState::default();
                *text = TextRenderer::new(&mut self.atlas, &self.device, sampling, None);
            }
            self.written = now;
        }

        let mut clear = self.background;
        if self.linearize {
            clear = srgb_to_linear(clear);
        }
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ruvi frame"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: clear[0] as f64,
                            g: clear[1] as f64,
                            b: clear[2] as f64,
                            a: clear[3] as f64,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            // All is laid out in what is free of the window.
            let [left, top, ..] = self.covered.map(|v| v as f32);
            pass.set_viewport(left, top, pw as f32, ph as f32, 0.0, 1.0);
            let draw_boxes = |pass: &mut wgpu::RenderPass, range: std::ops::Range<usize>| {
                if range.is_empty() {
                    return;
                }
                pass.set_bind_group(0, &self.bind_group, &[]);
                pass.set_vertex_buffer(0, self.instance_buf.slice(..));
                let mut draw = |pipeline, corners, boxes: std::ops::Range<usize>| {
                    pass.set_pipeline(pipeline);
                    pass.draw(0..corners, boxes.start as u32..boxes.end as u32);
                };
                // As many at once as are drawn alike, and each middle right after
                // its own edges, before what is over it.
                let fancy = |i: usize| self.scratch[i].shape.extra[3] != 0.0;
                let mut at = range.start;
                while at < range.end {
                    let kind = fancy(at);
                    let mut end = at + 1;
                    let mut last = self.scratch[at].fills();
                    while !last && end < range.end && fancy(end) == kind {
                        last = self.scratch[end].fills();
                        end += 1;
                    }
                    let edges = if kind {
                        &self.fancy_pipeline
                    } else {
                        &self.pipeline
                    };
                    draw(edges, 24, at..end);
                    if last {
                        draw(&self.middle_pipeline, 6, end - 1..end);
                    }
                    at = end;
                }
            };
            // Boxes in order, each picture right after its own box.
            let draw_all = |pass: &mut wgpu::RenderPass, range: std::ops::Range<usize>| {
                let mut at = range.start;
                for &(pos, k) in splits
                    .iter()
                    .filter(|s| s.0 > range.start && s.0 <= range.end)
                {
                    draw_boxes(pass, at..pos);
                    self.images.draw(pass, &self.bind_group, k);
                    at = pos;
                }
                draw_boxes(pass, at..range.end);
            };
            let mut at = 0;
            for ((boxes, _), text) in writes.iter().zip(&self.text) {
                draw_all(&mut pass, at..*boxes);
                text.render(&self.atlas, &self.viewport, &mut pass)
                    .map_err(|e| Error::Text(e.to_string()))?;
                at = *boxes;
            }
            draw_all(&mut pass, at..self.scratch.len());
        }
        self.queue.submit(Some(encoder.finish()));
        self.images.end();
        self.atlas.trim();

        self.fonts.end();
        // A window gets another GPU for it; a screenshot has failed.
        match self.fault().filter(|_| self.shown.is_none()) {
            Some(why) => Err(Error::Lost(why)),
            None => Ok(()),
        }
    }
}

/// An open GPU, and what went wrong with it since.
type Gpu = (wgpu::Device, wgpu::Queue, Fault);

/// The first error of a GPU, which ends its use: `wgpu` reports them from
/// any call, and ends the app if nobody listens. Most mean that the driver
/// was reset, and then every later call fails too.
#[derive(Clone, Default)]
struct Fault(Arc<Mutex<Option<String>>>);

impl Fault {
    fn set(&self, what: String) {
        let mut fault = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        fault.get_or_insert(what);
    }

    fn get(&self) -> Option<String> {
        let fault = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        fault.clone()
    }
}

/// What `open` gives for the first backend it works with. Vulkan alone
/// first: also loading OpenGL costs ~25 MB of driver libraries for nothing.
/// OpenGL is the fallback, whatever it is that Vulkan fails at. If both
/// fail, the error is Vulkan's, which more machines should have.
fn first_that_opens<T>(open: impl Fn(wgpu::Backends) -> Result<T, Error>) -> Result<T, Error> {
    // Waiting for WebGPU isn't possible in a browser; WebGL answers at once.
    if cfg!(target_family = "wasm") {
        return open(wgpu::Backends::GL);
    }
    open(wgpu::Backends::PRIMARY).or_else(|e| open(wgpu::Backends::GL).map_err(|_| e))
}

/// OpenGL needs to know the desktop's connection from the start, which any
/// window has.
fn instance(backends: wgpu::Backends, window: Option<Arc<Window>>) -> wgpu::Instance {
    let mut desc = match window {
        Some(w) => wgpu::InstanceDescriptor::new_with_display_handle(Box::new(w)),
        None => wgpu::InstanceDescriptor::new_without_display_handle(),
    };
    desc.backends = backends;
    // Checks draws whose numbers the GPU writes itself. There are none, and
    // the driver keeps megabytes for the compute shaders it takes.
    desc.flags
        .remove(wgpu::InstanceFlags::VALIDATION_INDIRECT_CALL);
    wgpu::Instance::new(desc)
}

/// A GPU that can draw to `surface`, or to nothing in particular.
fn adapter(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<wgpu::Adapter, Error> {
    pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        compatible_surface: surface,
        force_fallback_adapter: false,
        ..Default::default()
    }))
    .map_err(|_| Error::NoAdapter)
}

/// Configures `surface`; false if it can't be used.
fn configured(
    surface: &wgpu::Surface<'_>,
    device: &wgpu::Device,
    config: &wgpu::SurfaceConfiguration,
) -> bool {
    let errors = device.push_error_scope(wgpu::ErrorFilter::Validation);
    surface.configure(device, config);
    pollster::block_on(errors.pop()).is_none()
}

fn open_device(adapter: &wgpu::Adapter) -> Result<Gpu, Error> {
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("ruvi"),
        required_limits:
            wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
        // Small allocation blocks: the default reserves big ones for
        // speed, which cost this tiny UI 100+ MB of driver memory.
        memory_hints: wgpu::MemoryHints::MemoryUsage,
        ..Default::default()
    }))
    .map_err(Error::Device)?;
    let fault = Fault::default();
    let lost = fault.clone();
    device.set_device_lost_callback(move |_, why| lost.set(why));
    let failed = fault.clone();
    device.on_uncaptured_error(Arc::new(move |e| failed.set(e.to_string())));
    Ok((device, queue, fault))
}

/// As much of `size` as one picture can be on this GPU: over several big
/// screens a window can be more, and to ask for that is an error.
fn within((width, height): (u32, u32), device: &wgpu::Device) -> (u32, u32) {
    let most = device.limits().max_texture_dimension_2d;
    (width.min(most), height.min(most))
}

fn config(
    (width, height): (u32, u32),
    format: wgpu::TextureFormat,
    alpha_mode: wgpu::CompositeAlphaMode,
) -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: width.max(1),
        height: height.max(1),
        present_mode: wgpu::PresentMode::AutoVsync,
        alpha_mode,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
        color_space: wgpu::SurfaceColorSpace::Auto,
    }
}

fn make_instance_buf(device: &wgpu::Device, cap: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ruvi boxes"),
        size: (cap * std::mem::size_of::<Quad>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn srgb_to_linear(c: [f32; 4]) -> [f32; 4] {
    let f = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    [f(c[0]), f(c[1]), f(c[2]), c[3]]
}

fn to_color(c: [f32; 4]) -> Color {
    let b = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    Color::rgba(b[0], b[1], b[2], b[3])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A GPU needs only pass on 31 numbers between shader stages, and `wgpu`
    /// refuses a shader with more, when an app starts.
    #[test]
    fn shaders_keep_to_the_limits() {
        for shader in [
            include_str!("shaders/box.wgsl"),
            include_str!("shaders/image.wgsl"),
            include_str!("shaders/middle.wgsl"),
        ] {
            let (_, out) = shader.split_once("struct VertexOut {").expect("outputs");
            let (out, _) = out.split_once('}').expect("its end");
            let fields = out.lines().filter(|l| l.contains("@location"));
            let numbers: usize = fields
                .map(|l| {
                    let (_, ty) = l.split_once(": ").expect("a type");
                    let vector = ty.strip_prefix("vec").and_then(|n| n.get(..1));
                    vector.map_or(1, |n| n.parse().expect("vec2 to vec4"))
                })
                .sum();
            assert!((1..=31).contains(&numbers), "{numbers}");
        }
    }

    /// Older computers have OpenGL 3.3 and nothing newer. The one the tests
    /// run on has more, so a shader that needs more would go unnoticed.
    #[cfg(target_os = "linux")]
    #[test]
    fn shaders_work_with_old_opengl() {
        use wgpu::naga::{self, back::glsl, valid, ShaderStage};
        for shader in [
            include_str!("shaders/box.wgsl"),
            include_str!("shaders/image.wgsl"),
            include_str!("shaders/middle.wgsl"),
        ] {
            let module = naga::front::wgsl::parse_str(shader).expect("a shader");
            let mut check =
                valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::all());
            let info = check.validate(&module).expect("a valid shader");
            for (stage, name) in [
                (ShaderStage::Vertex, "vs_main"),
                (ShaderStage::Fragment, "fs_main"),
            ] {
                let mut constants = naga::back::PipelineConstants::default();
                if shader.contains("override FANCY") {
                    constants.insert("FANCY".into(), 1.0);
                }
                let (module, info) = naga::back::pipeline_constants::process_overrides(
                    &module,
                    &info,
                    Some((stage, name)),
                    &constants,
                )
                .expect("its constants");
                let options = glsl::Options {
                    version: glsl::Version::Desktop(330),
                    ..Default::default()
                };
                let pipeline = glsl::PipelineOptions {
                    shader_stage: stage,
                    entry_point: name.into(),
                    multiview: None,
                };
                let mut out = String::new();
                glsl::Writer::new(
                    &mut out,
                    &module,
                    &info,
                    &options,
                    &pipeline,
                    naga::proc::BoundsCheckPolicies::default(),
                )
                .and_then(|mut w| w.write())
                .expect("a shader for OpenGL 3.3");
                // naga writes this one without looking at the version.
                assert!(!out.contains("packUnorm2x16"), "{name}");
            }
        }
    }

    fn drawn(r: &mut Renderer, boxes: Vec<BoxInstance>, texts: Vec<TextLabel>) -> Vec<u8> {
        let frame = Frame {
            boxes,
            texts,
            ..Default::default()
        };
        r.capture(&frame).expect("a picture").rgba
    }

    /// A box drawn in two parts, its edges and its middle, looks like one
    /// drawn whole: no gaps, no seams, no part drawn twice.
    #[test]
    fn a_box_in_two_parts_looks_whole() {
        let (red, blue) = ([0.9, 0.2, 0.1, 1.0], [0.1, 0.3, 0.9, 1.0]);
        let glass = [0.2, 0.8, 0.4, 0.5];
        let plain = BoxInstance {
            rect: [20.3, 15.6, 150.5, 120.2],
            bg_color_start: red,
            bg_color_end: red,
            ..Default::default()
        };
        let shadow = BoxInstance {
            shadow_color: [0.0, 0.0, 0.0, 0.6],
            style: [12.0, 14.0, 5.0, 9.0],
            ..plain
        };
        let border = BoxInstance {
            border_color: blue,
            extra: [3.0, 0.0, 0.0, 0.0],
            ..plain
        };
        let clip = [40.2, 5.0, 100.0, 90.7];
        let see_through = |b: BoxInstance| BoxInstance {
            bg_color_start: glass,
            bg_color_end: glass,
            ..b
        };
        let kinds = [
            ("plain", plain),
            ("half seen", see_through(plain)),
            (
                "two colors",
                BoxInstance {
                    bg_color_end: blue,
                    ..plain
                },
            ),
            ("shadow", shadow),
            ("shadow seen through", see_through(shadow)),
            (
                "just a shadow",
                BoxInstance {
                    bg_color_start: [0.0; 4],
                    bg_color_end: [0.0; 4],
                    ..shadow
                },
            ),
            ("border", border),
            ("border, half seen", see_through(border)),
            (
                "just a border",
                BoxInstance {
                    bg_color_start: [0.0; 4],
                    bg_color_end: [0.0; 4],
                    ..border
                },
            ),
            (
                "round corners",
                BoxInstance {
                    style: [35.0, 0.0, 0.0, 0.0],
                    ..plain
                },
            ),
            (
                "a pill",
                BoxInstance {
                    style: [999.0, 0.0, 0.0, 0.0],
                    ..plain
                },
            ),
            (
                "clipped",
                BoxInstance {
                    clip,
                    extra: [0.0, 20.0, 0.0, 0.0],
                    ..see_through(shadow)
                },
            ),
            (
                "clipped away",
                BoxInstance {
                    clip: [300.0, 300.0, 9.0, 9.0],
                    ..plain
                },
            ),
            (
                "off the edge",
                BoxInstance {
                    rect: [-60.0, -40.5, 400.0, 150.0],
                    ..see_through(plain)
                },
            ),
            (
                "to the right",
                BoxInstance {
                    bg_color_end: blue,
                    extra: [0.0, 0.0, 0.0, 6.0],
                    ..plain
                },
            ),
        ];
        for scale in [1.0, 1.5] {
            let Ok(mut r) = Renderer::offscreen((200.0, 160.0), scale) else {
                return; // no GPU, not even a software one
            };
            for (name, b) in kinds {
                r.least_middle = 1.0;
                let parts = drawn(&mut r, vec![b], vec![]);
                let split = r.scratch.iter().any(|q| q.middle != [0.0; 4]);
                let never = ["a pill", "to the right", "clipped away"].contains(&name);
                assert_eq!(split, !never, "{name}: has a middle");
                r.least_middle = f32::MAX;
                let whole = drawn(&mut r, vec![b], vec![]);
                let off = parts.iter().zip(&whole).map(|(a, b)| a.abs_diff(*b)).max();
                // Not 0: GPUs round differently across a smaller part, which
                // tells on the soft edge.
                assert!(off <= Some(2), "{name} at {scale}: {off:?} off");
            }
        }
    }

    /// Text that is the same as in the frame before isn't written again, and
    /// any other is.
    #[test]
    fn text_is_written_again_when_it_changed() {
        let label = |change: &dyn Fn(&mut TextLabel)| {
            let mut t = TextLabel {
                text: "Hello".into(),
                x: 10.0,
                y: 10.0,
                size: 24.0,
                weight: 400,
                color: [0.0, 0.0, 0.0, 1.0],
                clip: None,
                scale: 1.0,
                wrap: 0.0,
                look: Look::PLAIN,
                cut: false,
                highlight: None,
            };
            change(&mut t);
            t
        };
        let Ok(mut r) = Renderer::offscreen((200.0, 80.0), 1.0) else {
            return; // no GPU, not even a software one
        };
        r.background = [1.0; 4];
        let first = drawn(&mut r, vec![], vec![label(&|_| ())]);
        let written = r.written;
        assert!(written.is_some());
        assert_eq!(drawn(&mut r, vec![], vec![label(&|_| ())]), first);
        assert_eq!(r.written, written, "the same");
        type Change<'a> = &'a dyn Fn(&mut TextLabel);
        let changes: [(&str, Change); 7] = [
            ("text", &|t| t.text = "Jello".into()),
            ("place", &|t| t.x += 3.0),
            ("size", &|t| t.size = 30.0),
            ("color", &|t| t.color = [1.0, 0.0, 0.0, 1.0]),
            ("clip", &|t| t.clip = Some(Rect::new(0.0, 0.0, 30.0, 80.0))),
            ("scale", &|t| t.scale = 1.2),
            ("fade", &|t| t.color[3] = 0.4),
        ];
        for (name, change) in changes {
            assert_ne!(drawn(&mut r, vec![], vec![label(change)]), first, "{name}");
            assert_eq!(
                drawn(&mut r, vec![], vec![label(&|_| ())]),
                first,
                "{name}, back"
            );
        }
        let none = drawn(&mut r, vec![], vec![]);
        assert!(none.iter().all(|v| *v == 255), "nothing is left of it");
    }

    /// A renderer without a window, if this machine has a GPU.
    fn renderer() -> Option<Renderer> {
        let r = Renderer::offscreen((200.0, 100.0), 1.0);
        r.map_err(|e| eprintln!("skipped: {e}")).ok()
    }

    #[test]
    fn a_window_too_big_for_the_gpu_is_cut() {
        let Some(mut r) = renderer() else { return };
        r.resize(Room::new((1_000_000, 50), [0; 4]));
        let most = r.device.limits().max_texture_dimension_2d;
        assert_eq!(r.room().size, (most, 50));
        assert_eq!(r.fault(), None);
    }

    /// What an upload was sent in is as big as the picture.
    #[test]
    fn resting_gives_back_upload_memory() {
        let Some(r) = renderer() else { return };
        let held = || {
            r.device
                .generate_allocator_report()
                .map(|a| a.total_allocated_bytes)
        };
        let Some(before) = held() else { return };
        let side = 1024;
        let size = wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        };
        let texture = r.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let bytes = u64::from(side * side * 4);
        r.queue.write_texture(
            texture.as_image_copy(),
            &vec![0; bytes as usize],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(side * 4),
                rows_per_image: None,
            },
            size,
        );
        r.queue.submit([]);
        std::thread::sleep(std::time::Duration::from_millis(300));
        let sent = held().unwrap_or(0) - before;
        r.rest();
        let kept = held().unwrap_or(0) - before;
        assert!(sent >= bytes * 2, "{sent}");
        assert!(kept < sent - bytes / 2, "{kept} of {sent}");
    }
}
