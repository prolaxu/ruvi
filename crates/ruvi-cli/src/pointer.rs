//! The tools window as an [`App`](ruvi::App): what the pointer is over there
//! is marked in the app, and `?` lists the keys.

use crate::ui::UiState;
use ruvi::{Control, KeyPress};

pub struct Pointer;

impl ruvi::App<UiState> for Pointer {
    fn hover(
        &mut self,
        ui: &mut UiState,
        id: Option<&'static str>,
        item: Option<usize>,
        _: &mut Control,
    ) {
        ui.tools.point_at(id.unwrap_or(""), item);
    }

    fn key(&mut self, ui: &mut UiState, key: KeyPress<'_>, _: &mut Control) {
        if key.typed() == Some("?") {
            ui.tools.help = !ui.tools.help;
        }
    }
}
