//! Reading a drawn frame back from the GPU, for screenshots.

use super::{Frame, Renderer};
use crate::Error;

/// An RGBA8 image read back from the GPU, see `Renderer::capture`.
pub(crate) struct Image {
    pub width: u32,
    pub height: u32,
    /// Row-major RGBA, 4 bytes a pixel, no padding.
    pub rgba: Vec<u8>,
}

impl Image {
    /// Writes the image as a PNG, or as a binary PPM (without alpha) if
    /// `path` ends in `.ppm`.
    pub fn write(&self, path: impl AsRef<std::path::Path>) -> Result<(), Error> {
        let path = path.as_ref();
        if path.extension().is_none_or(|e| e != "ppm") {
            let file = std::io::BufWriter::new(std::fs::File::create(path)?);
            let mut png = png::Encoder::new(file, self.width, self.height);
            png.set_color(png::ColorType::Rgba);
            png.set_depth(png::BitDepth::Eight);
            let mut to = png.write_header().map_err(std::io::Error::other)?;
            to.write_image_data(&self.rgba)
                .map_err(std::io::Error::other)?;
            to.finish().map_err(std::io::Error::other)?;
            return Ok(());
        }
        let mut out = format!("P6\n{} {}\n255\n", self.width, self.height).into_bytes();
        out.reserve(self.rgba.len() / 4 * 3);
        for px in self.rgba.as_chunks::<4>().0 {
            out.extend_from_slice(&px[..3]);
        }
        std::fs::write(path, out)?;
        Ok(())
    }
}

impl Renderer {
    /// Something to draw on when there is no window.
    pub fn target(&self) -> wgpu::Texture {
        let (w, h) = (self.config.width, self.config.height);
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ruvi capture"),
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
        })
    }

    /// Waits until the GPU has done all it was given. A driver with a fault may
    /// never finish, and then this is an error instead of a program that hangs.
    fn wait(&self) -> Result<(), Error> {
        let done = self.device.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: Some(std::time::Duration::from_secs(60)),
        });
        done.map(|_| ()).map_err(|e| Error::Lost(e.to_string()))
    }

    /// Draws `frame` on `to` and waits for the GPU to finish, for measuring.
    pub fn draw_and_wait(&mut self, frame: &Frame, to: &wgpu::Texture) -> Result<(), Error> {
        let view = to.create_view(&Default::default());
        self.draw(frame, &view)?;
        self.wait()?;
        Ok(())
    }

    /// Draws one frame off-screen and reads it back, for screenshots and tests.
    pub fn capture(&mut self, frame: &Frame) -> Result<Image, Error> {
        let (w, h) = (self.config.width, self.config.height);
        let texture = self.target();
        let view = texture.create_view(&Default::default());
        self.draw(frame, &view)?;

        let row = (w * 4).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ruvi capture"),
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
        self.wait()?;
        rx.recv().map_err(|_| Error::OutOfMemory)?.map_err(|e| {
            Error::Io(std::io::Error::other(format!(
                "could not read the frame back: {e}"
            )))
        })?;

        let data = buf.slice(..).get_mapped_range();
        let data = data.map_err(|e| Error::Io(std::io::Error::other(e.to_string())))?;
        let bgra = matches!(
            self.config.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            let line = &data[(y * row) as usize..(y * row + w * 4) as usize];
            for p in line.as_chunks::<4>().0 {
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
}
