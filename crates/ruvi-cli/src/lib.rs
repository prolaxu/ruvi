//! The `ruvi` command.
//!
//! - `new`: makes an app from `template/`
//! - `check`: finds mistakes in `.rui` files without building anything
//! - `pack`: makes a phone app
//! - `term`: colors, and what to say when a command is misspelled
//!
//! `ruvi dev`, on Unix:
//!
//! - `runner`: builds the app, runs it, and runs it again after a change
//! - `socket`: talks to the running app, and keeps its state for the next run
//! - `first_page`: looks an app over without a window, for `ruvi check`
//! - `edit`: changes classes in `.rui` files
//! - `rows`: turns what the app says into rows for the tools window
//! - `ui/`: the tools window itself, a ruvi app

pub mod check;
pub mod new;
pub mod pack;
pub mod term;

#[cfg(unix)]
pub mod edit;
#[cfg(unix)]
pub mod first_page;
#[cfg(unix)]
pub mod rows;
#[cfg(unix)]
pub mod runner;
#[cfg(unix)]
pub mod socket;

#[cfg(unix)]
pub mod ui {
    ruvi::include_ui!("app");
}

/// An error that says what to do, if this folder isn't in a cargo package:
/// cargo's own only says there is no `Cargo.toml`.
pub fn in_a_package() -> Result<(), String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    match here.ancestors().any(|d| d.join("Cargo.toml").is_file()) {
        true => Ok(()),
        false => Err(
            "there is no app in this folder; go to yours, or make one with `ruvi new my-app`"
                .into(),
        ),
    }
}
