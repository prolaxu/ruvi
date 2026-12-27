//! Tailwind-style utility classes: `class="p-4 rounded-xl bg-surface
//! hover:bg-surface-2"`. Each one is turned into an ordinary attribute at
//! build time (`padding="16"`, `radius="12"`, ...), so they cost nothing at
//! run time. Colors, gradients and shadows come from the app's tokens.

use std::collections::HashMap;

/// The tokens utilities may name.
pub struct Tokens<'a> {
    pub colors: &'a HashMap<String, [f32; 4]>,
    pub grads: &'a HashMap<String, ([f32; 4], [f32; 4])>,
    pub shadows: &'a HashMap<String, crate::model::Shadow>,
    /// The names of the app's own fonts, besides `sans` and `mono`.
    pub fonts: &'a [String],
}

/// Window widths where `sm:` ... `2xl:` start, as in Tailwind.
pub const BREAKPOINTS: &[(&str, f32)] = &[
    ("sm", 640.0),
    ("md", 768.0),
    ("lg", 1024.0),
    ("xl", 1280.0),
    ("2xl", 1536.0),
];

/// Added to a width: windows that are wider than they are tall. The runtime
/// has the same, `ruvi::layout::LANDSCAPE`.
pub const LANDSCAPE: f32 = 100_000.0;

/// The windows that `md:`, `max-md:`, `landscape:` and such are for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct When {
    /// At least so wide, and less wide than that.
    pub from: f32,
    pub to: f32,
    /// Wider than tall, or not.
    pub landscape: Option<bool>,
}

impl When {
    /// Whether they hold from window `at` on: a width, with [`LANDSCAPE`]
    /// added for one that is wider than it is tall.
    pub fn holds(&self, at: f32) -> bool {
        let landscape = at >= LANDSCAPE;
        let w = if landscape { at - LANDSCAPE } else { at };
        self.from <= w && w < self.to && self.landscape.is_none_or(|l| l == landscape)
    }

    /// What wins over what: `md:` over none, `lg:` over `md:`, `max-md:` over
    /// those without, `landscape:` over all.
    pub fn rank(&self) -> f32 {
        let below = if self.to < f32::MAX { 0.25 } else { 0.0 };
        let turned = if self.landscape.is_some() {
            LANDSCAPE
        } else {
            0.0
        };
        self.from + below + turned
    }
}

/// `md:p-4` -> (from 768 on, "p-4"). `min-[900px]:` is a width of its own.
pub fn breakpoint(name: &str) -> Option<(When, &str)> {
    let mut when = When {
        from: 0.0,
        to: f32::MAX,
        landscape: None,
    };
    let own = |v: &str| {
        let v = arbitrary(v)?;
        v.strip_suffix("px").unwrap_or(v).parse::<f32>().ok()
    };
    let mut rest = name;
    while let Some((v, r)) = rest.split_once(':') {
        let below = v.strip_prefix("max-");
        let below = below.and_then(|v| lookup(BREAKPOINTS, v).or_else(|| own(v)));
        let above = lookup(BREAKPOINTS, v).or_else(|| own(v.strip_prefix("min-")?));
        match (v, above, below) {
            ("landscape", ..) => when.landscape = Some(true),
            ("portrait", ..) => when.landscape = Some(false),
            (_, Some(w), _) => when.from = when.from.max(w),
            (_, _, Some(w)) => when.to = when.to.min(w),
            _ => break,
        }
        rest = r;
    }
    (rest.len() < name.len()).then_some((when, rest))
}

/// Spacing unit: `p-4` is 16 px, as in Tailwind.
const UNIT: f32 = 4.0;

const RADII: &[(&str, f32)] = &[
    ("none", 0.0),
    ("sm", 2.0),
    ("", 4.0),
    ("md", 6.0),
    ("lg", 8.0),
    ("xl", 12.0),
    ("2xl", 16.0),
    ("3xl", 24.0),
    ("full", 9999.0),
];

const TEXT_SIZES: &[(&str, f32)] = &[
    ("xs", 12.0),
    ("sm", 14.0),
    ("base", 16.0),
    ("lg", 18.0),
    ("xl", 20.0),
    ("2xl", 24.0),
    ("3xl", 30.0),
    ("4xl", 36.0),
    ("5xl", 48.0),
    ("6xl", 60.0),
    ("7xl", 72.0),
];

const WEIGHTS: &[(&str, &str)] = &[
    ("thin", "100"),
    ("extralight", "200"),
    ("light", "300"),
    ("normal", "normal"),
    ("medium", "medium"),
    ("semibold", "semibold"),
    ("bold", "bold"),
    ("extrabold", "800"),
    ("black", "900"),
];

const MAX_WIDTHS: &[(&str, f32)] = &[
    ("xs", 320.0),
    ("sm", 384.0),
    ("md", 448.0),
    ("lg", 512.0),
    ("xl", 576.0),
    ("2xl", 672.0),
    ("3xl", 768.0),
    ("4xl", 896.0),
    ("5xl", 1024.0),
    ("6xl", 1152.0),
    ("7xl", 1280.0),
];

/// One side-aware box property being built: padding or margin.
#[derive(Default, Clone, Copy)]
struct Sides([Option<f32>; 4]);

impl Sides {
    fn set(&mut self, which: &str, v: f32) -> bool {
        let idx: &[usize] = match which {
            "" => &[0, 1, 2, 3],
            "x" => &[1, 3],
            "y" => &[0, 2],
            "t" => &[0],
            "r" => &[1],
            "b" => &[2],
            "l" => &[3],
            _ => return false,
        };
        for &i in idx {
            self.0[i] = Some(v);
        }
        true
    }

    fn any(&self) -> bool {
        self.0.iter().any(Option::is_some)
    }

    /// The attribute value, with unset sides taken from `base` (CSS-style
    /// 1 to 4 numbers) or 0.
    fn value(&self, base: Option<&str>) -> String {
        let b = base.map(css_sides).unwrap_or([0.0; 4]);
        let v: Vec<String> = (0..4).map(|i| num(self.0[i].unwrap_or(b[i]))).collect();
        v.join(" ")
    }
}

/// `16`, `8 12` or `1 2 3 4`, as top, right, bottom, left.
pub fn css_sides(s: &str) -> [f32; 4] {
    let n: Vec<f32> = s
        .split_whitespace()
        .filter_map(|x| x.parse().ok())
        .collect();
    match n.as_slice() {
        [a] => [*a; 4],
        [a, b] => [*a, *b, *a, *b],
        [a, b, c] => [*a, *b, *c, *b],
        [a, b, c, d] => [*a, *b, *c, *d],
        _ => [0.0; 4],
    }
}

/// The four corners of `radius="8"` or `radius="8 8 0 0"`, from the top left
/// clockwise.
pub fn css_corners(s: &str) -> [f32; 4] {
    let n: Vec<f32> = s
        .split_whitespace()
        .filter_map(|x| x.parse().ok())
        .collect();
    match n.as_slice() {
        [a] => [*a; 4],
        [a, b, c, d] => [*a, *b, *c, *d],
        _ => [0.0; 4],
    }
}

pub fn num(v: f32) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

/// `4` -> 16, `0.5` -> 2, `px` -> 1, `[13]` -> 13.
fn space(s: &str) -> Option<f32> {
    if s == "px" {
        return Some(1.0);
    }
    if let Some(v) = arbitrary(s) {
        return v.parse().ok();
    }
    let n: f32 = s.parse().ok()?;
    (n >= 0.0).then_some(n * UNIT)
}

/// How far from a side: `4` -> 16, `1/2` -> 50%, `full` -> 100%.
fn place(s: &str) -> Option<String> {
    if s == "full" {
        return Some("100%".into());
    }
    if let Some((a, b)) = s.split_once('/').filter(|_| !s.starts_with('[')) {
        let (a, b): (f32, f32) = (a.parse().ok()?, b.parse().ok()?);
        return (b > 0.0).then(|| format!("{}%", num(a / b * 100.0)));
    }
    space(s).map(num)
}

/// The inside of `[...]`.
fn arbitrary(s: &str) -> Option<&str> {
    s.strip_prefix('[')?.strip_suffix(']')
}

fn lookup<T: Copy>(table: &[(&str, T)], k: &str) -> Option<T> {
    table.iter().find(|(n, _)| *n == k).map(|(_, v)| *v)
}

/// A color as `#rrggbbaa`.
fn hex(c: [f32; 4]) -> String {
    let b = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{:02x}{:02x}{:02x}{:02x}", b[0], b[1], b[2], b[3])
}

impl Tokens<'_> {
    /// `accent`, `accent/50`, `[#123456]`, `transparent`, a gradient token:
    /// as an attribute value.
    fn color(&self, s: &str, fills: bool) -> Option<String> {
        if s == "transparent" {
            return Some("transparent".into());
        }
        if let Some(v) = arbitrary(s) {
            return crate::parse::parse_hex(v).map(|_| v.to_string());
        }
        let (name, alpha) = match s.rsplit_once('/') {
            Some((n, a)) => (
                n,
                Some(
                    a.parse::<f32>()
                        .ok()
                        .filter(|a| (0.0..=100.0).contains(a))?,
                ),
            ),
            None => (s, None),
        };
        let builtin = match name {
            "white" => Some([1.0; 4]),
            "black" => Some([0.0, 0.0, 0.0, 1.0]),
            _ => None,
        };
        let own = self.colors.get(name).copied();
        if let Some(c) = own.or(builtin).or_else(|| crate::palette::get(name)) {
            if own.is_none() && alpha.is_none() {
                return Some(hex(c));
            }
            return Some(match alpha {
                Some(a) if own.is_some() => format!("${name}/{a}"),
                Some(a) => hex([c[0], c[1], c[2], c[3] * a / 100.0]),
                None => format!("${name}"),
            });
        }
        if fills && alpha.is_none() && self.grads.contains_key(name) {
            return Some(format!("${name}"));
        }
        None
    }
}

/// `shadow-md` and such, unless the app has a token of that name.
pub fn builtin_shadow(name: &str) -> Option<crate::model::Shadow> {
    let (y, blur, alpha) = match name {
        "sm" => (1.0, 3.0, 0.3),
        "md" => (3.0, 8.0, 0.35),
        "lg" => (8.0, 18.0, 0.38),
        "xl" => (14.0, 30.0, 0.42),
        "2xl" => (22.0, 48.0, 0.5),
        _ => return None,
    };
    Some(crate::model::Shadow {
        x: 0.0,
        y,
        blur,
        color: [0.0, 0.0, 0.0, alpha],
    })
}

/// A border's color when nothing says one.
const BORDER: &str = "light-dark(#0000001f,#ffffff1f)";

/// What a set of utilities sets, merged in order (later wins).
#[derive(Default)]
pub struct Expanded {
    pub attrs: HashMap<String, String>,
    padding: Sides,
    margin: Sides,
    /// `rounded-t-lg`: the corners, from the top left clockwise.
    corners: [Option<f32>; 4],
    /// `ring-2 ring-accent`, `divide-y divide-line`: how wide, and the color.
    ring: (Option<f32>, Option<String>),
    divide: ([Option<f32>; 2], Option<String>),
    /// `mt-auto`, `mr-auto`, `mb-auto`, `ml-auto`.
    auto: [bool; 4],
    border_width: Option<f32>,
    border_color: Option<String>,
    /// `border-t` ... `border-l`: a line on one side.
    edges: [Option<f32>; 4],
    /// `bg-gradient-to-r from-sky-500 to-indigo-500`.
    way: Option<&'static str>,
    ends: [Option<String>; 2],
    /// Which utility set each attribute, to report two that clash.
    by: HashMap<String, String>,
}

/// The attributes of `border-t`, `border-r`, `border-b` and `border-l`.
pub const EDGES: [&str; 4] = ["border-top", "border-right", "border-bottom", "border-left"];

impl Expanded {
    fn put(&mut self, key: &str, value: String, from: &str) -> Result<(), String> {
        if let Some(prev) = self.by.get(key) {
            if prev != from {
                return Err(format!("'{prev}' and '{from}' both set {key}; keep one"));
            }
        }
        self.by.insert(key.into(), from.into());
        self.attrs.insert(key.into(), value);
        Ok(())
    }

    /// The padding set here, side by side: top, right, bottom, left.
    pub fn padding_sides(&self) -> [Option<String>; 4] {
        self.padding.0.map(|v| v.map(num))
    }

    /// The attributes, with padding / margin sides merged onto `base`'s
    /// (the element's named classes).
    pub fn finish(mut self, base: &HashMap<String, String>) -> HashMap<String, String> {
        if self.padding.any() {
            let v = self.padding.value(base.get("padding").map(String::as_str));
            self.attrs.insert("padding".into(), v);
        }
        if self.margin.any() {
            let v = self.margin.value(base.get("margin").map(String::as_str));
            self.attrs.insert("margin".into(), v);
        }
        if self.auto.contains(&true) {
            let sides = ["top", "right", "bottom", "left"].iter().zip(self.auto);
            let sides: Vec<&str> = sides.filter(|(_, on)| *on).map(|(s, _)| *s).collect();
            self.attrs.insert("margin-auto".into(), sides.join(" "));
        }
        if self.corners.iter().any(Option::is_some) {
            let all = self.attrs.get("radius").or_else(|| base.get("radius"));
            let all = all.map_or([0.0; 4], |r| css_corners(r));
            let each: Vec<String> = (0..4)
                .map(|i| num(self.corners[i].unwrap_or(all[i])))
                .collect();
            self.attrs.insert("radius".into(), each.join(" "));
        }
        let line = |w: Option<f32>, c: &Option<String>| {
            let c = c.as_deref().unwrap_or(BORDER);
            format!("{} {c}", num(w.unwrap_or(1.0)))
        };
        if self.ring.0.is_some() || self.ring.1.is_some() {
            self.attrs
                .insert("ring".into(), line(self.ring.0, &self.ring.1));
        }
        for (key, w) in ["divide-x", "divide-y"].iter().zip(self.divide.0) {
            if w.is_some() {
                self.attrs.insert(key.to_string(), line(w, &self.divide.1));
            }
        }
        let one_side = self.edges.iter().any(Option::is_some);
        for (i, side) in EDGES.iter().enumerate() {
            if let Some(w) = self.edges[i] {
                let c = self.border_color.as_deref().unwrap_or(BORDER);
                self.attrs
                    .insert(side.to_string(), format!("{} {c}", num(w)));
            }
        }
        if let Some(way) = self.way {
            let [from, to] = self.ends;
            let clear = || "#00000000".to_string();
            let (from, to) = (from.unwrap_or_else(clear), to.unwrap_or_else(clear));
            self.attrs
                .insert("bg".into(), format!("linear(to {way}, {from}, {to})"));
        }
        if self.border_width.is_some() || self.border_color.is_some() && !one_side {
            let (bw, bc) = match base.get("border").and_then(|b| b.split_once(' ')) {
                Some((w, c)) => (w.parse().unwrap_or(1.0), Some(c.to_string())),
                None => (1.0, None),
            };
            let w = self.border_width.unwrap_or(bw);
            let c = self.border_color.or(bc).unwrap_or_else(|| BORDER.into());
            self.attrs
                .insert("border".into(), format!("{} {c}", num(w)));
        }
        self.attrs
    }
}

/// Adds utility `u` to `out`. `Ok(false)`: not a utility.
pub fn add(out: &mut Expanded, u: &str, t: &Tokens) -> Result<bool, String> {
    let (variant, body) = match u.split_once(':') {
        Some((v, b)) => (Some(v), b),
        None => (None, u),
    };
    let bad = || Err(format!("'{u}' is not a utility"));
    match variant {
        None => {}
        Some("hover") => {
            let (key, value) = if let Some(c) = body.strip_prefix("bg-") {
                ("hover-bg", t.color(c, true))
            } else if let Some(c) = body.strip_prefix("border-") {
                ("hover-border", t.color(c, false))
            } else if let Some(c) = body.strip_prefix("text-") {
                ("hover-text", t.color(c, false))
            } else if let Some(n) = body.strip_prefix("opacity-") {
                ("hover-opacity", opacity(n))
            } else if let Some(s) = body.strip_prefix("shadow-") {
                ("hover-shadow", shadow(s, t))
            } else if let Some(n) = body.strip_prefix("scale-") {
                ("hover-scale", scale(n))
            } else if let Some(n) = body.strip_prefix("lift-") {
                ("hover-lift", n.parse::<f32>().ok().map(num))
            } else if let Some(n) = body.strip_prefix("-translate-y-") {
                ("hover-lift", space(n).map(num))
            } else {
                return bad();
            };
            return match value {
                Some(v) => out.put(key, v, u).map(|_| true),
                None => Err(format!("'{u}': unknown value")),
            };
        }
        Some("press" | "active") => {
            let (key, value) = if let Some(c) = body.strip_prefix("bg-") {
                ("press-bg", t.color(c, true))
            } else if let Some(n) = body.strip_prefix("scale-") {
                ("press-scale", scale(n))
            } else {
                return bad();
            };
            return match value {
                Some(v) => out.put(key, v, u).map(|_| true),
                None => Err(format!("'{u}': unknown value")),
            };
        }
        Some("*") => {
            let radius = match body.strip_prefix("rounded") {
                Some("") => lookup(RADII, ""),
                Some(r) => r.strip_prefix('-').and_then(|r| {
                    lookup(RADII, r).or_else(|| arbitrary(r).and_then(|v| v.parse().ok()))
                }),
                None => None,
            };
            return match radius {
                Some(v) => out.put("child-radius", num(v), u).map(|_| true),
                None => Err(format!(
                    "'{u}': of an element's children, only the corners can be set: *:rounded-none"
                )),
            };
        }
        Some(v @ ("dark" | "light")) => {
            let not = if v == "dark" { "" } else { "!" };
            return Err(format!(
                "'{u}': in :class the mode is part of the condition: '{body}': {not}is_dark()"
            ));
        }
        Some(v) => {
            return Err(format!(
                "'{u}': unknown variant '{v}:'; use hover:, press:, focus:, disabled:, dark:, light:, *:, landscape:, portrait:, sm: md: lg: xl: 2xl:, or max-sm: and so on for windows less wide{}",
                instead(u).map(|h| format!(". {h}")).unwrap_or_default()
            ))
        }
    }

    // `-mt-2`, `-left-1`.
    if let Some(positive) = body.strip_prefix('-') {
        if let Some(n) = positive.strip_prefix("order-") {
            let Some(n) = n.parse::<u16>().ok().filter(|n| *n < 1000) else {
                return Err(format!("'{u}': expected a whole number like -order-1"));
            };
            return out.put("order", format!("-{n}"), u).map(|_| true);
        }
        for key in ["translate-x", "translate-y"] {
            let n = positive.strip_prefix(key).and_then(|n| n.strip_prefix('-'));
            if let Some(v) = n.and_then(space) {
                return out.put(key, num(-v), u).map(|_| true);
            }
        }
        let (head, n) = positive.split_once('-').unwrap_or((positive, ""));
        let v = space(n).map(|v| -v);
        return match (head, v) {
            (_, Some(v)) if head.starts_with('m') && out.margin.set(&head[1..], v) => Ok(true),
            ("left" | "right" | "top" | "bottom", Some(v)) => {
                out.put(head, num(v), u).map(|_| true)
            }
            _ => Err(format!(
                "'{u}': only margins, places, -order-1 and -translate-x-2 can be negative, like -mt-2 or -top-1"
            )),
        };
    }
    let (head, rest) = match body.split_once('-') {
        Some((h, r)) => (h, r),
        None => (body, ""),
    };
    // Padding and margin: p-4, px-2, mt-1, ...
    for (letter, is_pad) in [('p', true), ('m', false)] {
        if let Some(side) = head.strip_prefix(letter) {
            if side.len() <= 1 && !rest.is_empty() {
                if !is_pad && rest == "auto" {
                    let sides: &[usize] = match side {
                        "" => &[0, 1, 2, 3],
                        "x" => &[1, 3],
                        "y" => &[0, 2],
                        "t" => &[0],
                        "r" => &[1],
                        "b" => &[2],
                        "l" => &[3],
                        _ => return Ok(false),
                    };
                    sides.iter().for_each(|&i| out.auto[i] = true);
                    return Ok(true);
                }
                let Some(v) = space(rest) else {
                    return Err(format!("'{u}': expected a number like {letter}{side}-4"));
                };
                let sides = if is_pad {
                    &mut out.padding
                } else {
                    &mut out.margin
                };
                if sides.set(side, v) {
                    return Ok(true);
                }
            }
        }
    }
    let value: Option<(&str, String)> = match (head, rest) {
        ("size", n) => {
            let v = match n {
                "full" => Some("fill".to_string()),
                n => space(n).map(num),
            };
            let Some(v) = v else {
                return Err(format!("'{u}': expected a number like size-4"));
            };
            out.put("width", v.clone(), u)?;
            Some(("height", v))
        }
        ("grid", "") => Some(("dir", "grid".into())),
        ("grid", r) if r.starts_with("fit-") => {
            let w = space(&r[4..]).filter(|w| *w > 0.0);
            w.map(|w| ("min-col", num(w)))
        }
        ("grid", r) if r.starts_with("cols-[") => {
            // `[200px_1fr]`: a space is written `_`, as in Tailwind.
            let all = arbitrary(&r["cols-".len()..]).map(|v| v.replace(['_', ','], " "));
            all.map(|v| ("cols", v))
        }
        ("grid", r) => {
            let n = r.strip_prefix("cols-").and_then(|n| n.parse::<u32>().ok());
            match n.filter(|n| (1..=24).contains(n)) {
                Some(n) => Some(("cols", n.to_string())),
                None => {
                    return Err(format!(
                    "'{u}': a grid has 1 to 24 columns, like grid-cols-3 or grid-cols-[200px_1fr]; rows come by themselves"
                ))
                }
            }
        }
        ("col", r) if r.starts_with("start-") || r.starts_with("offset-") => {
            let (key, n) = r.split_once('-').unwrap_or_default();
            let least = u32::from(key == "start");
            let n = n.parse::<u32>().ok();
            let key = if key == "start" {
                "col-start"
            } else {
                "col-offset"
            };
            n.filter(|n| (least..=24).contains(n))
                .map(|n| (key, n.to_string()))
        }
        // As Quasar calls it.
        ("offset", n) => {
            let n = n.parse::<u32>().ok().filter(|n| *n <= 24);
            n.map(|n| ("col-offset", n.to_string()))
        }
        ("row", r) => {
            let n = r.strip_prefix("span-").and_then(|n| n.parse::<u32>().ok());
            n.filter(|n| (1..=24).contains(n))
                .map(|n| ("row-span", n.to_string()))
        }
        ("order", n) => match n {
            "first" => Some(("order", "-999".into())),
            "last" => Some(("order", "999".into())),
            "none" => Some(("order", "0".into())),
            n => n
                .parse::<u16>()
                .ok()
                .filter(|n| *n < 1000)
                .map(|n| ("order", n.to_string())),
        },
        ("shrink", "") => Some(("shrink", "true".into())),
        ("shrink", "0") | ("flex", "none") => Some(("shrink", "false".into())),
        ("grow", "0") => Some(("grow", "false".into())),
        ("basis", n) => space(n).map(|v| ("width", num(v))),
        ("z", n) => z(n).map(|n| ("z", n)),
        ("sticky" | "fixed", "") => Some(("position", head.into())),
        ("scale", n) => scale(n).map(|v| ("scale", v)),
        ("translate", r) => {
            let (axis, n) = r.split_once('-').unwrap_or((r, ""));
            let key = match axis {
                "x" => "translate-x",
                "y" => "translate-y",
                _ => return bad(),
            };
            match space(n) {
                Some(v) => Some((key, num(v))),
                None => {
                    return Err(format!(
                        "'{u}': expected a number like translate-{axis}-4; a part of its own size isn't possible"
                    ))
                }
            }
        }
        ("tracking", t) => crate::parse::TRACKING
            .contains(&t)
            .then(|| ("tracking", t.into())),
        ("cursor", c) => Some(("cursor", c.into())),
        // Only text fields can be selected in, and long words always break.
        ("select", "none") | ("break", "words" | "normal") => return Ok(true),
        ("ring", "") => {
            out.ring.0 = Some(3.0);
            return Ok(true);
        }
        ("ring", r) if r.starts_with("offset-") => {
            let n = r["offset-".len()..].parse::<f32>().ok();
            n.filter(|n| *n >= 0.0).map(|n| ("ring-offset", num(n)))
        }
        ("ring", r) => {
            let w = arbitrary(r).unwrap_or(r).parse::<f32>().ok();
            if let Some(w) = w.filter(|w| *w >= 0.0) {
                out.ring.0 = Some(w);
                return Ok(true);
            }
            match t.color(r, false) {
                Some(c) => {
                    out.ring.1 = Some(c);
                    return Ok(true);
                }
                None => None,
            }
        }
        ("divide", r) if matches!(r.split('-').next(), Some("x" | "y")) => {
            let (axis, w) = r.split_once('-').unwrap_or((r, "1"));
            match arbitrary(w).unwrap_or(w).parse::<f32>().ok() {
                Some(w) if w >= 0.0 => {
                    out.divide.0[usize::from(axis == "y")] = Some(w);
                    return Ok(true);
                }
                _ => None,
            }
        }
        ("divide", c) => match t.color(c, false) {
            Some(c) => {
                out.divide.1 = Some(c);
                return Ok(true);
            }
            None => None,
        },
        ("col", r) => {
            let n = r.strip_prefix("span-").and_then(|n| match n {
                "full" => Some(99),
                n => n.parse::<u32>().ok().filter(|n| *n > 0),
            });
            n.map(|n| ("span", n.to_string()))
        }
        ("self", a @ ("start" | "center" | "end")) => Some(("align-self", a.into())),
        ("flex", "1" | "auto" | "grow") | ("grow", "") => Some(("grow", "true".into())),
        ("flex", "nowrap") => Some(("wrap", "false".into())),
        ("absolute", "") => Some(("position", "absolute".into())),
        ("relative" | "static", "") => return Ok(true), // everything is
        ("inset", n) => {
            let (sides, n): (&[&str], _) = match n.split_once('-') {
                Some(("x", n)) => (&["left", "right"], n),
                Some(("y", n)) => (&["top", "bottom"], n),
                _ => (&["left", "right", "top", "bottom"], n),
            };
            let Some(v) = space(n) else {
                return Err(format!("'{u}': expected a number like inset-0"));
            };
            for s in sides {
                out.put(s, num(v), u)?;
            }
            return Ok(true);
        }
        ("right", n) => place(n).map(|v| ("right", v)),
        ("bottom", n) => place(n).map(|v| ("bottom", v)),
        ("aspect", a) => match a {
            "square" => Some(("aspect", "1".into())),
            "video" => Some(("aspect", num(16.0 / 9.0))),
            a => arbitrary(a)
                .and_then(|v| match v.split_once('/') {
                    Some((w, h)) => Some(w.parse::<f32>().ok()? / h.parse::<f32>().ok()?),
                    None => v.parse::<f32>().ok(),
                })
                .filter(|r| r.is_finite() && *r > 0.0)
                .map(|r| ("aspect", num(r))),
        },
        ("space", r) => r
            .strip_prefix("x-")
            .or_else(|| r.strip_prefix("y-"))
            .and_then(space)
            .map(|v| ("gap", num(v))),
        ("gap", n) if n.starts_with("x-") => space(&n[2..]).map(|v| ("gap-x", num(v))),
        ("gap", n) if n.starts_with("y-") => space(&n[2..]).map(|v| ("gap-y", num(v))),
        ("gap", n) => space(n).map(|v| ("gap", num(v))),
        ("left", n) => place(n).map(|v| ("left", v)),
        ("top", n) => place(n).map(|v| ("top", v)),
        ("w", "full") => Some(("width", "fill".into())),
        ("w", "auto") => Some(("width", "auto".into())),
        ("h", "auto") => Some(("height", "auto".into())),
        ("w", "fit") => Some(("width", "fit".into())),
        ("h", "full") => Some(("height", "fill".into())),
        ("h", "screen") => Some(("height", "screen".into())),
        ("w" | "h", n) if n.contains('/') => {
            let (a, b) = n.split_once('/').unwrap_or_default();
            match (a.parse::<f32>(), b.parse::<f32>()) {
                (Ok(a), Ok(b)) if b > 0.0 => Some((
                    if head == "w" { "width" } else { "height" },
                    format!("{}%", num(a / b * 100.0)),
                )),
                _ => None,
            }
        }
        ("w", n) => space(n).map(|v| ("width", num(v))),
        ("h", n) => space(n).map(|v| ("height", num(v))),
        ("max", "h-screen") => Some(("max-height", "screen".into())),
        ("opacity", n) => opacity(n).map(|v| ("opacity", v)),
        ("animate", a @ ("spin" | "pulse" | "beat" | "stretch" | "ping" | "timeout" | "none")) => {
            Some(("animate", a.into()))
        }
        ("animate", a) if a.starts_with("delay-") => {
            let ms = a["delay-".len()..]
                .trim_start_matches('[')
                .trim_end_matches(']');
            ms.parse::<u32>()
                .ok()
                .map(|ms| ("animate-delay", ms.to_string()))
        }
        ("overflow", o @ ("hidden" | "visible")) => Some(("overflow", o.into())),
        ("text", a @ ("center" | "left" | "right" | "justify")) => Some(("text-align", a.into())),
        ("underline", "") => Some(("underline", "true".into())),
        ("line", "through") => Some(("strike", "true".into())),
        ("italic", "") => Some(("italic", "true".into())),
        ("uppercase" | "lowercase" | "capitalize", "") => Some(("case", head.into())),
        ("line", r) => {
            let n = r.strip_prefix("clamp-").and_then(|n| n.parse::<u8>().ok());
            n.filter(|n| *n > 0).map(|n| ("lines", n.to_string()))
        }
        ("leading", r) => {
            let times = lookup(LEADINGS, r).map(num);
            let times = times.or_else(|| arbitrary(r).map(str::to_string));
            // `leading-6`: 24 px.
            let px = || space(r).map(|v| format!("{}px", num(v)));
            times.or_else(px).map(|v| ("leading", v))
        }
        ("min", "h-screen") => return Err(format!("'{u}': {}", instead(u).unwrap_or_default())),
        ("min", r) | ("max", r) => {
            let (axis, n) = r.split_once('-').unwrap_or((r, ""));
            let key = match (head, axis) {
                ("min", "w") => "min-width",
                ("max", "w") => "max-width",
                ("min", "h") => "min-height",
                ("max", "h") => "max-height",
                _ => return bad(),
            };
            let v = if key == "max-width" {
                lookup(MAX_WIDTHS, n).or_else(|| space(n))
            } else {
                space(n)
            };
            v.map(|v| (key, num(v)))
        }
        ("flex", "wrap") => Some(("wrap", "true".into())),
        ("justify", j @ ("start" | "center" | "end" | "between" | "around" | "evenly")) => {
            Some(("justify", j.into()))
        }
        ("items", a @ ("start" | "center" | "end" | "baseline" | "stretch")) => {
            Some(("align", a.into()))
        }
        ("rounded", r) if CORNERS.iter().any(|(c, _)| r.split('-').next() == Some(c)) => {
            let (which, size) = r.split_once('-').unwrap_or((r, ""));
            let size = lookup(RADII, size).or_else(|| arbitrary(size).and_then(|v| v.parse().ok()));
            let Some(size) = size else {
                return Err(format!("'{u}': expected a size like rounded-{which}-lg"));
            };
            for &i in lookup(CORNERS, which).unwrap_or_default() {
                out.corners[i] = Some(size);
            }
            return Ok(true);
        }
        ("rounded", r) => lookup(RADII, r)
            .or_else(|| arbitrary(r).and_then(|v| v.parse().ok()))
            .map(|v| ("radius", num(v))),
        ("bg", r) if r.starts_with("gradient-to-") => {
            const WAYS: [&str; 8] = ["t", "b", "l", "r", "tl", "tr", "bl", "br"];
            let to = &r["gradient-to-".len()..];
            match WAYS.iter().find(|w| **w == to) {
                Some(w) => out.way = Some(w),
                None => return Err(format!("'{u}': a gradient goes to {}", WAYS.join(", "))),
            }
            return Ok(true);
        }
        ("from" | "to", c) => match t.color(c, false) {
            Some(c) => {
                out.ends[usize::from(head == "to")] = Some(c);
                return Ok(true);
            }
            None => None,
        },
        ("bg", c) => t.color(c, true).map(|v| ("bg", v)),
        ("shadow", s) => shadow(s, t).map(|v| ("shadow", v)),
        ("border", "") => {
            out.border_width = Some(1.0);
            return Ok(true);
        }
        ("border", s @ ("solid" | "dashed" | "dotted")) => Some(("border-style", s.into())),
        ("border", r) if matches!(r.split('-').next(), Some("t" | "r" | "b" | "l" | "x" | "y")) => {
            let (side, w) = r.split_once('-').unwrap_or((r, "1"));
            let Some(w) = arbitrary(w).unwrap_or(w).parse::<f32>().ok() else {
                return Err(format!(
                    "'{u}': a side's border takes a width, like border-b-2; its color is border-line"
                ));
            };
            let sides: &[usize] = match side {
                "t" => &[0],
                "r" => &[1],
                "b" => &[2],
                "l" => &[3],
                "x" => &[1, 3],
                _ => &[0, 2],
            };
            for &i in sides {
                out.edges[i] = Some(w);
            }
            return Ok(true);
        }
        ("border", r) => {
            if let Some(w) = r
                .parse::<f32>()
                .ok()
                .or_else(|| arbitrary(r).and_then(|v| v.parse().ok()))
            {
                out.border_width = Some(w);
                return Ok(true);
            }
            match t.color(r, false) {
                Some(c) => {
                    out.border_color = Some(c);
                    return Ok(true);
                }
                None => None,
            }
        }
        ("text", r) => match lookup(TEXT_SIZES, r) {
            Some(s) => Some(("size", num(s))),
            None => match arbitrary(r).and_then(|v| v.parse::<f32>().ok()) {
                Some(s) => Some(("size", num(s))),
                None => t.color(r, false).map(|c| ("color", c)),
            },
        },
        ("font", "mono") => Some(("font", "mono".into())),
        ("font", "sans") => Some(("font", "sans".into())),
        ("font", w) => match lookup(WEIGHTS, w) {
            Some(w) => Some(("weight", w.to_string())),
            None if t.fonts.iter().any(|f| f == w) => Some(("font", w.into())),
            None => return Err(format!("'{u}': {}", no_font(w, t.fonts))),
        },
        ("whitespace", "nowrap") => Some(("wrap", "false".into())),
        // One line, ending in "…" where it does not fit.
        ("truncate", "") => Some(("wrap", "cut".into())),
        ("whitespace", "normal") => Some(("wrap", "true".into())),
        ("transition", "") => Some(("transition", "150".into())),
        ("duration", n) | ("transition", n) => {
            n.parse::<f32>().ok().map(|n| ("transition", num(n)))
        }
        ("ripple", "") => Some(("ripple", "true".into())),
        ("ripple", "none") => Some(("ripple", "none".into())),
        ("ripple", c) => t.color(c, false).map(|c| ("ripple", c)),
        ("flex", d @ ("row" | "col" | "row-reverse" | "col-reverse")) => Some(("dir", d.into())),
        ("hidden", "") => Some(("hidden", "true".into())),
        ("block" | "flex", "") => Some(("hidden", "false".into())),
        _ => {
            return match instead(u) {
                Some(h) => Err(format!("'{u}' is not a utility here: {h}")),
                None => Ok(false),
            }
        }
    };
    match value {
        Some((k, v)) => out.put(k, v, u).map(|_| true),
        None => Err(format!("'{u}': unknown value '{rest}'")),
    }
}

/// Whether `font-` and `name` is how bold a text is.
pub fn is_weight(name: &str) -> bool {
    lookup(WEIGHTS, name).is_some()
}

/// Why `font-` and `name` is nothing, where the app has the fonts `own`.
pub fn no_font(name: &str, own: &[String]) -> String {
    let own: String = own.iter().map(|f| format!(", {f}")).collect();
    let weights: Vec<&str> = WEIGHTS.iter().map(|w| w.0).collect();
    format!(
        "there is no font '{name}'; the fonts are sans, mono{own}, and <font name=\"{name}\" src=\"...\" /> in a <style> adds one. How bold a text is: {}",
        weights.join(", ")
    )
}

fn shadow(s: &str, t: &Tokens) -> Option<String> {
    if s == "none" {
        return Some("none".into());
    }
    let name = match s {
        "" if t.shadows.contains_key("card") => "card",
        "" => "md",
        s => s,
    };
    (t.shadows.contains_key(name) || builtin_shadow(name).is_some()).then(|| format!("${name}"))
}

/// `80` -> 0.8.
fn opacity(n: &str) -> Option<String> {
    let pct = n
        .parse::<f32>()
        .ok()
        .filter(|p| (0.0..=100.0).contains(p))?;
    Some(num(pct / 100.0))
}

const LEADINGS: &[(&str, f32)] = &[
    ("none", 1.0),
    ("tight", 1.25),
    ("snug", 1.375),
    ("normal", 1.5),
    ("relaxed", 1.625),
    ("loose", 2.0),
];

/// The corners each of these rounds, from the top left clockwise.
const CORNERS: &[(&str, &[usize])] = &[
    ("t", &[0, 1]),
    ("r", &[1, 2]),
    ("b", &[2, 3]),
    ("l", &[3, 0]),
    ("tl", &[0]),
    ("tr", &[1]),
    ("br", &[2]),
    ("bl", &[3]),
];

/// `10` or `[5]`: what is drawn over what.
fn z(n: &str) -> Option<String> {
    let n: u16 = arbitrary(n).unwrap_or(n).parse().ok()?;
    (n < 1000).then(|| n.to_string())
}

/// What to do instead of a Tailwind class that ruvi does otherwise.
fn instead(u: &str) -> Option<&'static str> {
    let body = u.rsplit_once(':').map_or(u, |(_, b)| b);
    let first = body.split('-').next().unwrap_or(body);
    Some(match u.split_once(':').map(|(v, _)| v) {
        Some("dark") => "a theme is a set of color tokens; name them in <style>",
        Some("group-hover" | "group") => {
            "hover: on the parent already changes what is in it: hover:text-accent, hover:opacity-80"
        }
        Some("odd" | "even" | "first" | "last") => {
            "write :class=\"{ 'bg-surface': i % 2 == 1 }\" with the v-for's index"
        }
        _ => match (first, body) {
            ("select", _) => "only text fields can be selected in",
            ("break", _) => "text breaks between words, and in one that is longer than the line",
            ("ease", _) => {
                "a change starts fast and ends slow, from wherever it is; its time is duration-300"
            }
            ("blur" | "backdrop" | "brightness" | "contrast" | "grayscale", _) => {
                "nothing drawn can be read back and changed, which every app would pay for"
            }
            (_, "min-h-screen") => "use h-full on the page's outermost element, or h-screen",
            ("w", "w-screen") => "use w-full",
            ("overflow", _) => "to scroll, use <scroll>; overflow-hidden cuts off",
            ("outline", _) => "use ring-2 and a color, like ring-2 ring-accent",
            ("via", _) => "a gradient has two colors, from- and to-",
            ("rotate" | "skew" | "origin", _) => {
                "elements can't be turned, as text can't be drawn turned; for an arrow, pick another icon"
            }
            ("object", _) => "use fit=\"cover\", \"contain\" or \"fill\" on the <img>",
            ("inline" | "float" | "clear" | "table", _) => "use <row>, <col> or a grid",
            _ => return None,
        },
    })
}

/// Names to suggest for a misspelled class: common utilities, plus the
/// ones the app's tokens give.
pub fn suggestions(t: &Tokens) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for p in [
        "p", "px", "py", "pt", "pr", "pb", "pl", "m", "mx", "my", "mt", "mr", "mb", "ml", "gap",
        "w", "h", "min-w", "max-w", "min-h",
    ] {
        for n in ["0", "1", "2", "3", "4", "5", "6", "8", "10", "12", "16"] {
            v.push(format!("{p}-{n}"));
        }
    }
    for (r, _) in RADII {
        v.push(if r.is_empty() {
            "rounded".into()
        } else {
            format!("rounded-{r}")
        });
    }
    for (s, _) in TEXT_SIZES {
        v.push(format!("text-{s}"));
    }
    for (w, _) in WEIGHTS {
        v.push(format!("font-{w}"));
    }
    for f in t.fonts {
        v.push(format!("font-{f}"));
    }
    for (w, _) in MAX_WIDTHS {
        v.push(format!("max-w-{w}"));
    }
    for x in [
        "hidden",
        "block",
        "flex-row",
        "flex-col",
        "w-full",
        "w-fit",
        "h-full",
        "flex-wrap",
        "justify-start",
        "justify-center",
        "justify-end",
        "justify-between",
        "items-start",
        "items-center",
        "items-end",
        "border",
        "border-2",
        "transition",
        "shadow-none",
        "ripple",
        "ripple-none",
        "grid",
        "grid-cols-2",
        "grid-cols-3",
        "col-span-2",
        "col-start-2",
        "col-offset-2",
        "row-span-2",
        "grid-fit-60",
        "order-first",
        "order-last",
        "order-1",
        "flex-row-reverse",
        "flex-col-reverse",
        "flex-none",
        "shrink",
        "shrink-0",
        "ml-auto",
        "mr-auto",
        "mt-auto",
        "mb-auto",
        "mx-auto",
        "my-auto",
        "items-baseline",
        "sticky",
        "fixed",
        "z-10",
        "rounded-t-lg",
        "rounded-b-lg",
        "border-dashed",
        "border-dotted",
        "divide-x",
        "divide-y",
        "ring-2",
        "tracking-tight",
        "tracking-wide",
        "text-justify",
        "cursor-pointer",
        "flex-1",
        "self-center",
        "items-stretch",
        "justify-around",
        "justify-evenly",
        "absolute",
        "inset-0",
        "aspect-square",
        "aspect-video",
        "underline",
        "line-through",
        "italic",
        "uppercase",
        "lowercase",
        "capitalize",
        "text-center",
        "text-right",
        "truncate",
        "line-clamp-2",
        "leading-tight",
        "leading-relaxed",
        "overflow-hidden",
        "font-mono",
        "border-t",
        "border-b",
        "border-l",
        "border-r",
        "shadow-sm",
        "shadow-md",
        "shadow-lg",
        "bg-gradient-to-r",
    ] {
        v.push(x.into());
    }
    for c in t.colors.keys().chain(t.grads.keys()) {
        for p in ["bg", "text", "border", "hover:bg"] {
            v.push(format!("{p}-{c}"));
        }
    }
    for c in crate::palette::names() {
        v.push(format!("bg-{c}"));
        v.push(format!("text-{c}"));
    }
    for s in t.shadows.keys() {
        v.push(format!("shadow-{s}"));
    }
    v
}

/// The closest of `options` to `name`, if close enough to be a typo.
pub fn closest<'o>(name: &str, options: impl IntoIterator<Item = &'o str>) -> Option<&'o str> {
    let mut best: Option<(&str, usize)> = None;
    for o in options {
        let d = distance(name, o);
        if best.is_none_or(|(_, b)| d < b) {
            best = Some((o, d));
        }
    }
    best.filter(|(_, d)| *d <= 2.max(name.len() / 4))
        .map(|(o, _)| o)
}

/// `; did you mean 'x'?` for the end of a message, or nothing.
pub fn hint<'o>(name: &str, options: impl IntoIterator<Item = &'o str>) -> String {
    closest(name, options)
        .map(|c| format!("; did you mean '{c}'?"))
        .unwrap_or_default()
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = (prev + usize::from(ca != *cb)).min(row[j] + 1).min(cur + 1);
            prev = cur;
        }
    }
    row[b.len()]
}

/// `105` -> 1.05, `[99.5]` -> 0.995.
fn scale(n: &str) -> Option<String> {
    let v: f32 = arbitrary(n).unwrap_or(n).parse().ok()?;
    (v > 0.0).then(|| num(v / 100.0))
}
