//! `OUT_DIR=out gen ui/app.rui` writes `out/ruvi/app.rs`, or says what is
//! wrong with the page.

fn main() -> std::process::ExitCode {
    let page = std::env::args().nth(1).unwrap_or_default();
    match ruvi_build::try_compile(page) {
        Ok(_) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
