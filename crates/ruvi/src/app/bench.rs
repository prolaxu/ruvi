//! `RUVI_BENCH=300`: runs the app for that many frames as fast as they come,
//! without a window, and prints how long each part of a frame takes. Each
//! frame is a tick and finding what it changed, a layout, and a drawing the
//! GPU finished.

use super::snapshot::{make_frame, wait_for_work};
use super::{Control, Event, View, WindowConfig};
use crate::clock::Instant;
use crate::engine::Engine;
use crate::render::Renderer;
use crate::Error;
use std::time::Duration;

/// How many frames, if asked for.
pub(super) fn frames() -> Option<usize> {
    let n = std::env::var("RUVI_BENCH").ok()?.trim().parse().ok()?;
    Some(usize::max(n, 1))
}

pub(super) fn run<V: View>(
    frames: usize,
    config: &WindowConfig,
    mut engine: Engine<V>,
    handler: &mut dyn FnMut(&mut V, Event<'_>, &mut Control),
) -> Result<(), Error> {
    let mut r = Renderer::offscreen(engine.size(), 1.0)?;
    r.set_background(config.background);
    r.set_meta(engine.meta());
    engine.deliver(Event::Start, handler);
    wait_for_work(&mut engine);
    // The first ones load fonts and fill caches.
    let warm_up = 10;
    let target = r.target();
    let mut parts: [Vec<Duration>; 4] = Default::default();
    for n in 0..frames + warm_up {
        let start = Instant::now();
        engine.deliver(Event::Tick, handler);
        let ticked = Instant::now();
        make_frame(&mut engine, &mut r, 1.0 / 60.0);
        let laid_out = Instant::now();
        r.draw_and_wait(&engine.frame, &target)?;
        let done = Instant::now();
        if n >= warm_up {
            parts[0].push(ticked - start);
            parts[1].push(laid_out - ticked);
            parts[2].push(done - laid_out);
            parts[3].push(done - start);
        }
    }
    let boxes = engine.frame.boxes.iter().filter(|b| b.rect[2] > 0.0);
    println!("{frames} frames, {} boxes in the last one", boxes.count());
    println!("{:<8}{:>9}{:>9}{:>9}", "ms", "median", "99%", "worst");
    for (name, times) in ["update", "layout", "draw", "all"].iter().zip(&mut parts) {
        times.sort_unstable();
        let at = |part: f32| {
            let k = ((times.len() - 1) as f32 * part).round() as usize;
            times[k].as_secs_f32() * 1000.0
        };
        println!("{name:<8}{:>9.2}{:>9.2}{:>9.2}", at(0.5), at(0.99), at(1.0));
    }
    Ok(())
}
