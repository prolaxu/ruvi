// No console window beside the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use mission_control::{app::MissionControl, ui};

/// `mission-control [live|traces|board|graph] [nodes]`: the page to open, and
/// how many overlapping nodes the graph has, to see what that costs.
fn main() -> Result<(), ruvi::Error> {
    let mut state = ui::UiState::new();
    if let Some(page) = std::env::args().nth(1) {
        state.nav.at = page;
    }
    if let Some(nodes) = std::env::args().nth(2).and_then(|n| n.parse().ok()) {
        state.graph.fill(nodes);
    }
    ruvi::launch(ui::WINDOW, state, MissionControl::default())
}
