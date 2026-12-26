//! The pages in `ui/kit/`, one for each component of the kit. A program of
//! their own: with all pages in one, compiling it takes 4 GB of memory.
//! `cargo test -p ruvi-tests --test components buttons` runs a part of it.

mod kit;

/// The app's own rules, for `ui/kit/inputs/form.rui`.
mod rules {
    pub fn not_zero(code: &str) -> Option<&'static str> {
        code.starts_with("00").then_some("Not one of ours")
    }
}
