//! Fonts and shaped text: finding the system's fonts, picking weights, and
//! keeping shaped labels from frame to frame.

use crate::edit::Geometry;
use crate::TextLabel;
use glyphon::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight};
use std::collections::HashMap;

fn style(weights: &[u16], size: f32, weight: u16, wrap: f32, center: bool) -> Style {
    let weight = snap_weight(weights, weight);
    (size.to_bits(), weight, wrap.to_bits(), center && wrap > 0.0)
}

/// One label's shape and size in logical pixels.
pub(super) struct Shaped {
    pub buffer: Buffer,
    pub width: f32,
    pub height: f32,
    /// The [`Text::pass`] it was last measured or drawn in.
    last_used: u64,
}

/// Font size (as bits), weight, wrap width (as bits), and whether centered.
type Style = (u32, u16, u32, bool);

/// The fonts, and every text shaped with them lately.
pub(super) struct Text {
    pub system: FontSystem,
    /// Weights the sans-serif family really has, ascending.
    weights: Vec<u16>,
    /// By style, then by content.
    cache: HashMap<Style, HashMap<String, Shaped>>,
    /// Counts the layouts drawn so far.
    pass: u64,
    /// Something was measured since the last frame: a layout ran.
    measured: bool,
}

impl Text {
    pub fn new() -> Self {
        let mut system = font_system();
        pick_sans_family(&mut system);
        Self {
            weights: sans_weights(&system),
            system,
            cache: HashMap::new(),
            pass: 1,
            measured: false,
        }
    }

    /// Ends a frame. After a new layout, forgets the text that neither it nor
    /// the one before used. Frames without one (animations, scrolling) forget
    /// nothing: the next layout measures the same labels again, most of them
    /// off screen.
    pub fn end(&mut self) {
        if !std::mem::take(&mut self.measured) {
            return;
        }
        for by_text in self.cache.values_mut() {
            by_text.retain(|_, s| s.last_used + 1 >= self.pass);
        }
        self.cache.retain(|_, by_text| !by_text.is_empty());
        self.pass += 1;
    }

    /// `text` shaped, from the cache if it was before.
    fn shape(&mut self, text: &str, size: f32, weight: u16, wrap: f32, center: bool) -> &Shaped {
        let style = style(&self.weights, size, weight, wrap, center);
        let by_text = self.cache.entry(style).or_default();
        if !by_text.contains_key(text) {
            let shaped = shape(&mut self.system, text, size, style);
            by_text.insert(text.to_owned(), shaped);
        }
        let shaped = by_text.get_mut(text).expect("just inserted");
        shaped.last_used = self.pass;
        shaped
    }

    pub fn shape_label(&mut self, t: &TextLabel) -> &Shaped {
        self.shape(&t.text, t.size, t.weight, t.wrap, t.center)
    }
}

/// The shape of a label that [`Text::shape_label`] shaped this frame. Apart
/// from `Text`, so `system` can be borrowed while labels are drawn.
pub(super) struct ShapedLabels<'a> {
    cache: &'a HashMap<Style, HashMap<String, Shaped>>,
    weights: &'a [u16],
}

impl<'a> ShapedLabels<'a> {
    pub fn get(&self, t: &TextLabel) -> &'a Shaped {
        let style = style(self.weights, t.size, t.weight, t.wrap, t.center);
        &self.cache[&style][t.text.as_ref()]
    }
}

impl Text {
    /// The font system, and the labels shaped this frame.
    pub fn split(&mut self) -> (&mut FontSystem, ShapedLabels<'_>) {
        let labels = ShapedLabels {
            cache: &self.cache,
            weights: &self.weights,
        };
        (&mut self.system, labels)
    }
}

impl crate::engine::Fonts for Text {
    fn measure(&mut self, text: &str, size: f32, weight: u16, wrap: f32) -> [f32; 2] {
        self.measured = true;
        let s = self.shape(text, size, weight, wrap, false);
        [s.width, s.height]
    }

    fn geometry(&mut self, t: &TextLabel) -> Geometry {
        Geometry::of(&self.shape_label(t).buffer, &t.text, t.size)
    }
}

/// `weight` is one the family has, or 0 for the icon font (`<icon>`).
fn shape(
    fonts: &mut FontSystem,
    text: &str,
    size: f32,
    (_, weight, wrap, center): Style,
) -> Shaped {
    let wrap = f32::from_bits(wrap);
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
    if center {
        for line in &mut buffer.lines {
            line.set_align(Some(glyphon::cosmic_text::Align::Center));
        }
    }
    buffer.shape_until_scroll(fonts, false);
    let width = buffer.layout_runs().map(|r| r.line_w).fold(0.0, f32::max);
    let height = buffer
        .layout_runs()
        .last()
        .map_or(size * 1.3, |r| r.line_top + r.line_height);
    Shaped {
        buffer,
        width,
        height,
        last_used: 0,
    }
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

/// Font Awesome 4.7 (SIL OFL 1.1); see `assets/ICONS-LICENSE.md`.
const ICON_FONT: &[u8] = include_bytes!("../../assets/icons.ttf");
const ICON_FAMILY: &str = "FontAwesome";

/// The system fonts, indexed but not loaded.
///
/// `FontSystem::new()` also fully loads every monospace font on the system, on
/// a thread pool with one thread per core, which rui never uses. Building the
/// index here and clearing the monospace flag skips both: fonts are read only
/// when text first needs them.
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
    use super::{snap_weight, Text};
    use crate::engine::Fonts;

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

    #[test]
    fn text_off_screen_stays_shaped_through_an_animation() {
        // Icons: the one font every machine has.
        let mut t = Text::new();
        let lay_out = |t: &mut Text, labels: &[&str]| {
            for l in labels {
                t.measure(l, 14.0, 0, 0.0);
            }
        };
        let kept = |t: &Text| t.cache.values().map(|c| c.len()).sum::<usize>();
        lay_out(&mut t, &["\u{f067}", "\u{f00c}"]);
        for _ in 0..10 {
            t.end();
        }
        assert_eq!(kept(&t), 2, "nothing drawn, no new layout");
        for _ in 0..3 {
            lay_out(&mut t, &["\u{f067}"]);
            t.end();
        }
        assert_eq!(kept(&t), 1, "the layouts since don't use the other");
    }
}
