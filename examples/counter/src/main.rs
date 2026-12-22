use counter::ui;

fn main() -> Result<(), rui::Error> {
    rui::launch(ui::WINDOW, ui::UiState::new(), ())
}
