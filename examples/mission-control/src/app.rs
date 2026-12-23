//! The clock: moves the open page on, and counts frames.

use crate::ui::UiState;
use ruvi::Control;
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct MissionControl {
    frames: u32,
    /// Since when `frames` counts, and the time spent moving things on.
    since: Option<Instant>,
    work: Duration,
}

impl ruvi::App<UiState> for MissionControl {
    fn start(&mut self, _: &mut UiState, ctl: &mut Control) {
        ctl.every(Duration::from_micros(16_667));
    }

    fn tick(&mut self, ui: &mut UiState, _: &mut Control) {
        let began = Instant::now();
        if !ui.nav.paused {
            step(ui);
        }
        self.work += began.elapsed();
        self.frames += 1;
        let since = *self.since.get_or_insert(began);
        let passed = since.elapsed();
        if passed >= Duration::from_millis(500) {
            ui.nav.fps = (self.frames as f32 / passed.as_secs_f32()).round();
            ui.nav.work = self.work.as_secs_f32() * 1000.0 / self.frames as f32;
            *self = Self::default();
        }
    }
}

/// Moves the open page on by one frame.
pub fn step(ui: &mut UiState) {
    match ui.nav.at.as_str() {
        "live" => ui.live.step(),
        "traces" => ui.traces.step(),
        "graph" => ui.graph.step(),
        _ => {}
    }
}
