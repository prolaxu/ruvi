//! `<data-table>` with many rows.
use ruvi::testing::Screen;
use std::time::Instant;

mod ui {
    ruvi::include_ui!("table");
}

fn screen() -> Screen<ui::UiState> {
    Screen::new(ui::UiState::new())
}

/// How long the parts take with 10,000 rows, by hand:
/// `cargo test -p ruvi-tests --test pages -- table::speed --ignored --nocapture`.
#[test]
#[ignore = "only measures"]
fn speed() {
    let mut s = screen();
    for paged in [true, false] {
        s.ui_mut().staff.paged = paged;
        s.update();
        let mut time = |what: &str, f: &mut dyn FnMut(&mut Screen<ui::UiState>)| {
            let at = Instant::now();
            for _ in 0..5 {
                f(&mut s);
            }
            let ms = at.elapsed().as_secs_f64() * 200.0;
            println!("paged {paged}, {what}: {ms:.1} ms");
        };
        time("nothing changed", &mut |s| s.update());
        let mut n = 0;
        time("something else changed", &mut |s| {
            n += 1;
            s.ui_mut().staff.said = format!("{n}");
            s.update();
        });
        time("one row changed", &mut |s| {
            s.ui_mut().staff.people[3].pay += 1.0;
            s.update();
        });
        time("filter", &mut |s| {
            let now = &mut s.ui_mut().staff.search;
            *now = if now.is_empty() {
                "Kyo".into()
            } else {
                String::new()
            };
            s.update();
        });
        time("sort by a click", &mut |s| s.click("Name"));
        time("pick all shown", &mut |s| s.reader_press("Select all"));
        time("resize", &mut |s| {
            n += 1;
            s.resize(900.0 + n as f32, 800.0);
        });
        time("wheel", &mut |s| s.wheel(-300.0));
    }
}

#[test]
fn a_row_far_down_changes() {
    let mut s = screen();
    s.click("Name");
    s.ui_mut().staff.people[9_000].name = "Aaron".into();
    s.update();
    let shown = s.texts();
    let first = shown
        .iter()
        .position(|t| *t == "Aaron")
        .expect("the first name");
    assert_eq!(shown[first - 1..first + 2], ["9000", "Aaron", "Perth"]);
    s.ui_mut().staff.search = "aar".into();
    s.update();
    assert!(s.shows("1-1 of 1"), "{:?}", s.texts());
}
