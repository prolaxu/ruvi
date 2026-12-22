use rs_process_manager::{app::ProcessManager, ui};

fn main() -> Result<(), rui::Error> {
    rui::launch(ui::WINDOW, ui::UiState::new(), ProcessManager::new())
}
