//! An `App`: its handlers, `view` and `Control`.

use rui::testing::Screen;
use rui::{Click, Control, KeyPress};

mod ui {
    rui::include_ui!("app");
}

#[derive(Default)]
struct Counter {
    n: u32,
    hovered: Option<&'static str>,
}

impl rui::App<ui::UiState> for Counter {
    fn start(&mut self, _: &mut ui::UiState, _: &mut Control) {
        self.n = 40;
    }

    fn tick(&mut self, _: &mut ui::UiState, _: &mut Control) {
        self.n += 1;
    }

    fn click(&mut self, _: &mut ui::UiState, click: Click, _: &mut Control) {
        if click.id == "plus" {
            self.n += 10;
        }
    }

    fn key(&mut self, _: &mut ui::UiState, key: KeyPress<'_>, ctl: &mut Control) {
        if key.is_char('q') {
            ctl.exit();
        }
    }

    fn hover(
        &mut self,
        _: &mut ui::UiState,
        id: Option<&'static str>,
        _: Option<usize>,
        _: &mut Control,
    ) {
        self.hovered = id;
    }

    fn view(&self, ui: &mut ui::UiState) {
        ui.shown.n = self.n;
    }
}

#[test]
fn events_reach_the_app_and_its_view_is_shown() {
    let mut s = Screen::with_app(ui::UiState::new(), Counter::default());
    assert!(s.shows("40"), "start: {:?}", s.texts());
    s.tick();
    assert!(s.shows("41"));
    s.click("Plus");
    assert!(s.shows("51"));
    assert_eq!(s.app().hovered, Some("plus"));
    assert!(!s.exited());
    s.type_text("q");
    assert!(s.exited());
}
