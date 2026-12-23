//! Mission Control, used the way a user would.

use mission_control::app::{step, MissionControl};
use mission_control::ui::{self, UiState};
use ruvi::testing::Screen;

fn open(page: &str) -> Screen<UiState, MissionControl> {
    let mut s = Screen::with_app(UiState::new(), MissionControl::default());
    s.resize(1280.0, 820.0);
    s.click(page);
    s
}

/// The next `n` frames, as the clock makes them.
fn run(s: &mut Screen<UiState, MissionControl>, n: usize) {
    for _ in 0..n {
        step(s.ui_mut());
        s.update();
    }
}

/// Saves a picture when `SHOTS` names a folder.
fn shoot(s: &mut Screen<UiState, MissionControl>, name: &str) {
    if let Some(dir) = std::env::var_os("SHOTS") {
        let path = std::path::Path::new(&dir).join(name);
        s.screenshot(&ui::WINDOW, path).expect("a GPU");
    }
}

#[test]
fn the_charts_move() {
    let mut s = open("Live");
    let before = s.ui().live.lines[0].y1;
    run(&mut s, 30);
    assert_ne!(s.ui().live.lines[0].y1, before);
    assert_eq!(
        (s.ui().live.lines.len(), s.ui().live.cells.len()),
        (956, 1440)
    );
    shoot(&mut s, "live.png");
    s.check();
}

#[test]
fn a_hundred_thousand_rows_sort_and_search() {
    let mut s = open("Traces");
    assert!(s.shows("100,000 of 100,000 requests"));
    s.click("Latency");
    s.click("Latency");
    let rows = &s.ui().traces.rows;
    assert!(
        rows.windows(2).all(|w| w[0].latency >= w[1].latency),
        "slowest first"
    );
    shoot(&mut s, "traces.png");
    s.click("Search services and regions");
    s.type_text("billing");
    let rows = &s.ui().traces.rows;
    assert!(rows.len() > 10_000 && rows.iter().all(|r| r.service == "billing-worker"));
    run(&mut s, 31);
    s.click_nth("billing-worker", 2);
    assert!(s.ui().traces.picked.ends_with("to billing-worker"));
    s.check();
}

/// Only the rows in view are compared with what is shown; the others must
/// still be right once they come into view.
#[test]
fn rows_out_of_view_are_not_forgotten() {
    let mut s = open("Traces");
    s.ui_mut().traces.rows[3].service = "in-view";
    s.ui_mut().traces.rows[400].service = "far-below";
    s.update();
    assert!(s.shows("in-view") && !s.shows("far-below"));
    s.point_at(600.0, 400.0);
    s.wheel(390.0 * 36.0);
    s.settle();
    assert!(
        s.shows("far-below") && !s.shows("in-view"),
        "{:?}",
        s.texts()
    );
    s.ui_mut().traces.rows[401].service = "just-now";
    s.update();
    assert!(s.shows("just-now"));
    s.ui_mut().traces.rows.truncate(5);
    s.update();
    s.settle();
    assert!(s.shows("in-view") && !s.shows("just-now"));
}

#[test]
fn a_card_goes_where_it_is_dropped() {
    let mut s = open("Board");
    s.check();
    let from = s.place_of("Check the fuel lines").expect("the card");
    let to = s.place_of("Heat shield report").expect("a card");
    // Half way, it is in hand above the others.
    s.hold((from.x + 20.0, from.y + 20.0), (to.x + 60.0, to.y + 75.0));
    assert!(s.ui().board.carrying);
    assert_eq!(s.ui().board.over, 2);
    shoot(&mut s, "board.png");
    s.let_go();
    let names = |c: usize| -> Vec<String> {
        let cards = &s.ui().board.columns[c].cards;
        cards.iter().map(|t| t.title.clone()).collect()
    };
    assert_eq!(names(2), ["Heat shield report", "Check the fuel lines"]);
    assert_eq!(names(0).len(), 3);
    assert!(!s.ui().board.carrying);
}

#[test]
fn nodes_move_and_join() {
    let mut s = open("Pipeline");
    s.check();
    let at = s.place_of("Telemetry").expect("the node");
    let wire = s.ui().graph.wires[0].y1;
    s.drag_at((at.x + 10.0, at.y + 5.0), (at.x + 40.0, at.y + 65.0));
    let node = &s.ui().graph.nodes[0];
    assert_eq!((node.x, node.y), (90.0, 180.0));
    assert_eq!(
        s.ui().graph.wires[0].y1,
        wire + 60.0,
        "its wire comes along"
    );
    // From the dot right of Alerts' neighbour to another node.
    let n = |s: &Screen<UiState, MissionControl>, i: usize| {
        let top = s
            .place_of("Pipeline")
            .map_or(0.0, |_| s.drawn()[ui::BOX_CANVAS].rect[1]);
        let n = &s.ui().graph.nodes[i];
        (n.x, n.y + top)
    };
    let (from, to) = (n(&s, 1), n(&s, 6));
    s.hold((from.0 + 168.0, from.1 + 36.0), (to.0 + 40.0, to.1 + 30.0));
    assert!(s.ui().graph.pulling);
    shoot(&mut s, "graph.png");
    s.let_go();
    assert_eq!(s.ui().graph.wires.len(), 8);
    assert!(!s.ui().graph.pulling);
}
