//! Dark and light, and colors that change while the app runs.
//!
//! A `<style>` gives a color token one value, or one for each mode:
//!
//! ```xml
//! <style>
//!     <theme mode="auto" />
//!     <color name="bg" value="#0b1020" light="#ffffff" />
//! </style>
//! ```
//!
//! [`set`] picks the mode and [`set_color`] another value for a token. All of
//! the app's windows show the change, eased like a `transition` is.
//!
//! ```ignore
//! impl Settings {
//!     pub fn toggle(&mut self) {
//!         let dark = ruvi::theme::is_dark();
//!         ruvi::theme::set(if dark { Mode::Light } else { Mode::Dark });
//!     }
//! }
//! ```
//!
//! Call these in an action or in `init`, on the UI's thread. A color that
//! depends on the theme belongs in a method, not in a field: `ruvi::color`'s
//! functions give what a token is now, and nothing works a field out again.

use crate::color::{apart, Color, BLACK, WHITE};
use std::cell::{Cell, RefCell};
use std::fmt;

/// Which of its two values each color token has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mode {
    /// What an app has that doesn't say.
    #[default]
    Dark,
    Light,
    /// What the user has set for the whole system, also when that changes.
    Auto,
}

impl Mode {
    pub const fn name(self) -> &'static str {
        match self {
            Mode::Dark => "dark",
            Mode::Light => "light",
            Mode::Auto => "auto",
        }
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// From `dark`, `light` or `auto`: what a settings file or a `<select>` has.
impl std::str::FromStr for Mode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        match s.trim() {
            "dark" => Ok(Mode::Dark),
            "light" => Ok(Mode::Light),
            "auto" => Ok(Mode::Auto),
            s => Err(format!("the mode is dark, light or auto, not '{s}'")),
        }
    }
}

/// [`set_color`] was given a name that is no color token of the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownColor {
    name: String,
    nearest: Option<&'static str>,
}

impl fmt::Display for UnknownColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "there is no color token '{}'", self.name)?;
        match self.nearest {
            Some(n) => write!(f, "; did you mean '{n}'?"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for UnknownColor {}

/// What a `<style>` says, from `ruvi-build`.
#[derive(Debug)]
pub struct Theme {
    /// `None` if it doesn't say: dark.
    pub mode: Option<Mode>,
    /// Each after those that its values name.
    pub tokens: &'static [Token],
    pub fonts: &'static [Font],
    /// The font with the icons the app uses, or empty.
    pub icons: &'static [u8],
    /// `<defaults for="words">`: see [`crate::words`].
    pub words: &'static [(&'static str, &'static str)],
}

/// The font with every icon, for a program with so many pages that a font for
/// each would be more. It is in a binary only if something names it.
///
/// Font Awesome 4.7 (SIL OFL 1.1); see `assets/ICONS-LICENSE.md`.
pub static ALL_ICONS: &[u8] = include_bytes!("../assets/icons.ttf");

/// A color token.
#[derive(Debug)]
pub struct Token {
    /// Empty for one that a class or an attribute made.
    pub name: &'static str,
    /// Its dark value, marked with its place among the tokens: the color that
    /// boxes, labels and the app's code have.
    pub mark: Color,
    pub dark: Color,
    pub light: Color,
    /// Not 0: it is this much of the way from `dark` to `light`, in any mode.
    pub mix: f32,
}

/// A font of the app's own.
#[derive(Debug)]
pub struct Font {
    /// `sans`, `mono` or a name of the app's, for `font-` and that.
    pub name: &'static str,
    /// What a label's weight has more for it: 0, [`crate::MONO`], or
    /// [`crate::NAMED`] so many times.
    pub adds: u32,
    pub data: &'static [u8],
}

impl Theme {
    pub const NONE: Self = Self {
        mode: None,
        tokens: &[],
        fonts: &[],
        icons: &[],
        words: &[],
    };
}

/// The bits of each of red, green and blue that hold a token's place. They
/// are worth less than a hundredth of a step of a screen's 255, so a marked
/// color looks and calculates like the one it is by default.
pub(crate) const BITS: u32 = 0x1f;

/// The place in a marked color, if it is one: any color has something there.
fn place(c: Color) -> usize {
    let low = |i: usize| c[i].to_bits() & BITS;
    (low(0) | low(1) << 5 | (low(2) & 3) << 10) as usize
}

/// `c`, or what the token it is marked with is in `now`.
#[inline]
fn look_up(c: Color, tokens: &[Token], now: &[Color]) -> Color {
    let i = place(c);
    let (Some(t), Some(new)) = (tokens.get(i), now.get(i)) else {
        return c;
    };
    if t.mark[..3] != c[..3] {
        return c;
    }
    // `primary/20` stays a fifth of what primary has.
    let alpha = match t.mark[3] {
        a if a == c[3] => new[3],
        a if a > 0.0 => (new[3] * c[3] / a).min(1.0),
        _ => c[3],
    };
    [new[0], new[1], new[2], alpha]
}

impl Token {
    /// What it is, when those before it are `now`.
    fn color(&self, dark: bool, tokens: &[Token], now: &[Color]) -> Color {
        let of = |c| look_up(c, tokens, now);
        match self.mix {
            0.0 if dark => of(self.dark),
            0.0 => of(self.light),
            t => crate::color::between(of(self.dark), of(self.light), t),
        }
    }
}

/// The colors of a frame: as they are, or looked up in the theme's.
#[derive(Clone, Copy)]
pub(crate) struct Paint<'a> {
    tokens: &'static [Token],
    now: Option<&'a [Color]>,
}

impl Paint<'_> {
    /// The colors as they are.
    #[cfg(test)]
    pub const PLAIN: Self = Self {
        tokens: &[],
        now: None,
    };

    #[cfg(test)]
    pub fn new(tokens: &'static [Token], now: &'static [Color]) -> Self {
        let now = Some(now);
        Self { tokens, now }
    }

    pub fn is_plain(self) -> bool {
        self.now.is_none()
    }

    #[inline]
    pub fn of(self, c: Color) -> Color {
        match self.now {
            None => c,
            Some(now) => look_up(c, self.tokens, now),
        }
    }

    /// The name of the token that a color of a frame is, for the dev tools.
    pub fn name_of(self, c: Color) -> Option<&'static str> {
        let named = self
            .tokens
            .iter()
            .enumerate()
            .filter(|(_, t)| !t.name.is_empty());
        let mut is = named.filter(|(i, t)| {
            let shown = self
                .now
                .map_or(&t.mark, |now| now.get(*i).unwrap_or(&t.mark));
            shown[..3] == c[..3]
        });
        is.next().map(|(_, t)| t.name)
    }

    pub fn boxed(self, b: &crate::BoxInstance) -> crate::BoxInstance {
        crate::BoxInstance {
            bg_color_start: self.of(b.bg_color_start),
            bg_color_end: self.of(b.bg_color_end),
            shadow_color: self.of(b.shadow_color),
            border_color: self.of(b.border_color),
            ..*b
        }
    }
}

struct State {
    asked: Option<Mode>,
    /// For a look at the other mode: `ruvi dev`, a snapshot.
    forced: Option<Mode>,
    /// The system's, if it says.
    system_dark: Option<bool>,
    set: Vec<(String, Color)>,
    /// Of the window whose turn it is.
    theme: &'static Theme,
    /// What each token is now.
    now: Vec<Color>,
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State {
        asked: None,
        forced: None,
        system_dark: None,
        set: Vec::new(),
        theme: &Theme::NONE,
        now: Vec::new(),
    }) };
    /// Whether that isn't what they are by default: asked for every color.
    static CHANGED: Cell<bool> = const { Cell::new(false) };
    /// Counts the changes.
    static STAMP: Cell<u32> = const { Cell::new(0) };
}

impl State {
    fn mode(&self) -> Mode {
        let own = self.forced.or(self.asked).or(self.theme.mode);
        own.unwrap_or_default()
    }

    fn dark(&self) -> bool {
        match self.mode() {
            Mode::Dark => true,
            Mode::Light => false,
            Mode::Auto => self.system_dark.unwrap_or(true),
        }
    }

    fn given(&self, name: &str) -> Option<Color> {
        let mut set = self.set.iter();
        set.find(|s| s.0 == name).map(|s| s.1)
    }

    fn work_out(&mut self) {
        let dark = self.dark();
        self.now.clear();
        for t in self.theme.tokens {
            let own = t.color(dark, self.theme.tokens, &self.now);
            let on = t.name.strip_prefix("on-").and_then(|n| self.given(n));
            let c = match (self.given(t.name), on) {
                (Some(c), _) => c,
                (None, Some(under)) => readable(under, own),
                _ => own,
            };
            self.now.push(c);
        }
        CHANGED.set(!dark || !self.set.is_empty());
    }

    fn changed(&mut self) {
        self.work_out();
        STAMP.set(STAMP.get().wrapping_add(1));
    }
}

/// `text` if it can be read on `under`, or else black or white.
fn readable(under: Color, text: Color) -> Color {
    if apart(text, under) >= 4.5 {
        text
    } else if apart(WHITE, under) >= apart(BLACK, under) {
        WHITE
    } else {
        BLACK
    }
}

/// Dark, light or what the system has, from now on and in every window.
///
/// The default is the `mode` of `<theme>` in a `<style>`. ruvi doesn't
/// remember what a user picked: keep [`mode`] with a [`crate::Saved`] and set
/// it again in the store's `init`.
pub fn set(mode: Mode) {
    STATE.with_borrow_mut(|s| {
        if s.asked != Some(mode) {
            s.asked = Some(mode);
            s.changed();
        }
    });
}

/// The mode the app is set to. With [`Mode::Auto`], [`is_dark`] says which it is.
pub fn mode() -> Mode {
    STATE.with_borrow(State::mode)
}

/// Whether the app is dark now. In a template: `is_dark()`.
pub fn is_dark() -> bool {
    STATE.with_borrow(State::dark)
}

/// Gives the color token `name` another value, in both modes:
/// `set_color("accent", ruvi::color::hex("#e11d48"))`.
///
/// A token that is an `on-` for it, like `on-accent`, becomes black or white
/// if it can't be read on the new color and wasn't set itself.
///
/// # Errors
///
/// If the app has no such token. The message names the closest.
pub fn set_color(name: &str, color: Color) -> Result<(), UnknownColor> {
    let color = now(color);
    STATE.with_borrow_mut(|s| {
        s.known(name)?;
        match s.set.iter_mut().find(|x| x.0 == name) {
            Some(x) if x.1 == color => return Ok(()),
            Some(x) => x.1 = color,
            None => s.set.push((name.into(), color)),
        }
        s.changed();
        Ok(())
    })
}

/// Gives the color token `name` the value it has in the `<style>` again.
///
/// # Errors
///
/// If the app has no such token.
pub fn reset_color(name: &str) -> Result<(), UnknownColor> {
    STATE.with_borrow_mut(|s| {
        s.known(name)?;
        let before = s.set.len();
        s.set.retain(|x| x.0 != name);
        if s.set.len() != before {
            s.changed();
        }
        Ok(())
    })
}

/// Undoes every [`set_color`].
pub fn reset_colors() {
    STATE.with_borrow_mut(|s| {
        if !s.set.is_empty() {
            s.set.clear();
            s.changed();
        }
    });
}

/// What the color token `name` is now.
pub fn color(name: &str) -> Option<Color> {
    STATE.with_borrow(|s| {
        let mut tokens = s.theme.tokens.iter();
        s.now.get(tokens.position(|t| t.name == name)?).copied()
    })
}

impl State {
    fn known(&self, name: &str) -> Result<(), UnknownColor> {
        let names = || self.theme.tokens.iter().map(|t| t.name);
        // In `main`, before there is a window, nobody can tell.
        if names().next().is_none() || !name.is_empty() && names().any(|n| n == name) {
            return Ok(());
        }
        Err(UnknownColor {
            name: name.into(),
            nearest: nearest(name, names().filter(|n| !n.is_empty())),
        })
    }
}

/// The one of `names` that `name` may be a misspelling of.
pub(crate) fn nearest(
    name: &str,
    names: impl Iterator<Item = &'static str>,
) -> Option<&'static str> {
    let near = names.map(|n| (distance(name, n), n)).min();
    near.filter(|(d, n)| *d <= n.len() / 3 + 1).map(|x| x.1)
}

/// How many letters to change, add or drop to get from `a` to `b`.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut before = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.iter().enumerate() {
            let swap = before + usize::from(x != *y);
            before = row[j + 1];
            row[j + 1] = swap.min(before + 1).min(row[j] + 1);
        }
    }
    row[b.len()]
}

/// What `c` is now, if it is a token.
#[inline]
pub(crate) fn now(c: Color) -> Color {
    match CHANGED.get() {
        true => STATE.with_borrow(|s| look_up(c, s.theme.tokens, &s.now)),
        false => c,
    }
}

/// It is the turn of a window with this theme.
pub(crate) fn enter(theme: &'static Theme) {
    crate::words::enter(theme.words);
    STATE.with_borrow_mut(|s| {
        if !std::ptr::eq(s.theme, theme) {
            s.theme = theme;
            s.work_out();
        }
    });
}

/// Whether any color is something else than by default.
pub(crate) fn changed() -> bool {
    CHANGED.get()
}

/// Something else that windows only show when they are written again changed:
/// the words of the kit.
pub(crate) fn touch() {
    STAMP.set(STAMP.get().wrapping_add(1));
}

/// Differs after every change.
pub(crate) fn stamp() -> u32 {
    STAMP.get()
}

/// The mode, if the app or its `<style>` says one.
pub(crate) fn asked() -> Option<Mode> {
    STATE.with_borrow(|s| s.forced.or(s.asked).or(s.theme.mode))
}

/// Shows the app in `mode`, whatever it asks for.
pub(crate) fn force(mode: Option<Mode>) {
    STATE.with_borrow_mut(|s| {
        if s.forced != mode {
            s.forced = mode;
            s.changed();
        }
    });
}

/// What the system has.
pub(crate) fn system(dark: bool) {
    STATE.with_borrow_mut(|s| {
        if s.system_dark != Some(dark) {
            s.system_dark = Some(dark);
            if s.mode() == Mode::Auto {
                s.changed();
            }
        }
    });
}

/// Undoes what a test did, for the next one on the same thread.
#[derive(Debug)]
pub(crate) struct Undo;

impl Drop for Undo {
    fn drop(&mut self) {
        crate::words::forget();
        // Not there any more when the thread ends.
        let _ = STATE.try_with(|s| {
            let Ok(mut s) = s.try_borrow_mut() else {
                return;
            };
            if s.asked.is_some() || s.forced.is_some() || !s.set.is_empty() {
                (s.asked, s.forced) = (None, None);
                s.set.clear();
                s.changed();
            }
        });
    }
}

/// Seconds that a change of the theme takes.
const EASE: f32 = 0.2;

/// The theme's colors as a window shows them.
#[derive(Debug, Default)]
pub(crate) struct Shown {
    /// The change that this is after.
    stamp: u32,
    /// Empty: what they are by default.
    now: Vec<Color>,
    /// What they were before the change.
    from: Vec<Color>,
    /// Seconds until they are what they should be.
    left: f32,
}

impl Shown {
    pub fn new() -> Self {
        let mut s = Self::default();
        s.go_to_end();
        s
    }

    /// All the way to what the theme is now.
    pub fn go_to_end(&mut self) {
        self.now.clear();
        if CHANGED.get() {
            STATE.with_borrow(|s| self.now.extend_from_slice(&s.now));
        }
        (self.stamp, self.left) = (stamp(), 0.0);
    }

    /// Whether the theme changed since this was last asked.
    pub fn is_old(&mut self) -> bool {
        std::mem::replace(&mut self.stamp, stamp()) != stamp()
    }

    /// Begins to turn into what the theme is now.
    pub fn turn(&mut self, theme: &'static Theme) {
        if self.now.is_empty() {
            for t in theme.tokens {
                self.now.push(t.color(true, theme.tokens, &self.now));
            }
        }
        self.from.clone_from(&self.now);
        self.left = EASE;
    }

    /// `dt` seconds later. Whether there is more to come.
    pub fn step(&mut self, dt: f32, reduced: bool) -> bool {
        if self.left <= 0.0 {
            return false;
        }
        self.left -= dt;
        if self.left <= 0.0 || reduced {
            self.go_to_end();
            return false;
        }
        let t = 1.0 - (self.left / EASE).powi(3);
        STATE.with_borrow(|s| {
            for ((now, from), to) in self.now.iter_mut().zip(&self.from).zip(&s.now) {
                *now = crate::color::between(*from, *to, t);
            }
        });
        true
    }

    pub fn paint(&self, theme: &'static Theme) -> Paint<'_> {
        Paint {
            tokens: theme.tokens,
            now: (!self.now.is_empty()).then_some(&self.now),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: Color = [0.1, 0.1, 0.1, 1.0];
    const LIGHT: Color = [0.9, 0.9, 0.9, 1.0];

    /// As `ruvi-build` marks a color; see `BITS`.
    const fn mark(c: Color, place: u32) -> Color {
        let r = f32::from_bits(c[0].to_bits() & !BITS | place & BITS);
        let b = f32::from_bits(c[2].to_bits() & !BITS);
        [r, c[1], b, c[3]]
    }

    const fn token(name: &'static str, dark: Color, light: Color, place: u32) -> Token {
        let mark = mark(dark, place);
        Token {
            name,
            mark,
            dark,
            light,
            mix: 0.0,
        }
    }

    const G: f32 = f32::from_bits(0.1f32.to_bits() & !BITS);
    const FLAT: Color = [0.1, G, 0.1, 1.0];

    static THEME: Theme = Theme {
        mode: None,
        tokens: &[
            token("bg", FLAT, LIGHT, 0),
            token("on-bg", [0.8, G, 0.8, 1.0], FLAT, 1),
            token("glass", [0.1, G, 0.1, 0.5], [0.9, 0.9, 0.9, 1.0], 2),
        ],
        fonts: &[],
        icons: &[],
        words: &[],
    };

    fn bg() -> Color {
        THEME.tokens[0].mark
    }

    #[test]
    fn eases_to_the_other_mode() {
        let _undo = Undo;
        enter(&THEME);
        let mut shown = Shown::new();
        assert!(shown.paint(&THEME).is_plain() && !shown.is_old());
        set(Mode::Light);
        assert!(shown.is_old() && !shown.is_old());
        shown.turn(&THEME);
        assert!(shown.step(0.05, false));
        let r = shown.paint(&THEME).of(bg())[0];
        assert!(r > 0.11 && r < 0.89, "on its way: {r}");
        // Back before it is there: from where it is.
        set(Mode::Dark);
        assert!(shown.is_old());
        shown.turn(&THEME);
        assert!(shown.step(0.01, false));
        assert!(shown.paint(&THEME).of(bg())[0] <= r);
        assert!(!shown.step(1.0, false));
        assert!(shown.paint(&THEME).is_plain(), "costs nothing again");
        set(Mode::Light);
        shown.turn(&THEME);
        assert!(!shown.step(0.001, true), "at once with reduced motion");
        assert_eq!(shown.paint(&THEME).of(bg()), LIGHT);
    }

    #[test]
    fn opacities_and_colors_that_are_no_token() {
        let _undo = Undo;
        enter(&THEME);
        set(Mode::Light);
        let [r, g, b, _] = bg();
        assert_eq!(now([r, g, b, 0.25])[3], 0.25);
        let glass = THEME.tokens[2].mark;
        assert_eq!(now(glass)[3], 1.0);
        assert_eq!(now([glass[0], glass[1], glass[2], 0.25])[3], 0.5);
        for c in [
            DARK,
            WHITE,
            BLACK,
            [f32::NAN; 4],
            [f32::INFINITY, -1.0, 0.0, 9.0],
        ] {
            let same = now(c).map(f32::to_bits) == c.map(f32::to_bits);
            assert!(same, "{c:?}");
        }
    }

    #[test]
    fn text_on_a_brand_can_be_read() {
        let _undo = Undo;
        enter(&THEME);
        set_color("bg", LIGHT).unwrap();
        assert_eq!(color("on-bg"), Some(BLACK));
        set_color("bg", BLACK).unwrap();
        assert!(apart(color("on-bg").unwrap(), BLACK) >= 4.5);
        set_color("on-bg", BLACK).unwrap();
        assert_eq!(color("on-bg"), Some(BLACK), "what the app says");
        reset_colors();
        assert!(!changed());
    }

    #[test]
    fn names() {
        let _undo = Undo;
        enter(&THEME);
        let e = set_color("glas", WHITE).unwrap_err().to_string();
        assert_eq!(e, "there is no color token 'glas'; did you mean 'glass'?");
        let e = reset_color("something").unwrap_err().to_string();
        assert_eq!(e, "there is no color token 'something'");
        assert!(set_color("", WHITE).is_err());
        assert_eq!(color("nothing"), None);
        for m in [Mode::Dark, Mode::Light, Mode::Auto] {
            assert_eq!(m.to_string().parse(), Ok(m));
        }
        assert!("night".parse::<Mode>().is_err());
        let paint = Shown::new();
        assert_eq!(paint.paint(&THEME).name_of(bg()), Some("bg"));
        assert_eq!(paint.paint(&THEME).name_of(WHITE), None);
    }

    #[test]
    fn auto_follows_the_system() {
        let _undo = Undo;
        enter(&THEME);
        set(Mode::Auto);
        assert!(is_dark(), "until the system says");
        let before = stamp();
        system(false);
        assert!(!is_dark() && stamp() != before);
        set(Mode::Dark);
        let before = stamp();
        system(true);
        assert!(is_dark() && stamp() == before, "of no interest now");
        force(Some(Mode::Light));
        assert!(!is_dark() && mode() == Mode::Light);
        force(None);
        assert_eq!(mode(), Mode::Dark);
    }
}
