//! The whole app on this machine's own processes, used the way a user would.
#![cfg(target_os = "linux")]

use rs_process_manager::{app::ProcessManager, ui};
use ruvi::testing::Screen;
use ruvi::NamedKey;

#[test]
fn filter_sort_and_ask_to_end() {
    let mut s = Screen::with_app(ui::UiState::new(), ProcessManager::new());
    assert!(s.shows("Processes") && s.shows("CORES"), "{:?}", s.texts());
    assert!(!s.ui().table.procs.is_empty(), "this test is a process");
    s.check();

    // A header sorts, and again the other way.
    assert!(s.shows("CPU ↓"));
    s.click("PID");
    assert!(s.shows("PID ↑"));
    let pids: Vec<i32> = s.ui().table.procs.iter().map(|p| p.pid).collect();
    assert!(pids.is_sorted(), "{pids:?}");
    s.click("PID ↑");
    assert!(s.shows("PID ↓"));

    // Typing filters; Esc clears.
    let me = std::process::id().to_string();
    s.type_text(&me);
    let mine = |s: &Screen<_, _>| -> bool {
        let ui: &ui::UiState = s.ui();
        ui.table.procs.iter().any(|p| p.pid.to_string() == me)
    };
    assert!(mine(&s));
    s.type_text("no such process");
    assert!(s.shows("No matching processes"));
    s.press(NamedKey::Escape);
    assert_eq!(s.ui().table.search, "");

    // Ending needs a selection, and asks first.
    s.click("End task");
    assert!(s.ui().notice.error, "nothing is selected");
    s.press(NamedKey::ArrowDown);
    s.click("End task");
    assert!(s.ui().notice.confirming() && s.shows("Force kill"));
    s.click("Cancel");
    assert!(!s.ui().notice.confirming());
}
