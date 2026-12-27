//! The pages of what is typed, picked and dragged, in `ui/kit/inputs/` and
//! `ui/kit/sliders/`. A program of their own: compiling all components in one
//! takes over 4 GB of memory.

#[macro_use]
#[path = "kit/shared.rs"]
mod shared;
use shared::*;

#[path = "kit/inputs.rs"]
mod inputs;
#[path = "kit/sliders.rs"]
mod sliders;

/// The app's own rules, for `ui/kit/inputs/form.rui`.
mod rules {
    pub fn not_zero(code: &str) -> Option<&'static str> {
        code.starts_with("00").then_some("Not one of ours")
    }
}
