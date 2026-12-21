//! Pictures for `<img>`: PNG and JPEG decoding, and drawing them as
//! textured quads between the boxes, in document order.
//!
//! A `src="file.png"` picture is embedded in the app by the generated code;
//! a `:src` path is read the first time it is shown. Either way it is
//! decoded once, with a mipmap chain so small thumbnails of big pictures
//! stay smooth, and kept on the GPU while it is in use.

use crate::BoxInstance;
use std::borrow::Cow;
use std::collections::HashMap;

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

/// Decodes a PNG or JPEG, shrunk to at most `max` pixels a side.
pub(crate) fn decode(bytes: &[u8], max: u32) -> Option<Pixels> {
    let p = if bytes.starts_with(b"\x89PNG") {
        decode_png(bytes)?
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        decode_jpeg(bytes)?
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
    let mut buf = vec![0; r.output_buffer_size()?];
    let info = r.next_frame(&mut buf).ok()?;
    buf.truncate(info.buffer_size());
    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf
            .chunks_exact(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => buf
            .chunks_exact(2)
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

fn decode_jpeg(bytes: &[u8]) -> Option<Pixels> {
    let mut d = jpeg_decoder::Decoder::new(bytes);
    let px = d.decode().ok()?;
    let info = d.info()?;
    let rgba = match info.pixel_format {
        jpeg_decoder::PixelFormat::RGB24 => px
            .chunks_exact(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        jpeg_decoder::PixelFormat::L8 => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        jpeg_decoder::PixelFormat::L16 => px
            .chunks_exact(2)
            .flat_map(|c| [c[0], c[0], c[0], 255])
            .collect(),
        jpeg_decoder::PixelFormat::CMYK32 => px
            .chunks_exact(4)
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
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let at = |x: u32, y: u32, c: usize| {
        let x = x.min(p.width - 1);
        let y = y.min(p.height - 1);
        p.rgba[((y * p.width + x) * 4) as usize + c] as u32
    };
    for y in 0..h {
        for x in 0..w {
            for c in 0..4 {
                let s = at(2 * x, 2 * y, c)
                    + at(2 * x + 1, 2 * y, c)
                    + at(2 * x, 2 * y + 1, c)
                    + at(2 * x + 1, 2 * y + 1, c);
                rgba[((y * w + x) * 4) as usize + c] = ((s + 2) / 4) as u8;
            }
        }
    }
    Pixels {
        width: w,
        height: h,
        rgba,
    }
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
    /// None: it could not be read or decoded; not tried again.
    loaded: HashMap<Key, Option<Texture>>,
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
    ) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rui image"),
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
            label: Some("rui image shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/image.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("rui images"),
            bind_group_layouts: &[globals, &layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("rui images"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Instance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4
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
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("rui image"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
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
            let bytes: Option<Cow<[u8]>> = match &src {
                ImageSrc::Bytes(b) => Some(Cow::Borrowed(b)),
                ImageSrc::Path(p) => std::fs::read(p.as_ref()).ok().map(Cow::Owned),
            };
            let max = device.limits().max_texture_dimension_2d.min(4096);
            let tex = bytes
                .and_then(|b| decode(&b, max))
                .map(|p| self.upload(device, queue, &p));
            self.loaded.insert(key.clone(), tex);
            self.forget_unused();
        }
        if let Some(Some(t)) = self.loaded.get_mut(&key) {
            t.last_used = self.frame_no;
            self.frame.insert(index, (key, fit));
        }
    }

    /// Drops pictures from paths not shown for a while once there are many.
    fn forget_unused(&mut self) {
        if self.loaded.len() <= 64 {
            return;
        }
        let now = self.frame_no;
        self.loaded.retain(|k, t| {
            matches!(k, Key::Bytes(..)) || t.as_ref().is_some_and(|t| t.last_used + 600 > now)
        });
    }

    fn upload(&self, device: &wgpu::Device, queue: &wgpu::Queue, p: &Pixels) -> Texture {
        let levels = 32 - p.width.max(p.height).leading_zeros();
        let format = if self.srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("rui image"),
            size: wgpu::Extent3d {
                width: p.width,
                height: p.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let mut level = None;
        for mip in 0..levels {
            let cur = match &level {
                None => p,
                Some(l) => l,
            };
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
            if mip + 1 < levels {
                level = Some(half(cur));
            }
        }
        let view = texture.create_view(&Default::default());
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rui image"),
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

    /// Whether box `index` shows a picture this frame.
    pub(crate) fn has(&self, index: usize) -> bool {
        !self.frame.is_empty() && self.frame.contains_key(&index)
    }

    /// Queues box `index`'s picture, drawn at `b` (physical pixels). Returns
    /// its instance number.
    pub(crate) fn push(&mut self, index: usize, b: &BoxInstance) -> Option<usize> {
        let (key, fit) = self.frame.get(&index)?;
        let t = self.loaded.get(key)?.as_ref()?;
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
            style: [b.style[0], b.extra[1], 1.0, 0.0],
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
        let Some(Some(t)) = self.order.get(k).and_then(|key| self.loaded.get(key)) else {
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

fn instance_buf(device: &wgpu::Device, cap: usize) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("rui images"),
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
}
