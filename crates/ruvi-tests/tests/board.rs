//! A `<scroll>` in the rows of a `v-for`: each scrolls on its own.

use ruvi::testing::Screen;

mod ui {
    ruvi::include_ui!("board");
}

fn screen() -> Screen<ui::UiState> {
    Screen::with_size(ui::UiState::new(), 600.0, 400.0)
}

/// Clicks at the top of column `c`'s cards.
fn top_of(s: &mut Screen<ui::UiState>, c: usize) -> String {
    s.click_at(200.0 * c as f32 + 60.0, 40.0);
    s.ui().board.chosen.clone()
}

#[test]
fn each_column_scrolls_on_its_own() {
    let mut s = screen();
    assert_eq!(top_of(&mut s, 1), "1-0");
    s.wheel(120.0);
    assert_eq!(top_of(&mut s, 1), "1-3", "the one under the pointer moved");
    assert_eq!(top_of(&mut s, 0), "0-0", "the others didn't");
    assert_eq!(top_of(&mut s, 2), "2-0");
    s.wheel(5000.0);
    s.wheel(-40.0);
    assert_ne!(top_of(&mut s, 2), "2-0");
    assert_eq!(top_of(&mut s, 1), "1-3");
    s.check();
}

#[test]
fn cards_are_cut_off_at_their_own_column() {
    let mut s = screen();
    s.click_at(260.0, 300.0);
    assert_eq!(s.ui().board.chosen, "", "past the column's edge");
    s.click("2-9");
    assert_eq!(s.ui().board.chosen, "2-9", "click() scrolls that column");
    assert_eq!(top_of(&mut s, 0), "0-0");
}

#[test]
fn an_area_shrinks_with_its_cards_and_goes_with_its_column() {
    let mut s = screen();
    s.point_at(260.0, 40.0);
    s.wheel(5000.0);
    s.ui_mut().board.columns[1].cards.truncate(2);
    s.update();
    assert_eq!(top_of(&mut s, 1), "1-0", "short enough not to scroll");
    s.ui_mut().board.columns.clear();
    s.update();
    s.point_at(260.0, 40.0);
    s.wheel(100.0);
    s.ui_mut().board.columns = (5..8).map(ui::Column::numbered).collect();
    s.update();
    assert_eq!(top_of(&mut s, 1), "6-0");
    s.check();
}

#[test]
fn one_that_scrolls_sideways_in_a_row() {
    let mut s = screen();
    s.point_at(60.0, 40.0);
    s.wheel(5000.0);
    // The first column's is on screen now, at its bottom.
    let at = s.place_of("wide").unwrap();
    assert!(at.x < 200.0 && at.y > 20.0 && at.y < 220.0, "{at:?}");
    s.point_at(60.0, at.y + 2.0);
    s.wheel_sideways(50.0);
    assert_eq!(s.place_of("wide").unwrap().x, at.x - 50.0);
    s.check();
}

#[test]
fn holds_up_under_stress() {
    let card = |n: usize| ui::Card {
        name: n.to_string(),
    };
    crate::stress::stress(screen, |ui, n| match ui.board.columns.last_mut() {
        Some(c) if n % 4 > 0 => crate::stress::shuffle(&mut c.cards, n / 4, card),
        _ => crate::stress::shuffle(&mut ui.board.columns, n / 4, ui::Column::numbered),
    });
}
