//! A thin line at the edge of the window that fills while the app waits for a
//! server or a file:
//!
//! ```ignore
//! ruvi::loading_bar::start();
//! self.load.run(|| fetch_news());
//! // and in `on_background`, when it is there
//! ruvi::loading_bar::stop();
//! ```
//!
//! The page needs a `<loading-bar />` of `ruvi:kit`. Call these in an action,
//! on the UI's thread.

use std::cell::Cell;

/// How many are on their way, and how far they are, if somebody said it.
type State = (u32, Option<f32>);

thread_local! {
    static STATE: Cell<State> = const { Cell::new((0, None)) };
}

/// Something is on its way. The line comes, and creeps on by itself. Called
/// more than once, it stays until each has called [`stop`].
pub fn start() {
    let (n, at) = STATE.get();
    STATE.set((n + 1, at.filter(|_| n > 0)));
    crate::loading::changed();
}

/// How much is done, from 0 to 1. It goes there, and no further by itself.
/// Without a [`start`] before it, nothing happens.
pub fn set(done: f32) {
    let (n, _) = STATE.get();
    if n > 0 && !done.is_nan() {
        STATE.set((n, Some(done.clamp(0.0, 1.0))));
        crate::loading::changed();
    }
}

/// One of them is there. With the last one the line fills up and goes.
pub fn stop() {
    let (n, at) = STATE.get();
    if n > 0 {
        STATE.set((n - 1, at.filter(|_| n > 1)));
        crate::loading::changed();
    }
}

/// Whether something is on its way, and how far it is if [`set`] said it.
pub fn now() -> (bool, Option<f32>) {
    let (n, at) = STATE.get();
    (n > 0, at)
}
