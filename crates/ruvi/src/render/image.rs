//! Pictures for `<img>`: PNG, JPEG, WebP and GIF decoding, and drawing them as
//! textured quads between the boxes, in document order.
//!
//! A `src="file.png"` picture is embedded in the app by the generated code;
//! a `:src` path is read the first time it is shown, on a thread of its own,
//! and appears when it is there. Either way it is decoded once, with a mipmap chain so small thumbnails of big pictures
//! stay smooth, and kept on the GPU while it is in use.

use crate::background::Background;
use crate::BoxInstance;
use std::borrow::Cow;
use std::collections::{HashMap, VecDeque};

/// What an `<img>` shows, as the generated `View::image` hands it over.
#[derive(Clone, Debug)]
pub enum ImageSrc<'a> {
    /// A picture embedded in the app (`src="logo.png"`).
    Bytes(&'static [u8]),
    /// A file path, read when first shown (`:src="user.photo"`).
    Path(Cow<'a, str>),
}

/// Where an `<img>` is: its box (the first row's, inside a `<list>`) and how
/// the picture fits it.
#[derive(Debug)]
pub struct ImageMeta {
    pub index: usize,
    /// The `Meta::lists` entry it repeats in.
    pub list: Option<usize>,
    /// 0 cover (fill the box, cropping), 1 contain (all of it, letterboxed),
    /// 2 fill (stretched).
    pub fit: u8,
}

/// Decoded RGBA8 pixels.
pub(crate) struct Pixels {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// The most pixels a picture may have: 1 GB once decoded. A small file can
/// claim any size, and would take all memory.
const MAX_PIXELS: u64 = 1 << 28;

fn fits(width: u32, height: u32) -> bool {
    u64::from(width) * u64::from(height) <= MAX_PIXELS
}

/// Decodes a picture, a moving one's first frame, shrunk to at most `max` pixels a side.
pub(crate) fn decode(bytes: &[u8], max: u32) -> Option<Pixels> {
    let p = if bytes.starts_with(b"\x89PNG") {
        decode_png(bytes)?
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        decode_jpeg(bytes)?
    } else if bytes.starts_with(b"RIFF") {
        decode_webp(bytes)?
    } else if bytes.starts_with(b"GIF8") {
        decode_gif(bytes)?
    } else {
        return None;
    };
    let mut p = p;
    while p.width > max || p.height > max {
        p = half(&p);
    }
    Some(p)
}

fn decode_png(bytes: &[u8]) -> Option<Pixels> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::normalize_to_color8());
    let mut r = d.read_info().ok()?;
    if !fits(r.info().width, r.info().height) {
        return None;
    }
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => opaque(&buf),
        png::ColorType::GrayscaleAlpha => buf
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        png::ColorType::Grayscale => buf.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    Some(Pixels {
        width: info.width,
        height: info.height,
        rgba,
    })
}

fn decode_webp(bytes: &[u8]) -> Option<Pixels> {
    let mut d = image_webp::WebPDecoder::new(std::io::Cursor::new(bytes)).ok()?;
    let (width, height) = d.dimensions();
    if !fits(width, height) {
        return None;
    }
    let mut px = vec![0; d.output_buffer_size()?];
    if d.is_animated() {
        d.read_frame(&mut px).ok()?;
    } else {
        d.read_image(&mut px).ok()?;
    }
    let rgba = match d.has_alpha() {
        true => px,
        false => opaque(&px),
    };
    Some(Pixels {
        width,
        height,
        rgba,
    })
}

fn decode_gif(bytes: &[u8]) -> Option<Pixels> {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    let mut d = options.read_info(bytes).ok()?;
    let (width, height) = (u32::from(d.width()), u32::from(d.height()));
    if !fits(width, height) {
        return None;
    }
    let f = d.read_next_frame().ok()??;
    // The frame can be a part of the picture.
    let mut rgba = vec![0; width as usize * height as usize * 4];
    let (left, w) = (usize::from(f.left) * 4, usize::from(f.width) * 4);
    let rows = f.buffer.chunks_exact(w.max(1)).enumerate();
    for (y, row) in rows {
        let at = (usize::from(f.top) + y) * width as usize * 4 + left;
        let end = (at + w).min(at - left + width as usize * 4);
        let part = end.checked_sub(at).and_then(|n| row.get(..n));
        if let (Some(to), Some(from)) = (rgba.get_mut(at..end), part) {
            to.copy_from_slice(from);
        }
    }
    Some(Pixels {
        width,
        height,
        rgba,
    })
}

/// RGB with full alpha.
fn opaque(rgb: &[u8]) -> Vec<u8> {
    let each = rgb.as_chunks::<3>().0.iter();
    each.flat_map(|c| [c[0], c[1], c[2], 255]).collect()
}

fn decode_jpeg(bytes: &[u8]) -> Option<Pixels> {
    let mut d = jpeg_decoder::Decoder::new(bytes);
    d.read_info().ok()?;
    let info = d.info()?;
    if !fits(info.width.into(), info.height.into()) {
        return None;
    }
    let px = d.decode().ok()?;
    let rgba = match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => opaque(&px),
        jpeg_decoder::PixelFormat::L8 => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        jpeg_decoder::PixelFormat::L16 => px
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[0], c[0], 255])
            .collect(),
        jpeg_decoder::PixelFormat::CMYK32 => px
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|c| {
                let k = 255 - c[3] as u32;
                let f = |v: u8| ((255 - v as u32) * k / 255) as u8;
                [f(c[0]), f(c[1]), f(c[2]), 255]
            })
            .collect(),
    };
    Some(Pixels {
        width: info.width as u32,
        height: info.height as u32,
        rgba,
    })
}

/// Half the size, averaging each 2x2 block (an odd last row or column
/// is kept).
fn half(p: &Pixels) -> Pixels {
    let (w, h) = ((p.width / 2).max(1), (p.height / 2).max(1));
    let mut rgba = vec![0u8; w as usize * h as usize * 4];
    let at = |x: u32, y: u32, c: usize| {
        let x = x.min(p.width - 1);
        let y = y.min(p.height - 1);
        p.rgba[(y as usize * p.width as usize + x as usize) * 4 + c] as u32
    };
    for y in 0..h {
        for x in 0..w {
            for c in 0..4 {
                let s = at(2 * x, 2 * y, c)
                    + at(2 * x + 1, 2 * y, c)
                    + at(2 * x, 2 * y + 1, c)
                    + at(2 * x + 1, 2 * y + 1, c);
                rgba[(y as usize * w as usize + x as usize) * 4 + c] = ((s + 2) / 4) as u8;
            }
        }
    }
    Pixels {
        width: w,
        height: h,
        rgba,
    }
}

/// `p`, and each half of the one before, down to a pixel: what the GPU picks
/// from for a picture drawn small.
fn mipmaps(p: Pixels) -> Vec<Pixels> {
    let mut all = vec![p];
    while let Some(next) = all.last().filter(|p| p.width.max(p.height) > 1).map(half) {
        all.push(next);
    }
    all
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Instance {
    rect: [f32; 4],
    uv: [f32; 4],
    clip: [f32; 4],
    style: [f32; 4],
}

struct Texture {
    bind: wgpu::BindGroup,
    width: u32,
    height: u32,
    last_used: u64,
}

/// Pictures read at the same time. Each can take 100 MB until it is on the
/// GPU, so not all of a long list at once.
const LOADERS: usize = 4;

/// A picture that was asked for.
enum Loaded {
    /// Not read yet.
    Waiting,
    /// It could not be read or decoded; not tried again.
    Failed,
    Ready(Texture),
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Key {
    Bytes(usize, usize),
    Path(String),
}

/// The image pipeline and the pictures on the GPU.
pub(crate) struct Images {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    buf: wgpu::Buffer,
    cap: usize,
    srgb: bool,
    loaded: HashMap<Key, Loaded>,
    /// Paths still to read, and how many are being read.
    queue: VecDeque<String>,
    reading: usize,
    /// What the threads made of them.
    results: Background<(String, Option<Vec<Pixels>>)>,
    /// Read pictures on the spot: a screenshot can't wait for the next frame.
    now: bool,
    /// This frame's pictures: box index -> key and fit.
    frame: HashMap<usize, (Key, u8)>,
    /// Instances written this frame, in draw order.
    pub(crate) instances: Vec<Instance>,
    order: Vec<Key>,
    frame_no: u64,
}

impl Images {
    pub(crate) fn new(
        device: &wgpu::Device,
        globals: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
        srgb: bool,
        now: bool,
    ) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ruvi image"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ruvi image shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/image.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ruvi images"),
            bind_group_layouts: &[Some(globals), Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ruvi images"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Instance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4
                    ],
                })],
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
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("ruvi image"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let cap = 16;
        Self {
            pipeline,
            layout,
            sampler,
            buf: instance_buf(device, cap),
            cap,
            srgb,
            loaded: HashMap::new(),
            queue: VecDeque::new(),
            reading: 0,
            results: Background::default(),
            now,
            frame: HashMap::new(),
            instances: Vec::new(),
            order: Vec::new(),
            frame_no: 0,
        }
    }

    /// Starts a frame's list of pictures.
    pub(crate) fn begin(&mut self) {
        self.frame.clear();
        self.frame_no += 1;
    }

    /// Box `index` shows `src` this frame. Loads it the first time.
    pub(crate) fn show(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        index: usize,
        src: ImageSrc<'_>,
        fit: u8,
    ) {
        let key = match &src {
            ImageSrc::Bytes(b) => Key::Bytes(b.as_ptr() as usize, b.len()),
            ImageSrc::Path(p) => Key::Path(p.to_string()),
        };
        if !self.loaded.contains_key(&key) {
            let max = max_side(device);
            let loaded = match &src {
                ImageSrc::Bytes(b) => self.keep(device, queue, decode(b, max).map(mipmaps)),
                ImageSrc::Path(p) if self.now => self.keep(device, queue, read(p, max)),
                ImageSrc::Path(p) => {
                    self.queue.push_back(p.to_string());
                    Loaded::Waiting
                }
            };
            self.loaded.insert(key.clone(), loaded);
            self.start_reading(max);
            self.forget_unused();
        }
        if let Some(Loaded::Ready(t)) = self.loaded.get_mut(&key) {
            t.last_used = self.frame_no;
            self.frame.insert(index, (key, fit));
        }
    }

    fn keep(&self, device: &wgpu::Device, queue: &wgpu::Queue, p: Option<Vec<Pixels>>) -> Loaded {
        p.map_or(Loaded::Failed, |p| {
            Loaded::Ready(self.upload(device, queue, &p))
        })
    }

    /// Reads the next paths, if fewer than [`LOADERS`] are being read. The
    /// last one asked for goes first: after scrolling, that is what is shown.
    fn start_reading(&mut self, max: u32) {
        while self.reading < LOADERS {
            let Some(path) = self.queue.pop_back() else {
                return;
            };
            self.reading += 1;
            self.results.run(move || {
                // A decoder that panics on a broken file is not the app's end.
                let mips = std::panic::catch_unwind(|| read(&path, max)).ok().flatten();
                (path, mips)
            });
        }
    }

    /// Puts what the threads have read on the GPU. True if there was any, so
    /// a new frame would show more.
    pub(crate) fn collect(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> bool {
        let mut any = false;
        while let Some((path, mips)) = self.results.take() {
            self.reading -= 1;
            let loaded = self.keep(device, queue, mips);
            self.loaded.insert(Key::Path(path), loaded);
            any = true;
        }
        self.start_reading(max_side(device));
        any
    }

    /// Drops pictures from paths not shown for a while once there are many.
    fn forget_unused(&mut self) {
        if self.loaded.len() <= 64 {
            return;
        }
        let now = self.frame_no;
        self.loaded.retain(|k, t| {
            let recent = match t {
                Loaded::Waiting => true,
                Loaded::Failed => false,
                Loaded::Ready(t) => t.last_used + 600 > now,
            };
            recent || matches!(k, Key::Bytes(..))
        });
    }

    fn upload(&self, device: &wgpu::Device, queue: &wgpu::Queue, mips: &[Pixels]) -> Texture {
        let p = &mips[0];
        let format = if self.srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ruvi image"),
            size: wgpu::Extent3d {
                width: p.width,
                height: p.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: mips.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (mip, cur) in (0..).zip(mips) {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: mip,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &cur.rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(cur.width * 4),
                    rows_per_image: Some(cur.height),
                },
                wgpu::Extent3d {
                    width: cur.width,
                    height: cur.height,
                    depth_or_array_layers: 1,
                },
            );
        }
        let view = texture.create_view(&Default::default());
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ruvi image"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        Texture {
            bind,
            width: p.width,
            height: p.height,
            last_used: self.frame_no,
        }
    }

    /// Queues the picture box `index` shows, if any, drawn at `b` (physical pixels). Returns
    /// its instance number.
    pub(crate) fn push(&mut self, index: usize, b: &BoxInstance) -> Option<usize> {
        let (key, fit) = self.frame.get(&index)?;
        let Loaded::Ready(t) = self.loaded.get(key)? else {
            return None;
        };
        let [x, y, w, h] = b.rect;
        let (tw, th) = (t.width as f32, t.height as f32);
        let (mut rect, mut uv) = ([x, y, w, h], [0.0, 0.0, 1.0, 1.0]);
        let (box_aspect, pic_aspect) = (w / h.max(0.001), tw / th.max(0.001));
        match fit {
            // Cover: crop the picture's longer side.
            0 if pic_aspect > box_aspect => {
                let keep = box_aspect / pic_aspect;
                uv[0] = (1.0 - keep) / 2.0;
                uv[2] = 1.0 - uv[0];
            }
            0 => {
                let keep = pic_aspect / box_aspect;
                uv[1] = (1.0 - keep) / 2.0;
                uv[3] = 1.0 - uv[1];
            }
            // Contain: shrink the quad to the picture's shape.
            1 if pic_aspect > box_aspect => {
                let nh = w / pic_aspect;
                rect = [x, y + (h - nh) / 2.0, w, nh];
            }
            1 => {
                let nw = h * pic_aspect;
                rect = [x + (w - nw) / 2.0, y, nw, h];
            }
            _ => {}
        }
        self.instances.push(Instance {
            rect,
            uv,
            clip: b.clip,
            style: [b.style[0], b.extra[1], 1.0 - b.extra[2], 0.0],
        });
        self.order.push(key.clone());
        Some(self.instances.len() - 1)
    }

    /// Uploads this frame's instances.
    pub(crate) fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        if self.instances.is_empty() {
            return;
        }
        if self.instances.len() > self.cap {
            self.cap = self.instances.len().next_power_of_two();
            self.buf = instance_buf(device, self.cap);
        }
        queue.write_buffer(&self.buf, 0, bytemuck::cast_slice(&self.instances));
    }

    /// Draws instance `k`.
    pub(crate) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        globals: &wgpu::BindGroup,
        k: usize,
    ) {
        let Some(Loaded::Ready(t)) = self.order.get(k).and_then(|key| self.loaded.get(key)) else {
            return;
        };
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, globals, &[]);
        pass.set_bind_group(1, &t.bind, &[]);
        pass.set_vertex_buffer(0, self.buf.slice(..));
        pass.draw(0..6, k as u32..k as u32 + 1);
    }

    /// Forgets this frame's instances.
    pub(crate) fn end(&mut self) {
        self.instances.clear();
        self.order.clear();
    }
}

/// The longest side a picture keeps.
fn max_side(device: &wgpu::Device) -> u32 {
    device.limits().max_texture_dimension_2d.min(4096)
}

/// Reads and decodes the file at `path`.
fn read(path: &str, max: u32) -> Option<Vec<Pixels>> {
    let bytes = std::fs::read(path).ok()?;
    decode(&bytes, max).map(mipmaps)
}

fn instance_buf(device: &wgpu::Device, cap: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ruvi images"),
        size: (cap * std::mem::size_of::<Instance>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_png_and_halves() {
        // A 2x2 PNG: red, green / blue, white.
        let mut bytes = Vec::new();
        {
            let mut e = png::Encoder::new(&mut bytes, 2, 2);
            e.set_color(png::ColorType::Rgb);
            e.set_depth(png::BitDepth::Eight);
            let mut w = e.write_header().unwrap();
            w.write_image_data(&[255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255])
                .unwrap();
        }
        let p = decode(&bytes, 4096).expect("decodes");
        assert_eq!((p.width, p.height), (2, 2));
        assert_eq!(&p.rgba[..4], &[255, 0, 0, 255]);
        let small = decode(&bytes, 1).expect("decodes");
        assert_eq!((small.width, small.height), (1, 1));
        assert_eq!(small.rgba, vec![128, 128, 128, 255], "the average");
        assert!(decode(b"not a picture", 64).is_none());
    }

    #[test]
    fn decodes_webp_and_gif() {
        let rgba = [255, 0, 0, 255, 0, 255, 0, 255];
        let mut webp = Vec::new();
        let e = image_webp::WebPEncoder::new(&mut webp);
        e.encode(&rgba, 2, 1, image_webp::ColorType::Rgba8)
            .expect("encodes");
        let p = decode(&webp, 64).expect("a WebP");
        assert_eq!((p.width, p.height, &p.rgba[..]), (2, 1, &rgba[..]));

        // A frame that is only a part of the picture, and one past its edge.
        for (left, want) in [(1, [0, 0, 0, 0, 9, 8, 7, 255]), (5, [0; 8])] {
            let mut gif = Vec::new();
            let mut e = gif::Encoder::new(&mut gif, 2, 1, &[9, 8, 7]).expect("a header");
            let mut f = gif::Frame::from_indexed_pixels(1, 1, [0u8].to_vec(), None);
            f.left = left;
            e.write_frame(&f).expect("a frame");
            drop(e);
            let p = decode(&gif, 64);
            // A decoder may refuse the second.
            if let Some(p) = p.or_else(|| (left == 1).then(|| panic!("a GIF"))) {
                assert_eq!((p.width, p.height, &p.rgba[..]), (2, 1, &want[..]));
            }
        }
        for broken in [&webp[..20], b"GIF89a", b"RIFF"] {
            assert!(decode(broken, 64).is_none());
        }
    }

    #[test]
    fn mipmaps_go_down_to_a_pixel() {
        let p = |width, height| Pixels {
            width,
            height,
            rgba: vec![7; (width * height * 4) as usize],
        };
        let sizes = |p| -> Vec<(u32, u32)> {
            let all = mipmaps(p);
            all.iter().map(|p| (p.width, p.height)).collect()
        };
        assert_eq!(sizes(p(5, 2)), [(5, 2), (2, 1), (1, 1)]);
        assert_eq!(sizes(p(1, 1)), [(1, 1)]);
    }

    /// Without reading its pixels, which here aren't even there.
    #[test]
    fn refuses_a_picture_that_would_fill_the_memory() {
        let mut png = Vec::new();
        let mut e = png::Encoder::new(&mut png, 60_000, 60_000);
        e.set_color(png::ColorType::Grayscale);
        drop(e.write_header().expect("a header"));
        assert!(png.starts_with(b"\x89PNG"));
        assert!(decode(&png, 4096).is_none());
        assert!(fits(16_384, 16_384), "a big photo is fine");
        assert!(!fits(u32::MAX, u32::MAX));
    }
}
