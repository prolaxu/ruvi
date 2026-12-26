//! Color tokens with a value for each mode. Everywhere else a color is four
//! numbers. One of a token has its place among the tokens in their lowest
//! bits, which `ruvi::theme` looks up when the theme isn't the default one.

use std::cell::RefCell;

pub type Color = [f32; 4];

/// A color token. `dark` and `light` can be a color of another, earlier one.
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    /// Empty for one that a class or an expression made.
    pub name: String,
    pub mark: Color,
    pub dark: Color,
    pub light: Color,
    /// Not 0: it is this much of the way from `dark` to `light`, in any mode.
    pub mix: f32,
}

/// The same bits as in `ruvi::theme`.
const BITS: u32 = 0x1f;
/// As many as fit in what `mark` keeps.
const MOST: usize = 1 << 12;

/// `c`, marked as token `place`.
fn mark(c: Color, place: usize) -> Color {
    let place = place as u32;
    let put = |v: f32, bits: u32| f32::from_bits(v.to_bits() & !BITS | bits & BITS);
    let marked = |spare: u32| {
        let blue = place >> 10 & 3 | spare << 2;
        [
            put(c[0], place),
            put(c[1], place >> 5),
            put(c[2], blue),
            c[3],
        ]
    };
    // Not the color as anybody writes it.
    let mut all = (0..8).map(marked);
    all.find(|m| m[..3] != c[..3]).unwrap_or(c)
}

/// The place in a marked color. Any color has something there.
fn place(c: Color) -> usize {
    let low = |i: usize| c[i].to_bits() & BITS;
    (low(0) | low(1) << 5 | (low(2) & 3) << 10) as usize
}

/// The app's color tokens, each after those that its values name.
#[derive(Debug, Default)]
pub struct Palette(RefCell<Vec<Token>>);

impl Palette {
    /// Adds a token and gives its color.
    pub fn add(&self, name: &str, dark: Color, light: Color, mix: f32) -> Color {
        let looks = match mix {
            0.0 => self.plain(dark),
            t => {
                let (a, b) = (self.plain(dark), self.plain(light));
                std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
            }
        };
        let mut all = self.0.borrow_mut();
        let same = |t: &&Token| {
            name.is_empty() && *t.name == *name && (t.dark, t.light, t.mix) == (dark, light, mix)
        };
        if let Some(t) = all.iter().find(same) {
            return t.mark;
        }
        if all.len() >= MOST {
            return looks;
        }
        let mark = mark(looks, all.len());
        all.push(Token {
            name: name.into(),
            mark,
            dark,
            light,
            mix,
        });
        mark
    }

    /// `c` as it is by default, as numbers.
    fn plain(&self, c: Color) -> Color {
        let Some(t) = self.token(c) else { return c };
        if t.mix > 0.0 {
            return c;
        }
        let [r, g, b, _] = self.plain(t.dark);
        [r, g, b, c[3]]
    }

    fn token(&self, c: Color) -> Option<Token> {
        let all = self.0.borrow();
        let t = all.get(place(c)).filter(|t| t.mark[..3] == c[..3]);
        t.cloned()
    }

    /// `light` in light mode, `dark` in dark mode.
    pub fn pair(&self, light: Color, dark: Color) -> Color {
        match light == dark {
            true => dark,
            false => self.add("", dark, light, 0.0),
        }
    }

    /// The color between two, if one of them is a token's.
    pub fn mixed(&self, a: Color, b: Color, t: f32) -> Option<Color> {
        let either = self.token(a).or_else(|| self.token(b));
        either.map(|_| match t.clamp(0.0, 1.0) {
            0.0 => a,
            t => self.add("", a, b, t),
        })
    }

    pub fn all(&self) -> Vec<Token> {
        self.0.borrow().clone()
    }
}

/// `c` as an attribute's text has it. One that isn't in steps of 255, as those
/// of tokens aren't, keeps every bit: `parse_hex` reads both.
pub fn text(c: Color) -> String {
    let b = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    if b[..3]
        .iter()
        .zip(c)
        .all(|(b, v)| f32::from(*b) / 255.0 == v)
    {
        return format!("#{:02x}{:02x}{:02x}{:02x}", b[0], b[1], b[2], b[3]);
    }
    let [r, g, b, _] = c.map(f32::to_bits);
    let a = step(c[3]).to_bits();
    format!("#~{r:08x}{g:08x}{b:08x}{a:08x}")
}

/// What `text` wrote with every bit, without the `#~`.
pub fn exact(s: &str) -> Option<Color> {
    if s.len() != 32 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut c = [0.0; 4];
    for (i, v) in c.iter_mut().enumerate() {
        *v = f32::from_bits(u32::from_str_radix(&s[i * 8..i * 8 + 8], 16).ok()?);
    }
    c.iter().all(|v| v.is_finite()).then_some(c)
}

/// An opacity in steps of 255, as in `#rrggbbaa`.
pub fn step(a: f32) -> f32 {
    (a.clamp(0.0, 1.0) * 255.0).round() / 255.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marked_color_is_known_and_looks_the_same() {
        for n in 0..=255u8 {
            let c = [n, 255 - n, n / 2, 255].map(|v| f32::from(v) / 255.0);
            for i in [0, 1, 31, 32, 1023, 1024, MOST - 1] {
                let m = mark(c, i);
                assert_eq!(place(m), i, "{c:?} {i}");
                assert!(m[..3] != c[..3]);
                assert!((0..4).all(|k| (m[k] - c[k]).abs() < 0.00001));
                assert_eq!(text(m).strip_prefix("#~").and_then(exact), Some(m));
            }
            assert!(!text(c).contains('~'));
        }
    }

    #[test]
    fn tokens_made_on_the_way() {
        let p = Palette::default();
        let (black, white) = ([0.0, 0.0, 0.0, 1.0], [1.0; 4]);
        let bg = p.add("bg", black, white, 0.0);
        assert_eq!(p.plain(bg), black);
        assert_eq!(p.pair(white, white), white, "no need for one");
        let own = p.pair(white, black);
        assert_eq!(p.pair(white, black), own, "one for the same two");
        assert_eq!(p.mixed(black, white, 0.5), None);
        let gray = p.mixed(bg, white, 0.5).unwrap();
        assert!((gray[0] - 0.5).abs() < 0.0001);
        assert_eq!(p.all().len(), 3);
    }
}
