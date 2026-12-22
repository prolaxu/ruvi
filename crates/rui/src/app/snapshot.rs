//! `RUI_SNAPSHOT=out.ppm`: draw one frame to a file and exit.

use super::View;
use crate::engine::{Engine, Fonts};
use std::ffi::OsString;

/// What to draw, from the `RUI_SNAPSHOT*` variables.
#[derive(Debug, Default)]
pub(super) struct Snapshot {
    pub path: OsString,
    /// `RUI_SNAPSHOT_SCROLL=600`: the page scrolled down that far.
    scroll: Option<f32>,
    /// `RUI_SNAPSHOT_AREA=300`: every `<scroll>` area scrolled that far.
    area: Option<f32>,
    /// `RUI_SNAPSHOT_CURSOR=x,y`: the pointer there, for tooltips.
    cursor: Option<(f32, f32)>,
}

impl Snapshot {
    /// `None` unless `RUI_SNAPSHOT` is set.
    pub fn from_env() -> Option<Self> {
        let var = |name: &str| std::env::var(name).ok();
        let number = |name: &str| var(name)?.trim().parse().ok();
        Some(Self {
            path: std::env::var_os("RUI_SNAPSHOT")?,
            scroll: number("RUI_SNAPSHOT_SCROLL"),
            area: number("RUI_SNAPSHOT_AREA"),
            cursor: var("RUI_SNAPSHOT_CURSOR").and_then(|v| pair(&v, ',')),
        })
    }

    /// Scrolls and points as asked, before the frame is made.
    pub fn set_up<V: View>(&self, engine: &mut Engine<V>, fonts: &mut dyn Fonts) {
        // Lay out first, to know how far things scroll.
        engine.layout(fonts);
        engine.jump_to(self.scroll, self.area);
        if let Some(at) = self.cursor {
            engine.set_cursor(at);
        }
    }
}

/// Two values split by `sep`, like `800x600`.
pub(super) fn pair<T: std::str::FromStr>(s: &str, sep: char) -> Option<(T, T)> {
    let (a, b) = s.split_once(sep)?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::pair;

    #[test]
    fn pairs() {
        assert_eq!(pair("800x600", 'x'), Some((800u32, 600)));
        assert_eq!(pair(" 1.5, 2 ", ','), Some((1.5f32, 2.0)));
        assert_eq!(pair::<u32>("800", 'x'), None);
    }
}
