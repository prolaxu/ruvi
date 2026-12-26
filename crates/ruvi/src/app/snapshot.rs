//! `RUVI_SNAPSHOT=out.png`: draw one frame to a file and exit, without a
//! window or a desktop. [`shoot`] also takes the screenshots of tests.

use super::{Control, Event, View, WindowConfig};
use crate::background::Bell;
use crate::clock::Instant;
use crate::engine::{Engine, Fonts};
use crate::render::Renderer;
use crate::theme::Mode;
use crate::Error;
use std::ffi::OsString;
use std::time::Duration;

/// What to draw, from the `RUVI_SNAPSHOT*` variables.
#[derive(Debug, Default)]
pub(super) struct Snapshot {
    path: OsString,
    /// `RUVI_SNAPSHOT_SCROLL=600`: the page scrolled down that far.
    scroll: Option<f32>,
    /// `RUVI_SNAPSHOT_AREA=300`: every `<scroll>` area scrolled that far.
    area: Option<f32>,
    /// `RUVI_SNAPSHOT_CURSOR=x,y`: the pointer there, for tooltips.
    cursor: Option<(f32, f32)>,
    /// `RUVI_SNAPSHOT_SCALE=2`: as on a HiDPI screen.
    scale: Option<f32>,
    /// `RUVI_SNAPSHOT_THEME=light`, or `dark`: whatever the app is set to.
    theme: Option<Mode>,
}

impl Snapshot {
    /// `None` unless `RUVI_SNAPSHOT` is set.
    pub fn from_env() -> Option<Self> {
        let var = |name: &str| std::env::var(name).ok();
        let number = |name: &str| var(name)?.trim().parse().ok();
        Some(Self {
            path: std::env::var_os("RUVI_SNAPSHOT")?,
            scroll: number("RUVI_SNAPSHOT_SCROLL"),
            area: number("RUVI_SNAPSHOT_AREA"),
            scale: number("RUVI_SNAPSHOT_SCALE").filter(|s| (0.1..=8.0).contains(s)),
            theme: var("RUVI_SNAPSHOT_THEME").and_then(|v| match v.parse() {
                Ok(mode) => Some(mode),
                Err(e) => {
                    crate::util::say(&format!("RUVI_SNAPSHOT_THEME: {e}"));
                    None
                }
            }),
            cursor: var("RUVI_SNAPSHOT_CURSOR").and_then(|v| pair(&v, ',')),
        })
    }

    /// Scrolls and points as asked, before the frame is made.
    fn set_up<V: View>(&self, engine: &mut Engine<V>, fonts: &mut dyn Fonts) {
        // Lay out first, to know how far things scroll.
        engine.layout(fonts);
        engine.jump_to(self.scroll, self.area);
        if let Some(at) = self.cursor {
            engine.set_cursor(at);
        }
    }

    /// Starts the app, draws one frame of it and writes it out.
    pub fn take<V: View>(
        &self,
        config: &WindowConfig,
        mut engine: Engine<V>,
        handler: &mut dyn FnMut(&mut V, Event<'_>, &mut Control),
    ) -> Result<(), Error> {
        let mut r = Renderer::offscreen(engine.size(), self.scale.unwrap_or(1.0))?;
        crate::theme::force(self.theme);
        engine.deliver(Event::Start, handler);
        wait_for_work(&mut engine);
        // Not on the way there from the other mode.
        engine.skip_theme();
        self.set_up(&mut engine, r.fonts());
        shoot(&mut r, config, &mut engine, self.path.as_ref())
    }
}

/// Gives work begun at the start up to ten seconds, to show what it finds.
pub(super) fn wait_for_work<V: View>(engine: &mut Engine<V>) {
    let end = Instant::now() + Duration::from_secs(10);
    let left = || end.saturating_duration_since(Instant::now());
    while let Ok(true) = Bell::here().wait(left()) {
        engine.background();
    }
}

/// Draws the next frame of `engine` to the file `path`.
pub(crate) fn shoot<V: View>(
    r: &mut Renderer,
    config: &WindowConfig,
    engine: &mut Engine<V>,
    path: &std::path::Path,
) -> Result<(), Error> {
    r.set_meta(engine.meta());
    make_frame(engine, r, config, 0.0);
    r.capture(&engine.frame)?.write(path)
}

/// Makes a frame `dt` seconds after the last one and hands the renderer its
/// pictures. Returns true while something is moving.
pub(super) fn make_frame<V: View>(
    engine: &mut Engine<V>,
    r: &mut Renderer,
    config: &WindowConfig,
    dt: f32,
) -> bool {
    let moving = engine.frame(dt, r.fonts());
    r.set_background(engine.colors().of(config.background));
    r.begin_images();
    engine.images(|index, src, fit| r.show_image(index, src, fit));
    engine.preloads(|src| r.preload_image(src));
    moving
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
