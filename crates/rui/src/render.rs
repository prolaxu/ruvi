//! Drawing with `wgpu`: boxes as instanced quads shaded by a signed distance
//! field (`shaders/box.wgsl`), text with `glyphon`, clipping, and the images
//! from `image.rs` in between, in document order.

use crate::Error;
use bytemuck::{Pod, Zeroable};
use glyphon::{
    Attrs, Buffer, Cache, Color, ColorMode, Family, FontSystem, Metrics, Resolution, Shaping,
    SwashCache, TextArea, TextAtlas, TextBounds, TextRenderer, Viewport, Weight,
};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;
use winit::window::Window;

/// One rounded, optionally gradient-filled and shadowed box, as the GPU sees it.
///
/// `rui-build` emits these as constants; state changes patch single fields.
/// All values are in logical pixels and sRGB colors; the renderer scales and
/// converts them per frame.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct BoxInstance {
    /// `[x, y, width, height]`.
    pub rect: [f32; 4],
    /// Top color of the vertical gradient (equal to `bg_color_end` for a solid fill).
    pub bg_color_start: [f32; 4],
    /// Bottom color of the vertical gradient.
    pub bg_color_end: [f32; 4],
    pub shadow_color: [f32; 4],
    /// `[corner radius, shadow blur, shadow x offset, shadow y offset]`.
    pub style: [f32; 4],
    pub border_color: [f32; 4],
    /// `[x, y, width, height]` of a rounded clip rect; width 0 means no clip.
    pub clip: [f32; 4],
    /// `[border width, clip corner radius, unused, unused]`.
    pub extra: [f32; 4],
}

impl BoxInstance {
    pub fn bounds(&self) -> Rect {
        Rect::new(self.rect[0], self.rect[1], self.rect[2], self.rect[3])
    }
}

/// An axis-aligned rectangle in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    /// The overlap of two rectangles (zero size if they do not meet).
    pub fn intersect(&self, o: Rect) -> Self {
        let x = self.x.max(o.x);
        let y = self.y.max(o.y);
        let r = (self.x + self.w).min(o.x + o.w);
        let b = (self.y + self.h).min(o.y + o.h);
        Self::new(x, y, (r - x).max(0.0), (b - y).max(0.0))
    }

    /// Shrinks the rectangle by `d` on every side.
    pub fn inset(&self, d: f32) -> Self {
        Self::new(
            self.x + d,
            self.y + d,
            (self.w - 2.0 * d).max(0.0),
            (self.h - 2.0 * d).max(0.0),
        )
    }
}

/// One line of text, its top-left corner at (`x`, `y`) in logical pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct TextLabel {
    pub text: Cow<'static, str>,
    pub x: f32,
    pub y: f32,
    /// Font size in logical pixels.
    pub size: f32,
    /// Font weight, 100 (thin) to 900 (black); 400 is normal. 0 draws
    /// with the built-in icon font (`<icon>`).
    pub weight: u16,
    /// sRGB color.
    pub color: [f32; 4],
    /// Glyphs outside this rectangle are not drawn. `None` clips to the window.
    pub clip: Option<Rect>,
    /// Extra scale applied when drawing (press and hover animations); 1.0 normally.
    pub scale: f32,
    /// Width it wraps at, in logical pixels; 0 for one line (still broken
    /// at `\n`). Set by layout.
    pub wrap: f32,
}

/// An RGBA8 image read back from the GPU, see `Renderer::capture`.
pub(crate) struct Image {
    pub width: u32,
    pub height: u32,
    /// Row-major RGBA, 4 bytes a pixel, no padding.
    pub rgba: Vec<u8>,
}

impl Image {
    /// Writes the image as a binary PPM (alpha is dropped).
    pub fn write_ppm(&self, path: impl AsRef<std::path::Path>) -> Result<(), Error> {
        let mut out = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        out.reserve(self.rgba.len() / 4 * 3);
        for px in self.rgba.chunks_exact(4) {
            out.extend_from_slice(&px[..3]);
        }
        std::fs::write(path, out)?;
        Ok(())
    }
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct Globals {
    screen_size: [f32; 2],
    _pad: [f32; 2],
}

struct CachedText {
    buffer: Buffer,
    width: f32,
    height: f32,
    last_used: u64,
}

/// Text shapes are cached by size, weight and wrap width.
type TextKey = (u32, u16, u32);

/// Draws the generated boxes and text into a window with `wgpu`.
///
/// Coordinates are logical pixels: the renderer applies the window's scale
/// factor, so the same layout is sharp on HiDPI screens. Colors are sRGB, like
/// CSS hex colors, whatever the surface format.
pub(crate) struct Renderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    globals_buf: wgpu::Buffer,
    instance_buf: wgpu::Buffer,
    instance_cap: usize,
    scratch: Vec<BoxInstance>,
    /// True when the surface is sRGB, so the sRGB input colors must be linearized first.
    linearize: bool,
    background: [f32; 4],
    fonts: FontSystem,
    /// Weights the sans-serif family really has, ascending.
    weights: Vec<u16>,
    swash: SwashCache,
    viewport: Viewport,
    atlas: TextAtlas,
    text: TextRenderer,
    /// Text of the layers above the page (overlays).
    text_top: TextRenderer,
    /// Box and label ranges drawn after everything else, in order.
    layers: &'static [crate::Layer],
    /// Shaped text by (font size as bits, weight), then by content.
    text_cache: HashMap<TextKey, HashMap<String, CachedText>>,
    /// Caret and selection boxes, drawn with the page (or the top layer).
    marks: Vec<BoxInstance>,
    marks_on_top: bool,
    images: crate::image::Images,
    frame: u64,
    /// Last, so the surface above is dropped before the window it draws to.
    window: Arc<Window>,
}

const INITIAL_INSTANCES: usize = 256;

impl Renderer {
    /// Opens the GPU for `window`. Prefers Vulkan, falls back to OpenGL.
    pub fn new(window: Arc<Window>) -> Result<Self, Error> {
        let size = window.inner_size();
        // Vulkan alone first: also loading OpenGL costs ~25 MB of driver
        // libraries for nothing. OpenGL is the fallback.
        let mut found = None;
        for backends in [wgpu::Backends::PRIMARY, wgpu::Backends::GL] {
            let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
                backends,
                ..Default::default()
            });
            let surface = instance
                .create_surface(window.clone())
                .map_err(Error::Surface)?;
            let adapter =
                pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::LowPower,
                    compatible_surface: Some(&surface),
                    force_fallback_adapter: false,
                }));
            if let Some(adapter) = adapter {
                found = Some((surface, adapter));
                break;
            }
        }
        let (surface, adapter) = found.ok_or(Error::NoAdapter)?;
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("rui"),
                required_limits:
                    wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
                // Small allocation blocks: the default reserves big ones for
                // speed, which cost this tiny UI 100+ MB of driver memory.
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                ..Default::default()
            },
            None,
        ))
        .map_err(Error::Device)?;

        // Prefer a non-sRGB surface so sRGB colors can be written as-is.
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .or_else(|| caps.formats.first().copied())
            .ok_or(Error::NoAdapter)?;
        let linearize = format.is_srgb();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps
                .alpha_modes
                .first()
                .copied()
                .unwrap_or(wgpu::CompositeAlphaMode::Auto),
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rui globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rui globals"),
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
            label: Some("rui globals"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buf.as_entire_binding(),
            }],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rui box shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/box.wgsl").into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("rui boxes"),
            bind_group_layouts: &[&bgl],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("rui boxes"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<BoxInstance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4,
                        4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4
                    ],
                }],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let images = crate::image::Images::new(&device, &bgl, format, linearize);
        let instance_buf = make_instance_buf(&device, INITIAL_INSTANCES);
        let cache = Cache::new(&device);
        let viewport = Viewport::new(&device, &cache);
        let color_mode = if linearize {
            ColorMode::Accurate
        } else {
            ColorMode::Web
        };
        let mut atlas = TextAtlas::with_color_mode(&device, &queue, &cache, format, color_mode);
        let mut fonts = font_system();
        pick_sans_family(&mut fonts);
        let text = TextRenderer::new(&mut atlas, &device, wgpu::MultisampleState::default(), None);
        let text_top =
            TextRenderer::new(&mut atlas, &device, wgpu::MultisampleState::default(), None);

        Ok(Self {
            window,
            surface,
            device,
            queue,
            config,
            pipeline,
            bind_group,
            globals_buf,
            instance_buf,
            instance_cap: INITIAL_INSTANCES,
            scratch: Vec::new(),
            linearize,
            background: [0.0, 0.0, 0.0, 1.0],
            weights: sans_weights(&fonts),
            fonts,
            swash: SwashCache::new(),
            viewport,
            atlas,
            text,
            text_top,
            layers: &[],
            text_cache: HashMap::new(),
            marks: Vec::new(),
            marks_on_top: false,
            images,
            frame: 0,
        })
    }

    pub fn window(&self) -> &Arc<Window> {
        &self.window
    }

    /// The window's scale factor (physical pixels per logical pixel).
    pub fn scale(&self) -> f32 {
        self.window.scale_factor() as f32
    }

    /// The drawable size in logical pixels.
    pub fn size(&self) -> (f32, f32) {
        let s = self.scale();
        (self.config.width as f32 / s, self.config.height as f32 / s)
    }

    /// Sets the sRGB color the window is cleared to before each frame.
    pub fn set_background(&mut self, color: [f32; 4]) {
        self.background = color;
    }

    /// Call when the window's physical size changes.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 && (width, height) != (self.config.width, self.config.height) {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// Width in logical pixels of `text` at `size` and `weight`, measured with the real font.
    pub fn measure(&mut self, text: &str, size: f32, weight: u16, wrap: f32) -> [f32; 2] {
        let frame = self.frame;
        let weight = snap_weight(&self.weights, weight);
        let entry = shaped(
            &mut self.text_cache,
            &mut self.fonts,
            text,
            size,
            weight,
            wrap,
        );
        entry.last_used = entry.last_used.max(frame);
        [entry.width, entry.height]
    }

    /// Starts the list of pictures to draw this frame.
    pub fn begin_images(&mut self) {
        self.images.begin();
    }

    /// Box `index` shows `src` this frame (loaded the first time).
    pub fn show_image(&mut self, index: usize, src: crate::ImageSrc<'_>, fit: u8) {
        self.images.show(&self.device, &self.queue, index, src, fit);
    }

    /// Caret and selection boxes to draw this frame, above the page or,
    /// with `top`, above the open overlays' boxes.
    pub fn set_marks(&mut self, marks: Vec<BoxInstance>, top: bool) {
        self.marks = marks;
        self.marks_on_top = top;
    }

    /// The shaped lines of a label, for caret geometry.
    pub(crate) fn text_geometry(&mut self, t: &TextLabel) -> crate::edit::Geometry {
        let frame = self.frame;
        let weight = snap_weight(&self.weights, t.weight);
        let entry = shaped(
            &mut self.text_cache,
            &mut self.fonts,
            &t.text,
            t.size,
            weight,
            t.wrap,
        );
        entry.last_used = entry.last_used.max(frame);
        crate::edit::Geometry::of(&entry.buffer, &t.text, t.size)
    }

    /// Draws one frame to the window and presents it.
    pub fn render(&mut self, boxes: &[BoxInstance], texts: &[TextLabel]) -> Result<(), Error> {
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(wgpu::SurfaceError::OutOfMemory) => return Err(Error::OutOfMemory),
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                // The compositor changed something under us: reconfigure and try again next frame.
                self.surface.configure(&self.device, &self.config);
                self.window.request_redraw();
                return Ok(());
            }
            // Timeout or a transient error: skip this frame.
            Err(_) => return Ok(()),
        };
        let view = frame.texture.create_view(&Default::default());
        self.draw(boxes, texts, &view)?;
        self.window.pre_present_notify();
        frame.present();
        Ok(())
    }

    /// The box and label ranges drawn above the rest (overlays), in order.
    pub fn set_layers(&mut self, layers: &'static [crate::Layer]) {
        self.layers = layers;
    }

    /// Draws one frame off-screen and reads it back, for screenshots and tests.
    pub fn capture(&mut self, boxes: &[BoxInstance], texts: &[TextLabel]) -> Result<Image, Error> {
        let (w, h) = (self.config.width, self.config.height);
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rui capture"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        self.draw(boxes, texts, &view)?;

        let row = (w * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rui capture"),
            size: (row * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(h),
                },
            },
            texture.size(),
        );
        self.queue.submit(Some(enc.finish()));
        let (tx, rx) = std::sync::mpsc::channel();
        buf.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(wgpu::Maintain::Wait);
        rx.recv().map_err(|_| Error::OutOfMemory)?.map_err(|e| {
            Error::Io(std::io::Error::other(format!(
                "could not read the frame back: {e}"
            )))
        })?;

        let data = buf.slice(..).get_mapped_range();
        let bgra = matches!(
            self.config.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let line = &data[(y * row) as usize..(y * row + w * 4) as usize];
            for p in line.chunks_exact(4) {
                rgba.extend_from_slice(&if bgra {
                    [p[2], p[1], p[0], p[3]]
                } else {
                    [p[0], p[1], p[2], p[3]]
                });
            }
        }
        Ok(Image {
            width: w,
            height: h,
            rgba,
        })
    }

    fn draw(
        &mut self,
        boxes: &[BoxInstance],
        texts: &[TextLabel],
        target: &wgpu::TextureView,
    ) -> Result<(), Error> {
        self.frame += 1;
        let frame = self.frame;
        let scale = self.scale();
        let (pw, ph) = (self.config.width, self.config.height);

        // Logical -> physical pixels, and sRGB -> linear when the surface needs it.
        self.scratch.clear();
        let (lw, lh) = (pw as f32 / scale, ph as f32 / scale);
        let on_screen = |b: &&BoxInstance| {
            let [x, y, w, h] = b.rect;
            // Room for the shadow, which reaches past the box.
            let m = b.style[1] * 2.0 + b.style[2].abs() + b.style[3].abs();
            w > 0.0 && h > 0.0 && x - m < lw && y - m < lh && x + w + m > 0.0 && y + h + m > 0.0
        };
        let layers = self.layers;
        let in_layer = |i: usize| layers.iter().any(|l| (l.boxes.0..l.boxes.1).contains(&i));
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
        // The page first, then each layer above it.
        // Where pictures go between the boxes: (boxes before it, instance).
        let mut splits: Vec<(usize, usize)> = Vec::new();
        for (i, b) in boxes.iter().enumerate() {
            if in_layer(i) || !on_screen(&b) {
                continue;
            }
            let c = convert(b);
            self.scratch.push(c);
            if self.images.has(i) {
                if let Some(k) = self.images.push(i, &c) {
                    splits.push((self.scratch.len(), k));
                }
            }
        }
        if !self.marks_on_top {
            self.scratch
                .extend(self.marks.iter().filter(on_screen).map(convert));
        }
        let base_boxes = self.scratch.len();
        for l in layers {
            let start = l.boxes.0.min(boxes.len());
            let end = l.boxes.1.min(boxes.len());
            for (i, b) in boxes.iter().enumerate().take(end).skip(start) {
                if !on_screen(&b) {
                    continue;
                }
                let c = convert(b);
                self.scratch.push(c);
                if self.images.has(i) {
                    if let Some(k) = self.images.push(i, &c) {
                        splits.push((self.scratch.len(), k));
                    }
                }
            }
        }
        self.images.prepare(&self.device, &self.queue);
        if self.marks_on_top {
            self.scratch
                .extend(self.marks.iter().filter(on_screen).map(convert));
        }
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

        // Shape any text not seen before, then borrow the cached buffers for this frame.
        let visible = |t: &&TextLabel| {
            let clip = t.clip.unwrap_or(Rect::new(0.0, 0.0, lw, lh));
            !t.text.is_empty() && clip.w > 0.0 && clip.h > 0.0 && t.y < lh.min(clip.y + clip.h)
        };
        for t in texts.iter().filter(visible) {
            let weight = snap_weight(&self.weights, t.weight);
            shaped(
                &mut self.text_cache,
                &mut self.fonts,
                &t.text,
                t.size,
                weight,
                t.wrap,
            )
            .last_used = frame;
        }
        // Drop labels whose (now known) height is above the window.
        let cache_ref = &self.text_cache;
        let weights_ref = &self.weights;
        let visible = |t: &&TextLabel| {
            if !visible(t) {
                return false;
            }
            let key = (
                t.size.to_bits(),
                snap_weight(weights_ref, t.weight),
                t.wrap.to_bits(),
            );
            let h = cache_ref[&key][t.text.as_ref()].height.max(t.size * 1.5);
            t.y + h * t.scale > t.clip.map_or(0.0, |c| c.y.max(0.0))
        };
        let cache = &self.text_cache;
        let weights = &self.weights;
        let text_in_layer = |i: usize| layers.iter().any(|l| (l.texts.0..l.texts.1).contains(&i));
        let area = |t: &TextLabel| {
            let key = (
                t.size.to_bits(),
                snap_weight(weights, t.weight),
                t.wrap.to_bits(),
            );
            let buffer = &cache[&key][t.text.as_ref()].buffer;
            let clip = t
                .clip
                .unwrap_or(Rect::new(0.0, 0.0, pw as f32 / scale, ph as f32 / scale));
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
        let areas = texts
            .iter()
            .enumerate()
            .filter(|&(i, t)| !text_in_layer(i) && visible(&t))
            .map(|(_, t)| area(t));
        let top_areas = texts
            .iter()
            .enumerate()
            .filter(|&(i, t)| text_in_layer(i) && visible(&t))
            .map(|(_, t)| area(t));
        self.viewport.update(
            &self.queue,
            Resolution {
                width: pw,
                height: ph,
            },
        );
        self.text
            .prepare(
                &self.device,
                &self.queue,
                &mut self.fonts,
                &mut self.atlas,
                &self.viewport,
                areas,
                &mut self.swash,
            )
            .map_err(|e| Error::Text(e.to_string()))?;
        self.text_top
            .prepare(
                &self.device,
                &self.queue,
                &mut self.fonts,
                &mut self.atlas,
                &self.viewport,
                top_areas,
                &mut self.swash,
            )
            .map_err(|e| Error::Text(e.to_string()))?;

        let mut clear = self.background;
        if self.linearize {
            clear = srgb_to_linear(clear);
        }
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("rui frame"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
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
            });
            let draw_boxes = |pass: &mut wgpu::RenderPass, range: std::ops::Range<usize>| {
                if range.is_empty() {
                    return;
                }
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.bind_group, &[]);
                pass.set_vertex_buffer(0, self.instance_buf.slice(..));
                pass.draw(0..6, range.start as u32..range.end as u32);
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
            draw_all(&mut pass, 0..base_boxes);
            self.text
                .render(&self.atlas, &self.viewport, &mut pass)
                .map_err(|e| Error::Text(e.to_string()))?;
            if base_boxes < self.scratch.len() {
                draw_all(&mut pass, base_boxes..self.scratch.len());
                self.text_top
                    .render(&self.atlas, &self.viewport, &mut pass)
                    .map_err(|e| Error::Text(e.to_string()))?;
            }
        }
        self.queue.submit(Some(encoder.finish()));
        self.images.end();
        self.atlas.trim();

        // Forget text that was neither drawn nor measured in the last two frames.
        for by_text in self.text_cache.values_mut() {
            by_text.retain(|_, c| c.last_used + 2 > frame);
        }
        self.text_cache.retain(|_, by_text| !by_text.is_empty());
        Ok(())
    }
}

fn shaped<'a>(
    cache: &'a mut HashMap<TextKey, HashMap<String, CachedText>>,
    fonts: &mut FontSystem,
    text: &str,
    size: f32,
    weight: u16,
    wrap: f32,
) -> &'a mut CachedText {
    let by_text = cache
        .entry((size.to_bits(), weight, wrap.to_bits()))
        .or_default();
    if !by_text.contains_key(text) {
        let mut buffer = Buffer::new(fonts, Metrics::new(size, size * 1.3));
        // A little slack so text measured at width w fits again in w.
        let width = (wrap > 0.0).then_some(wrap + 0.5);
        buffer.set_size(fonts, width, None);
        // Weight 0 is the icon font (`<icon>`).
        let attrs = if weight == 0 {
            Attrs::new().family(Family::Name(ICON_FAMILY))
        } else {
            Attrs::new()
                .family(Family::SansSerif)
                .weight(Weight(weight))
        };
        buffer.set_text(fonts, text, attrs, Shaping::Advanced);
        buffer.shape_until_scroll(fonts, false);
        let width = buffer.layout_runs().map(|r| r.line_w).fold(0.0, f32::max);
        let height = buffer
            .layout_runs()
            .last()
            .map_or(size * 1.3, |r| r.line_top + r.line_height);
        by_text.insert(
            text.to_owned(),
            CachedText {
                buffer,
                width,
                height,
                last_used: 0,
            },
        );
    }
    by_text.get_mut(text).expect("just inserted")
}

fn make_instance_buf(device: &wgpu::Device, cap: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("rui boxes"),
        size: (cap * std::mem::size_of::<BoxInstance>()) as u64,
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

/// Sans-serif families to use, best first. cosmic-text's own default may not
/// be installed, which makes each weight fall back to an unrelated font.
const SANS_FAMILIES: &[&str] = &[
    "Inter",
    "Noto Sans",
    "Cantarell",
    "Ubuntu",
    "Roboto",
    "Open Sans",
    "DejaVu Sans",
    "Liberation Sans",
    "FreeSans",
    "Arial",
];

/// The system fonts, indexed but not loaded.
///
/// `FontSystem::new()` also fully loads every monospace font on the system, on
/// a thread pool with one thread per core, which rui never uses. Building the
/// index here and clearing the monospace flag skips both: fonts are read only
/// when text first needs them.
/// Font Awesome 4.7 (SIL OFL 1.1); see `assets/ICONS-LICENSE.md`.
const ICON_FONT: &[u8] = include_bytes!("../assets/icons.ttf");
const ICON_FAMILY: &str = "FontAwesome";

fn font_system() -> FontSystem {
    let mut scan = glyphon::fontdb::Database::new();
    scan.load_system_fonts();
    let mut db = glyphon::fontdb::Database::new();
    // The icons of `<icon name="...">`, drawn as text with weight 0.
    db.load_font_data(ICON_FONT.to_vec());
    for face in scan.faces() {
        let mut face = face.clone();
        face.monospaced = false;
        db.push_face_info(face);
    }
    // cosmic-text runs a parallel iterator here even with nothing to load,
    // which would start rayon's global pool: one idle thread per core for
    // the life of the app. A private pool on this thread avoids that and
    // leaves the global pool alone for apps that use rayon themselves.
    let locale = locale();
    match rayon_core::ThreadPoolBuilder::new()
        .num_threads(1)
        .use_current_thread()
        .build()
    {
        Ok(pool) => pool.install(|| FontSystem::new_with_locale_and_db(locale, db)),
        Err(_) => FontSystem::new_with_locale_and_db(locale, db),
    }
}

/// `en_US.UTF-8` -> `en-US`, from the usual environment variables.
fn locale() -> String {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .find(|v| !v.is_empty())
        .map(|v| v.split(['.', '@']).next().unwrap_or("").replace('_', "-"))
        .filter(|v| !v.is_empty() && v != "C" && v != "POSIX")
        .unwrap_or_else(|| "en-US".into())
}

/// Limits the Vulkan loader to drivers for GPUs that are actually installed.
///
/// The loader otherwise opens every installed driver to ask whether it has a
/// device, and Mesa's software and AMD drivers pull in LLVM: ~50 MB of memory
/// in every rui app on a machine without that hardware. Does nothing if the
/// user already chose drivers, or if a GPU's vendor is not recognized.
pub(crate) fn select_vulkan_drivers() {
    const USER_VARS: [&str; 5] = [
        "VK_LOADER_DRIVERS_SELECT",
        "VK_LOADER_DRIVERS_DISABLE",
        "VK_DRIVER_FILES",
        "VK_ICD_FILENAMES",
        "VK_ADD_DRIVER_FILES",
    ];
    if USER_VARS.iter().any(|v| std::env::var_os(v).is_some()) {
        return;
    }
    let Ok(dir) = std::fs::read_dir("/sys/class/drm") else {
        return;
    };
    let mut drivers: Vec<&str> = Vec::new();
    for entry in dir.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        // card0, card1, ... (not connectors like card1-eDP-1)
        if !name
            .strip_prefix("card")
            .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
        {
            continue;
        }
        let vendor =
            std::fs::read_to_string(entry.path().join("device/vendor")).unwrap_or_default();
        let matched: &[&str] = match vendor.trim() {
            // The proprietary driver if it's installed, else the open one.
            "0x10de" if nvidia_icd_installed() => &["*nvidia*"],
            "0x10de" => &["*nouveau*"],
            "0x1002" => &["*radeon*", "*amd*"],
            "0x8086" => &["*intel*"],
            "0x1af4" => &["*virtio*"],
            "0x15ad" => &["*vmware*", "*lvp*"],
            // Unknown hardware: let the loader try everything.
            _ => return,
        };
        drivers.extend(matched);
    }
    if drivers.is_empty() {
        return;
    }
    drivers.sort_unstable();
    drivers.dedup();
    // SAFETY: called from `run` before the event loop or any rui thread
    // exists; apps that read the environment from other threads at startup
    // can opt out by setting any of the variables above themselves.
    #[allow(unsafe_code)]
    unsafe {
        std::env::set_var("VK_LOADER_DRIVERS_SELECT", drivers.join(","))
    };
}

fn nvidia_icd_installed() -> bool {
    ["/usr/share/vulkan/icd.d", "/etc/vulkan/icd.d"]
        .iter()
        .any(|dir| {
            std::fs::read_dir(dir).is_ok_and(|entries| {
                entries
                    .flatten()
                    .any(|e| e.file_name().to_string_lossy().starts_with("nvidia"))
            })
        })
}

fn pick_sans_family(fonts: &mut FontSystem) {
    let installed = |name: &str| {
        fonts
            .db()
            .faces()
            .any(|f| f.families.iter().any(|(n, _)| n == name))
    };
    if let Some(name) = SANS_FAMILIES.iter().find(|n| installed(n)) {
        fonts.db_mut().set_sans_serif_family(*name);
    }
}

/// The weights installed for the default sans-serif family.
fn sans_weights(fonts: &FontSystem) -> Vec<u16> {
    let db = fonts.db();
    let family = db
        .family_name(&glyphon::fontdb::Family::SansSerif)
        .to_string();
    let mut weights: Vec<u16> = db
        .faces()
        .filter(|f| f.families.iter().any(|(name, _)| *name == family))
        .filter(|f| f.style == glyphon::fontdb::Style::Normal)
        .map(|f| f.weight.0)
        .collect();
    weights.sort_unstable();
    weights.dedup();
    weights
}

/// Picks the installed weight CSS would use for `want`, so a missing weight
/// falls back within the family instead of to another font.
fn snap_weight(weights: &[u16], want: u16) -> u16 {
    // 0 is the icon font, not a weight.
    if want == 0 || weights.is_empty() || weights.contains(&want) {
        return want;
    }
    let lighter = weights.iter().rev().find(|&&w| w < want).copied();
    let heavier = weights.iter().find(|&&w| w > want).copied();
    let pick = if want > 500 {
        heavier.or(lighter)
    } else {
        lighter.or(heavier)
    };
    pick.unwrap_or(want)
}

#[cfg(test)]
mod tests {
    use super::snap_weight;

    #[test]
    fn snaps_weights_like_css() {
        let w = [400, 700];
        assert_eq!(snap_weight(&w, 600), 700);
        assert_eq!(snap_weight(&w, 500), 400);
        assert_eq!(snap_weight(&w, 300), 400);
        assert_eq!(snap_weight(&w, 900), 700);
        assert_eq!(snap_weight(&w, 700), 700);
        assert_eq!(snap_weight(&[], 600), 600);
    }
}
