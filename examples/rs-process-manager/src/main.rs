use rs_process_manager::{app::ProcessManager, ui};

fn main() -> Result<(), ruvi::Error> {
    ruvi::launch(ui::WINDOW, ui::UiState::new(), ProcessManager::new())
}
