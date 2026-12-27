//! What layout and the engine produce and the renderer draws, in logical
//! pixels and sRGB colors.

use bytemuck::{Pod, Zeroable};
use std::borrow::Cow;

/// One rounded, optionally gradient-filled and shadowed box, as the GPU sees it.
///
/// `ruvi-build` emits these as constants; state changes patch single fields.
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
    /// Length 0 is all of it; 2 to 5 is a line across the box, and 6 to 8 a
    /// gradient to the right, the bottom right and the bottom left. From 9 on
    /// it is 8 and a bit for each corner that is round (from the top left,
    /// clockwise), 16 to 48 for such a gradient, and 64 for a dashed border or
    /// 128 for a dotted one. In a layout's boxes, the start is how much the
    /// box is faded instead, which a picture's box keeps when drawn.
    pub extra: [f32; 4],
}

impl BoxInstance {
    /// Leaves `show` (0 to 1) of it.
    pub(crate) fn fade(&mut self, show: f32) {
        for c in [
            &mut self.bg_color_start,
            &mut self.bg_color_end,
            &mut self.shadow_color,
            &mut self.border_color,
        ] {
            c[3] *= show;
        }
        if self.extra[3] == 0.0 || self.extra[3] > 8.5 {
            self.extra[2] = 1.0 - (1.0 - self.extra[2]) * show;
        }
    }

    /// The corners that are round, a bit for each, if not all are.
    pub(crate) fn corners(&self) -> Option<u8> {
        let some = (self.extra[3] - 8.0).max(0.0) as u8;
        (self.extra[3] > 8.5 && some & 15 != 15).then_some(some & 15)
    }

    pub fn bounds(&self) -> Rect {
        Rect::new(self.rect[0], self.rect[1], self.rect[2], self.rect[3])
    }
}

/// How the lines of a label are set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// 0: at the left of the width it wraps at, 1: centered, 2: at the right,
    /// 3: from side to side.
    pub align: u8,
    /// The height of a line, in font sizes.
    pub leading: f32,
    /// `line-clamp`: the most lines shown, the last ending in "…". 0: all.
    pub lines: u8,
    pub underline: bool,
    pub strike: bool,
}

impl Look {
    pub const PLAIN: Look = Look {
        align: 0,
        leading: LINE,
        lines: 0,
        underline: false,
        strike: false,
    };

    /// How far from the left a line `w` wide starts in a label that wraps at `wrap`.
    #[doc(hidden)]
    pub fn indent(&self, wrap: f32, w: f32) -> f32 {
        (wrap - w).max(0.0) * (self.align % 3) as f32 / 2.0
    }
}

impl Default for Look {
    fn default() -> Self {
        Self::PLAIN
    }
}

/// The height of a line of text, in font sizes, unless it says otherwise.
pub const LINE: f32 = 1.3;

/// Added to a weight for slanted text.
pub const ITALIC: u32 = 2000;

/// How much further apart the letters are than usual, in font sizes. A weight
/// has 4000 more for the first of these, 8000 for the second, and so on.
pub const TRACKING: [f32; 5] = [-0.05, -0.025, 0.025, 0.05, 0.1];

/// `weight` without what [`TRACKING`] adds to it, and that.
pub(crate) fn tracked(weight: u32) -> (u32, f32) {
    let weight = weight % NAMED;
    let spaced = (weight / 4000) as usize;
    let by = spaced.checked_sub(1).and_then(|k| TRACKING.get(k));
    (weight % 4000, by.copied().unwrap_or(0.0))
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
pub const MONO: u32 = 1000;

/// Added to a label's weight for the first font of the app's own names, like
/// `font-title`; twice that for the second, and so on.
pub const NAMED: u32 = 32_000;

/// Colors parts of a text, given as byte ranges: `<text highlight="…">`.
/// What it leaves out has the label's own color.
#[derive(Clone, Copy, Debug)]
pub struct Highlight(pub fn(&str) -> Vec<Colored>);

/// A part of a text, in bytes, and its color.
pub type Colored = (std::ops::Range<usize>, [f32; 4]);

impl Highlight {
    /// Another number for each one, and after each change of the theme: its
    /// colors may be other ones then.
    pub(crate) fn id(self) -> usize {
        self.0 as usize ^ (crate::theme::stamp() as usize).wrapping_mul(0x9E37_79B1)
    }
}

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
    /// with the font of the icons (`<icon>`), [`MONO`] more with the monospace
    /// font, and [`NAMED`] more with one that the app gave a name.
    pub weight: u32,
    /// sRGB color.
    pub color: [f32; 4],
    /// Glyphs outside this rectangle are not drawn. `None` clips to the window.
    pub clip: Option<Rect>,
    /// Extra scale applied when drawing (press and hover animations); 1.0 normally.
    pub scale: f32,
    /// Width it wraps at, in logical pixels; 0 for one line (still broken
    /// at `\n`). Set by layout.
    pub wrap: f32,
    /// Where its lines are in `wrap`, how far apart, and what is drawn over them.
    pub look: Look,
    /// `truncate`: one line. Where it does not fit, `wrap` is what it gets,
    /// as a negative number, and it ends in "…".
    pub cut: bool,
    pub highlight: Option<Highlight>,
}

/// All that is drawn of it.
impl std::hash::Hash for TextLabel {
    fn hash<H: std::hash::Hasher>(&self, to: &mut H) {
        let clip = self.clip.map(|c| [c.x, c.y, c.w, c.h].map(f32::to_bits));
        let place = [self.x, self.y, self.size, self.scale, self.wrap].map(f32::to_bits);
        self.text.hash(to);
        (place, self.color.map(f32::to_bits), clip).hash(to);
        let look = (
            self.look.align,
            self.look.leading.to_bits(),
            self.look.lines,
        );
        let highlight = self.highlight.map(Highlight::id);
        (self.weight, look, self.cut, highlight).hash(to);
    }
}
