//! A counter, Pinia style: the store is plain Rust (`ui/counter.rs`), the UI
//! is `ui/app.rui`. Nothing here touches the UI: rui sees what the actions
//! changed and redraws just that.

rui::main!("app");
