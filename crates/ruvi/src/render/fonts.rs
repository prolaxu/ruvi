//! Fonts and shaped text: finding the system's fonts, picking weights, and
//! keeping shaped labels from frame to frame.

use crate::edit::{line_starts, Geometry};
use crate::{Highlight, Look, TextLabel, ITALIC, MONO, NAMED};
use glyphon::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight};
use std::borrow::Cow;
use std::collections::HashMap;

/// The weights a machine has.
struct Weights {
    sans: Vec<u16>,
    mono: Vec<u16>,
    /// Of the fonts that the app gave a name, in their order.
    named: Vec<Vec<u16>>,
}

impl Weights {
    /// `named`: how many the app gave a name.
    fn of(system: &FontSystem, named: u32) -> Self {
        let own = |n| weights_of(system, &Family::Name(&named_family(n)));
        Self {
            sans: weights_of(system, &Family::SansSerif),
            mono: weights_of(system, &Family::Monospace),
            named: (1..=named).map(own).collect(),
        }
    }

    /// `want` with a weight that its font has, and all else that is in it.
    fn snap(&self, want: u32) -> u32 {
        let has = match (want / NAMED, want % ITALIC >= MONO) {
            (0, true) => &self.mono,
            (0, false) => &self.sans,
            (n, _) => self.named.get(n as usize - 1).unwrap_or(&self.sans),
        };
        let weight = want % MONO;
        want - weight + u32::from(snap_weight(has, weight as u16))
    }
}

fn style(
    weights: &Weights,
    size: f32,
    weight: u32,
    wrap: f32,
    look: Look,
    highlight: Option<Highlight>,
) -> Style {
    (
        size.to_bits(),
        weights.snap(weight),
        wrap.to_bits(),
        if wrap > 0.0 { look.align } else { 0 },
        (
            look.leading.to_bits(),
            if wrap > 0.0 { look.lines } else { 0 },
        ),
        highlight.map_or(0, Highlight::id),
    )
}

/// One label's shape and size in logical pixels.
pub(super) struct Shaped {
    pub buffer: Buffer,
    pub width: f32,
    pub height: f32,
    /// The [`Text::pass`] it was last measured or drawn in.
    last_used: u64,
}

/// Font size (as bits), weight, wrap width (as bits), alignment, line height
/// (as bits) and most lines, and what colors it.
type Style = (u32, u32, u32, u8, (u32, u8), usize);

/// The fonts, and every text shaped with them lately.
pub(super) struct Text {
    pub system: FontSystem,
    /// Those the families really have, ascending.
    weights: Weights,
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
        pick_families(&mut system);
        Self {
            weights: Weights::of(&system, 0),
            system,
            cache: HashMap::new(),
            pass: 1,
            measured: false,
        }
    }

    /// Takes the icons of `<icon name="...">`, drawn as text with weight 0.
    pub fn use_icons(&mut self, font: &'static [u8]) {
        if font.is_empty() {
            return;
        }
        let db = self.system.db_mut();
        // Another version of it may be installed, with other icons.
        let same =
            |f: &&glyphon::fontdb::FaceInfo| f.families.iter().any(|(name, _)| name == ICON_FAMILY);
        let others: Vec<_> = db.faces().filter(same).map(|f| f.id).collect();
        others.into_iter().for_each(|id| db.remove_face(id));
        // Read from the binary, not copied to the heap.
        db.load_font_source(glyphon::fontdb::Source::Binary(std::sync::Arc::new(font)));
        self.cache.clear();
    }

    /// Takes the app's own fonts for `font-sans`, `font-mono` and its other
    /// names. Letters they don't have still come from the system's.
    pub fn use_own(&mut self, fonts: &'static [crate::theme::Font]) {
        if fonts.is_empty() {
            return;
        }
        let mut own = Vec::new();
        let mut named = 0;
        for font in fonts.iter().filter(|f| f.adds >= NAMED) {
            named = named.max(font.adds / NAMED);
            use_named(self.system.db_mut(), font);
        }
        for mono in [false, true] {
            let db = self.system.db_mut();
            let before = own.len();
            let adds = if mono { MONO } else { 0 };
            for font in fonts.iter().filter(|f| f.adds == adds) {
                // Read from the binary, not copied to the heap.
                let data = std::sync::Arc::new(font.data);
                own.extend(db.load_font_source(glyphon::fontdb::Source::Binary(data)));
            }
            let first = own
                .get(before)
                .and_then(|id| db.face(*id)?.families.first());
            let Some((family, _)) = first.cloned() else {
                continue;
            };
            // Not mixed with another version of it that is installed.
            let same = |f: &&glyphon::fontdb::FaceInfo| {
                !own.contains(&f.id) && f.families.iter().any(|(n, _)| *n == family)
            };
            let installed: Vec<_> = db.faces().filter(same).map(|f| f.id).collect();
            installed.into_iter().for_each(|id| db.remove_face(id));
            match mono {
                true => db.set_monospace_family(family),
                false => db.set_sans_serif_family(family),
            }
        }
        self.weights = Weights::of(&self.system, named);
        self.cache.clear();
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
    fn shape(
        &mut self,
        text: &str,
        size: f32,
        weight: u32,
        wrap: f32,
        look: Look,
        highlight: Option<Highlight>,
    ) -> &Shaped {
        let style = style(&self.weights, size, weight, wrap, look, highlight);
        let by_text = self.cache.entry(style).or_default();
        if !by_text.contains_key(text) {
            let mut shaped = shape(&mut self.system, text, size, style, highlight);
            if wrap < 0.0 && (shaped.width > 0.5 - wrap || text.contains('\n')) {
                let dots = shape(&mut self.system, "…", size, style, None).width;
                let short = cut(&shaped.buffer, text, -wrap - dots);
                shaped = shape(&mut self.system, &short, size, style, highlight);
            } else if let Some(end) = clamped(&shaped.buffer, text, style.4 .1) {
                // Back from the end of the last line until "…" fits too.
                let mut short = text[..end].trim_end();
                loop {
                    let cut = format!("{short}…");
                    shaped = shape(&mut self.system, &cut, size, style, highlight);
                    let lines = shaped.buffer.layout_runs().count();
                    if lines <= style.4 .1 as usize || short.is_empty() {
                        break;
                    }
                    let last = short.char_indices().last().map_or(0, |(i, _)| i);
                    short = short[..last].trim_end();
                }
            }
            by_text.insert(text.to_owned(), shaped);
        }
        let shaped = by_text.get_mut(text).expect("just inserted");
        shaped.last_used = self.pass;
        shaped
    }

    pub fn shape_label(&mut self, t: &TextLabel) -> &Shaped {
        self.shape(&t.text, t.size, t.weight, t.wrap, t.look, t.highlight)
    }
}

/// The shape of a label that [`Text::shape_label`] shaped this frame. Apart
/// from `Text`, so `system` can be borrowed while labels are drawn.
pub(super) struct ShapedLabels<'a> {
    cache: &'a HashMap<Style, HashMap<String, Shaped>>,
    weights: &'a Weights,
}

impl<'a> ShapedLabels<'a> {
    pub fn get(&self, t: &TextLabel) -> &'a Shaped {
        let style = style(self.weights, t.size, t.weight, t.wrap, t.look, t.highlight);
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
    fn measure(&mut self, text: &str, size: f32, weight: u32, wrap: f32) -> [f32; 2] {
        self.measured = true;
        let s = self.shape(text, size, weight, wrap, Look::PLAIN, None);
        [s.width, s.height]
    }

    fn geometry(&mut self, t: &TextLabel) -> Geometry {
        Geometry::of(&self.shape_label(t).buffer, &t.text, t.size)
    }
}

/// A font size or line height that can be shaped: cosmic-text panics at 0,
/// and a letter of many thousand pixels takes gigabytes to draw.
fn drawable(size: f32) -> f32 {
    if size.is_nan() {
        return 0.01;
    }
    size.clamp(0.01, 4000.0)
}

/// `text` without the characters that end a paragraph but not a line: in one
/// line, cosmic-text panics if text on the other side of them runs the other
/// way. Spaces as many bytes long take their place.
fn one_way(text: &str) -> Cow<'_, str> {
    const ENDS: [char; 5] = ['\u{2029}', '\u{85}', '\u{1c}', '\u{1d}', '\u{1e}'];
    if !text.contains(ENDS) {
        return text.into();
    }
    let space = |c| match c {
        '\u{2029}' => '\u{2002}',
        '\u{85}' => '\u{a0}',
        '\u{1c}'..='\u{1e}' => ' ',
        c => c,
    };
    text.chars().map(space).collect()
}

/// `weight` is one the family has, or 0 for the icon font (`<icon>`).
fn shape(
    fonts: &mut FontSystem,
    text: &str,
    size: f32,
    (_, weight, wrap, align, (leading, _), _): Style,
    highlight: Option<Highlight>,
) -> Shaped {
    let wrap = f32::from_bits(wrap);
    let text = &*one_way(text);
    let size = drawable(size);
    let line = drawable(size * f32::from_bits(leading));
    let mut buffer = Buffer::new(fonts, Metrics::new(size, line));
    // A little slack so text measured at width w fits again in w.
    let width = (wrap > 0.0).then_some(wrap + 0.5);
    buffer.set_size(width, None);
    let named = named_family(weight / NAMED);
    let (weight, spaced) = super::types::tracked(weight);
    let slant = match weight >= ITALIC {
        true => glyphon::Style::Italic,
        false => glyphon::Style::Normal,
    };
    // Weight 0 is the icon font (`<icon>`).
    let family = match (weight, named.is_empty()) {
        (0, _) => Family::Name(ICON_FAMILY),
        (_, false) => Family::Name(&named),
        _ if weight % ITALIC >= MONO => Family::Monospace,
        _ => Family::SansSerif,
    };
    let attrs = Attrs::new().family(family).style(slant);
    let attrs = match weight % MONO {
        0 => attrs,
        w => attrs.weight(Weight(w as u16)),
    };
    let attrs = match spaced == 0.0 {
        true => attrs,
        false => attrs.letter_spacing(spaced),
    };
    let align = match align {
        0 => None,
        1 => Some(glyphon::cosmic_text::Align::Center),
        3 => Some(glyphon::cosmic_text::Align::Justified),
        _ => Some(glyphon::cosmic_text::Align::Right),
    };
    match highlight.map(|f| spans(text, (f.0)(text))) {
        Some(spans) => {
            let spans = spans.into_iter().map(|(t, c)| match c {
                Some(c) => (t, attrs.clone().color(color(crate::theme::now(c)))),
                None => (t, attrs.clone()),
            });
            buffer.set_rich_text(spans, &attrs, Shaping::Advanced, align);
        }
        None => buffer.set_text(text, &attrs, Shaping::Advanced, align),
    }
    buffer.shape_until_scroll(fonts, false);
    let width = buffer.layout_runs().map(|r| r.line_w).fold(0.0, f32::max);
    let height = buffer
        .layout_runs()
        .last()
        .map_or(line, |r| r.line_top + r.line_height);
    Shaped {
        buffer,
        width,
        height,
        last_used: 0,
    }
}

/// Where the `most`th line of `text` ends, if there are more; 0: no limit.
fn clamped(buffer: &Buffer, text: &str, most: u8) -> Option<usize> {
    let mut runs = buffer.layout_runs().skip((most as usize).checked_sub(1)?);
    let last = runs.next()?;
    runs.next()?;
    // Glyphs count from the start of their paragraph.
    let (before, _) = line_starts(text).nth(last.line_i)?;
    let end = last.glyphs.iter().map(|g| g.end).max().unwrap_or(0);
    Some((before + end).min(text.len())).filter(|&e| text.is_char_boundary(e))
}

/// As much of the first line of `text` as fits in `room`, and "…".
fn cut(buffer: &Buffer, text: &str, room: f32) -> String {
    let line = text.lines().next().unwrap_or("");
    let glyphs = buffer.layout_runs().next().map_or(&[][..], |r| r.glyphs);
    let over = glyphs.iter().filter(|g| g.x + g.w > room).map(|g| g.start);
    let end = over.min().unwrap_or(line.len());
    line.get(..end).unwrap_or("").trim_end().to_string() + "…"
}

/// All of `text` in order, in parts: each with its color, if it has one.
/// Ranges that overlap an earlier one or cut a character in two are left out.
fn spans(
    text: &str,
    mut colors: Vec<(std::ops::Range<usize>, [f32; 4])>,
) -> Vec<(&str, Option<[f32; 4]>)> {
    colors.sort_by_key(|(r, _)| r.start);
    let mut out = Vec::with_capacity(colors.len() * 2 + 1);
    let mut at = 0;
    for (r, c) in colors {
        let Some(part) = text
            .get(r.clone())
            .filter(|p| r.start >= at && !p.is_empty())
        else {
            continue;
        };
        if r.start > at {
            out.push((&text[at..r.start], None));
        }
        out.push((part, Some(c)));
        at = r.end;
    }
    if at < text.len() || out.is_empty() {
        out.push((&text[at..], None));
    }
    out
}

fn color(c: [f32; 4]) -> glyphon::Color {
    let [r, g, b, a] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    glyphon::Color::rgba(r, g, b, a)
}

/// Monospace families to use, best first.
const MONO_FAMILIES: &[&str] = &[
    "JetBrains Mono",
    "Fira Code",
    "Cascadia Code",
    "Source Code Pro",
    "Noto Sans Mono",
    "DejaVu Sans Mono",
    "Ubuntu Mono",
    "Liberation Mono",
    "FreeMono",
    "Menlo",
    "Consolas",
    "Droid Sans Mono",
    "Courier New",
];

/// Sans-serif families to use, best first. cosmic-text's own default may not
/// be installed, which makes each weight fall back to an unrelated font.
const SANS_FAMILIES: &[&str] = &[
    "Inter",
    // What Windows, macOS and iOS use themselves, or close to it.
    "Segoe UI",
    "Helvetica Neue",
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

/// What the font with the icons is called, whole or cut to those of the app.
const ICON_FAMILY: &str = "FontAwesome";

/// What the `n`th font that the app gave a name is called here, whatever its
/// files say: two names can have the same one, in other weights.
fn named_family(n: u32) -> String {
    match n {
        0 => String::new(),
        n => format!("ruvi's {n}"),
    }
}

/// Loads `font` under the name that text asks for it by. All that its files
/// can differ in is how bold and how slanted they are.
fn use_named(db: &mut glyphon::fontdb::Database, font: &crate::theme::Font) {
    use glyphon::fontdb::{Language, Source, Stretch, Style};
    let family = named_family(font.adds / NAMED);
    let has_upright = |db: &glyphon::fontdb::Database| {
        db.faces()
            .any(|f| f.style == Style::Normal && f.families.iter().any(|(n, _)| *n == family))
    };
    // Read from the binary, not copied to the heap.
    let data = std::sync::Arc::new(font.data);
    for id in db.load_font_source(Source::Binary(data)) {
        let Some(mut face) = db.face(id).cloned() else {
            continue;
        };
        db.remove_face(id);
        face.families = vec![(family.clone(), Language::English_UnitedStates)];
        face.stretch = Stretch::Normal;
        db.push_face_info(face);
    }
    // One that is only slanted is what the text gets that doesn't ask for it.
    if !has_upright(db) {
        let slanted = db
            .faces()
            .filter(|f| f.families.iter().any(|(n, _)| *n == family));
        for mut face in slanted.cloned().collect::<Vec<_>>() {
            face.style = Style::Normal;
            db.push_face_info(face);
        }
    }
}

/// The system fonts, indexed but not loaded.
///
/// `FontSystem::new()` also fully loads every monospace font on the system, on
/// a thread pool with one thread per core, which ruvi never uses. Building the
/// index here and clearing the monospace flag skips both: fonts are read only
/// when text first needs them.
fn font_system() -> FontSystem {
    let mut scan = glyphon::fontdb::Database::new();
    scan.load_system_fonts();
    // Where phones keep them, which it doesn't know.
    match std::env::consts::OS {
        "android" => scan.load_fonts_dir("/system/fonts"),
        "ios" => scan.load_fonts_dir("/System/Library/Fonts"),
        _ => {}
    }
    #[cfg(target_family = "wasm")]
    for font in crate::web::fonts() {
        scan.load_font_source(glyphon::fontdb::Source::Binary(font));
    }
    let mut db = glyphon::fontdb::Database::new();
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

fn pick_families(fonts: &mut FontSystem) {
    let installed = |name: &str| {
        fonts
            .db()
            .faces()
            .any(|f| f.families.iter().any(|(n, _)| n == name))
    };
    let sans = SANS_FAMILIES.iter().find(|n| installed(n));
    let sans = sans.map(|n| n.to_string());
    let mono = MONO_FAMILIES.iter().find(|n| installed(n));
    // A page brings its own fonts, which may be none of these.
    #[cfg(target_family = "wasm")]
    let sans = sans.or_else(|| {
        let mut names = fonts.db().faces().filter_map(|f| f.families.first());
        let name = names.find(|(n, _)| n != ICON_FAMILY)?;
        Some(name.0.clone())
    });
    if let Some(name) = sans {
        fonts.db_mut().set_sans_serif_family(name);
    }
    if let Some(name) = mono {
        fonts.db_mut().set_monospace_family(*name);
    }
}

/// The weights installed of a family.
fn weights_of(fonts: &FontSystem, family: &glyphon::fontdb::Family<'_>) -> Vec<u16> {
    let db = fonts.db();
    let family = db.family_name(family).to_string();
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
    use super::{snap_weight, spans, Text};
    use crate::edit::Geometry;
    use crate::engine::Fonts;
    use crate::{Look, MONO, NAMED};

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

    /// A font of the website's examples.
    fn own(adds: u32, file: &str) -> crate::theme::Font {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../site/live/fonts/");
        let data = std::fs::read(format!("{folder}{file}")).expect("the font");
        crate::theme::Font {
            name: "own",
            adds,
            data: data.leak(),
        }
    }

    #[test]
    fn the_apps_own_fonts() {
        let mut t = Text::new();
        let all = vec![
            own(0, "Inter-Regular.ttf"),
            own(0, "Inter-Bold.ttf"),
            own(MONO, "JetBrainsMono-Regular.ttf"),
        ];
        t.use_own(all.leak());
        let mut used = |text: &str, weight: u32| {
            let shaped = t.shape(text, 14.0, weight, 0.0, Look::PLAIN, None);
            let runs: Vec<_> = shaped.buffer.layout_runs().collect();
            let id = runs[0].glyphs[0].font_id;
            let face = t.system.db().face(id).expect("a font");
            (face.families[0].0.clone(), face.weight.0)
        };
        assert_eq!(used("a", 400), ("Inter".into(), 400));
        assert_eq!(used("a", 600), ("Inter".into(), 700), "the nearest it has");
        assert_eq!(used("a", MONO + 400).0, "JetBrains Mono");
        // One font for both, and one that is broken.
        let mut t = Text::new();
        let file = "JetBrainsMono-Regular.ttf";
        t.use_own(vec![own(0, file), own(MONO, file)].leak());
        assert!(t.shape("a", 14.0, 400, 0.0, Look::PLAIN, None).width > 1.0);
        let broken = crate::theme::Font {
            name: "sans",
            adds: 0,
            data: b"not a font",
        };
        t.use_own(vec![broken].leak());
        assert!(t.shape("a", 14.0, 400, 0.0, Look::PLAIN, None).width > 1.0);
    }

    #[test]
    fn fonts_with_names_of_the_app() {
        let mut t = Text::new();
        // The same family as the text's, but only bold; and two weights.
        let (title, code) = (NAMED, 2 * NAMED);
        let all = vec![
            own(0, "Inter-Regular.ttf"),
            own(title, "Inter-Bold.ttf"),
            own(code, "JetBrainsMono-Regular.ttf"),
            own(code, "Inter-SemiBold.ttf"),
        ];
        t.use_own(all.leak());
        let mut used = |weight: u32| {
            let wide = t.measure("Wide", 14.0, weight, 0.0)[0].round() as i32;
            let shaped = t.shape("Wide", 14.0, weight, 0.0, Look::PLAIN, None);
            assert_eq!(shaped.width.round() as i32, wide, "drawn as measured");
            let id = shaped.buffer.layout_runs().next().unwrap().glyphs[0].font_id;
            let face = t.system.db().face(id).expect("a font");
            (face.post_script_name.clone(), wide)
        };
        let (plain, bold) = (used(400), used(title + 400));
        assert_eq!((&*plain.0, &*bold.0), ("Inter-Regular", "Inter-Bold"));
        assert_eq!(used(700).0, "Inter-Regular", "that isn't the title's");
        assert_eq!(used(title + 900), bold);
        assert!(bold.1 > plain.1, "{} {}", bold.1, plain.1);
        assert_eq!(used(code + 400).0, "JetBrainsMono-Regular");
        assert_eq!(used(code + 700).0, "Inter-SemiBold");
        // Spaced out, and slanted, which no file is.
        assert!(used(title + 400 + 5 * 4000).1 > bold.1);
        used(title + 400 + crate::ITALIC);
        // One that isn't there is as the text around it.
        used(9 * NAMED + 400);
    }

    #[test]
    fn a_long_line_ends_in_dots() {
        let mut t = Text::new();
        let full = t
            .shape("a long line of words", 14.0, 400, 0.0, Look::PLAIN, None)
            .width;
        let short = t.shape("a long line of words", 14.0, 400, -60.0, Look::PLAIN, None);
        assert!(short.width <= 60.5 && short.width > 30.0, "{}", short.width);
        assert_eq!(
            t.shape("a", 14.0, 400, -60.0, Look::PLAIN, None)
                .buffer
                .lines[0]
                .text(),
            "a"
        );
        let two = t.shape("one\ntwo", 14.0, 400, -full, Look::PLAIN, None);
        assert_eq!(
            (two.buffer.lines.len(), two.buffer.lines[0].text()),
            (1, "one…")
        );
        let tiny = t.shape("wide", 14.0, 400, -1.0, Look::PLAIN, None);
        assert_eq!(tiny.buffer.lines[0].text(), "…");
    }

    #[test]
    fn a_clamped_text_ends_in_dots_on_its_last_line() {
        let mut t = Text::new();
        let look = Look {
            lines: 2,
            ..Look::PLAIN
        };
        let long = "some words that go on for quite a few lines of this width";
        let full = t.measure(long, 14.0, 400, 90.0)[1];
        let two = t.shape(long, 14.0, 400, 90.0, look, None);
        assert!(two.height < full, "{} {full}", two.height);
        assert_eq!(two.buffer.layout_runs().count(), 2);
        assert!(two.buffer.lines[0].text().ends_with('…'));
        let short = t.shape("few", 14.0, 400, 90.0, look, None);
        assert_eq!(short.buffer.lines[0].text(), "few");
    }

    #[test]
    fn colors_split_a_text_in_parts() {
        let (red, blue) = ([1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0]);
        let all = spans(
            "a né b",
            vec![(5..6, blue), (2..5, red), (3..6, blue), (90..99, red)],
        );
        assert_eq!(
            all,
            [
                ("a ", None),
                ("né", Some(red)),
                (" ", Some(blue)),
                ("b", None)
            ]
        );
        assert_eq!(spans("é", vec![(1..2, red)]), [("é", None)]);
        assert_eq!(spans("", vec![]), [("", None)]);
    }

    #[test]
    fn text_off_screen_stays_shaped_through_an_animation() {
        // Icons: the one font every machine has.
        let mut t = Text::new();
        t.use_icons(crate::theme::ALL_ICONS);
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

    #[test]
    fn any_text_and_size_can_be_measured() {
        let mut t = Text::new();
        // Each a paragraph to the bidi algorithm, though not a line.
        for end in [
            "\u{2029}", "\u{85}", "\u{1c}", "\u{1d}", "\u{1e}", "\n", "\r",
        ] {
            t.measure(&format!("abc{end}אבג"), 14.0, 400, 0.0);
            t.measure(&format!("אבג{end}abc"), 14.0, 400, 60.0);
        }
        for size in [0.0, -3.0, f32::NAN, f32::INFINITY, 1e30] {
            let [w, h] = t.measure("text", size, 400, 0.0);
            assert!(w.is_finite() && h.is_finite(), "{size}: {w} {h}");
        }
    }

    #[test]
    fn the_caret_is_where_the_text_is() {
        let mut t = Text::new();
        let mut of = |text: &str| {
            let shaped = t.shape(text, 14.0, 400, 0.0, Look::PLAIN, None);
            Geometry::of(&shaped.buffer, text, 14.0)
        };
        for end in ["\n", "\r", "\r\n"] {
            let g = of(&format!("ab{end}cd"));
            let start = 2 + end.len();
            assert_eq!((g.lines[1].start, g.lines[1].end), (start, start + 2));
        }
        // From right to left, the first letter is on the right.
        let g = of("אבג");
        assert!(g.caret(0).0 > g.caret(1).0 && g.caret(1).0 > g.caret(3).0);
        assert!(g.caret(3).0.abs() < 0.5, "{g:?}");
        let [x, _, w, _] = g.rects(0, 3)[0];
        assert!(x.abs() < 0.5 && (w - g.caret(0).0).abs() < 0.5, "{x} {w}");
    }
}
