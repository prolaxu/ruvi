//! For developing an app: finds problems in what a UI shows, and saves and
//! loads its state. Tests use it through [`crate::testing::Screen`]
//! (`check`, `issues`, `monkey`), `ruvi dev` over a socket.
//!
//! Debug builds only: in a release build the generated code gives these
//! tools nothing to read.

mod hub;
mod state;
mod value;

pub use hub::{connect, dial, read, rules, send, set_rules, Wire};
pub use state::{fields, State};
pub use value::Value;

use crate::Rect;
use std::fmt;

/// What the compiler knows about a UI, for the dev tools.
#[derive(Debug)]
pub struct Info {
    /// The crate's folder; `file`s are relative to it.
    pub root: &'static str,
    /// The app's `.rui` file.
    pub source: &'static str,
    pub background: [f32; 4],
    pub size: (f32, f32),
    pub min_size: (f32, f32),
    /// Every element and use of a component, parents first.
    pub origins: &'static [Origin],
    /// Each box's element: its place in `origins` from 1, 0 for none.
    pub boxes: &'static [usize],
    /// Each label's.
    pub texts: &'static [usize],
}

/// Where an element was written.
#[derive(Debug, PartialEq)]
pub struct Origin {
    pub tag: &'static str,
    /// A path, or `ruvi:...` for a built-in component.
    pub file: &'static str,
    pub line: u32,
    pub col: u32,
    /// The element around it: its place in `origins` from 1, 0 for none.
    pub parent: usize,
    /// How it lays out what is in it, from each window width on; none if
    /// there is nothing to say.
    pub layout: &'static [Layout],
}

impl Origin {
    /// Whether it is an element that only holds others, and no component.
    pub fn lays_out(&self) -> bool {
        ["row", "col", "box", "scroll"].contains(&self.tag)
    }
}

/// The numbers and words an element's classes and attributes came to.
#[derive(Debug, PartialEq)]
pub struct Layout {
    /// From this window width on.
    pub from: f32,
    /// `column`, `row`, `wrap`, `grid`, `text` or `list`.
    pub flow: &'static str,
    /// Top, right, bottom, left.
    pub margin: [f32; 4],
    pub padding: [f32; 4],
    /// Between children, and between lines.
    pub gap: [f32; 2],
    pub justify: &'static str,
    pub align: &'static str,
    /// `fill`, `fit`, `64`, `50%`, or `follows state`.
    pub width: &'static str,
    pub height: &'static str,
    /// `min-width 48, max-width 320`.
    pub limits: &'static str,
}

impl Layout {
    /// For the socket.
    pub(crate) fn save(&self) -> Value {
        Value::map([
            ("flow", self.flow.into()),
            ("margin", self.margin.to_vec().into()),
            ("padding", self.padding.to_vec().into()),
            ("gap", self.gap.to_vec().into()),
            ("justify", self.justify.into()),
            ("align", self.align.into()),
            ("width", self.width.into()),
            ("height", self.height.into()),
            ("limits", self.limits.into()),
        ])
    }
}

impl Info {
    /// Element `n`, counted from 1.
    pub fn origin(&self, n: usize) -> Option<&'static Origin> {
        self.origins.get(n.checked_sub(1)?)
    }

    /// The window widths to look for problems at, starting with `now`: as
    /// narrow as it can get (but at least 360), a tablet's, and a wide one.
    pub fn widths(&self, now: f32) -> Vec<f32> {
        let least = self.min_size.0;
        let mut all = vec![now, least.max(360.0), 768.0, 1600.0];
        all.retain(|w| *w == now || *w >= least);
        all.dedup();
        all
    }

    /// The nearest element around (or at) `n` that the app wrote itself: for
    /// what is inside a built-in component, where that is used.
    pub fn in_app(&self, mut n: usize) -> usize {
        while let Some(o) = self.origin(n).filter(|o| o.file.starts_with("ruvi:")) {
            n = o.parent;
        }
        n
    }
}

/// How bad an [`Issue`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Something can't be seen or used.
    Error,
    /// It looks wrong, or is hard to use.
    Warning,
    /// It works; some people will have trouble with it.
    Hint,
}

impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warning => "warning",
            Level::Hint => "hint",
        }
    }
}

/// A problem in what the UI shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub level: Level,
    /// A short name that stays the same: `cut-off`, `contrast`, ...
    pub kind: &'static str,
    pub message: String,
    /// The element, by its place in [`Info::origins`] from 1; 0 if it is
    /// about the whole UI.
    pub origin: usize,
    /// Where the app wrote it: `ui/app.rui:12:5`.
    pub place: String,
    /// Where it is in the window.
    pub rect: Option<Rect>,
    /// How many rows or copies have it.
    pub times: usize,
}

impl Issue {
    /// For the socket.
    pub(crate) fn save(&self) -> Value {
        let r = self.rect.unwrap_or_default();
        Value::map([
            ("level", self.level.name().into()),
            ("kind", self.kind.into()),
            ("message", self.message.as_str().into()),
            ("n", self.origin.into()),
            ("place", self.place.as_str().into()),
            ("times", self.times.into()),
            ("rect", vec![r.x, r.y, r.w, r.h].into()),
        ])
    }
}

impl fmt::Display for Issue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (level, kind) = (self.level.name(), self.kind);
        write!(f, "{level}[{kind}]: {}", self.message)?;
        if !self.place.is_empty() {
            write!(f, "\n  at {}", self.place)?;
        }
        if self.times > 1 {
            write!(f, " ({} times)", self.times)?;
        }
        Ok(())
    }
}
