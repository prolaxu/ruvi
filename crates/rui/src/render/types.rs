//! What layout and the engine produce and the renderer draws, in logical
//! pixels and sRGB colors.

use bytemuck::{Pod, Zeroable};
use std::borrow::Cow;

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
    /// `[border width, clip corner radius, arc start, arc length]`, the arc in
    /// turns, clockwise from the top: only that part of the border is drawn.
    /// Length 0 is all of it. In a layout's boxes, the start is how much the
    /// box is faded instead, which a picture's box keeps when drawn.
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

/// Added to a label's weight for the monospace font: 1400 is normal, 1700 bold.
pub const MONO: u16 = 1000;

/// Colors parts of a text, given as byte ranges: `<text highlight="…">`.
/// What it leaves out has the label's own color.
#[derive(Clone, Copy, Debug)]
pub struct Highlight(pub fn(&str) -> Vec<Colored>);

/// A part of a text, in bytes, and its color.
pub type Colored = (std::ops::Range<usize>, [f32; 4]);

impl PartialEq for Highlight {
    fn eq(&self, other: &Self) -> bool {
        self.0 as usize == other.0 as usize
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
    /// with the built-in icon font (`<icon>`), and [`MONO`] more with the
    /// monospace font.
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
    /// Its lines are centered in `wrap` instead of starting at the left.
    pub center: bool,
    /// `truncate`: one line. Where it does not fit, `wrap` is what it gets,
    /// as a negative number, and it ends in "…".
    pub cut: bool,
    pub highlight: Option<Highlight>,
}
