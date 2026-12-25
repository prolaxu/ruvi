//! `ruvi check`: finds mistakes in `.rui` files without building anything,
//! for editors and CI, and on an app's first page.
//!
//! Prints one `file:line:col: error: message` line per problem and exits with
//! status 1 if there was any.

use crate::term::misused;
use std::io::Read;
use std::process::ExitCode;

pub const HELP: &str = "\
Looks for mistakes. In an app's folder it builds the app and looks its first
page over without opening it, in windows of several widths: text that is cut
off or hard to read, controls out of reach, overlaps. With files, it only
checks those, and builds nothing.

Usage: ruvi check [--hints] [cargo build options, like -p my-app]
       ruvi check <file.rui>...
       ruvi check --stdin <name>   check the text on stdin, reported as <name>

  --hints   list hints too

Exits with 1 if something is wrong.";

pub fn run(mut args: Vec<String>) -> ExitCode {
    if let [flag, name] = args.as_slice() {
        if flag == "--stdin" {
            let mut source = String::new();
            if let Err(e) = std::io::stdin().read_to_string(&mut source) {
                return misused(format!("reading stdin: {e}"));
            }
            return status(report(ruvi_build::check_str(&source, name)));
        }
    }
    if !args.is_empty() && args.iter().all(|a| a.ends_with(".rui")) {
        return status(files(&args));
    }
    let all = args.len();
    args.retain(|a| a != "--hints");
    let hints = args.len() < all;
    if let Err(e) = crate::in_a_package() {
        return misused(e);
    }
    crate::first_page::run(&args, hints)
}

fn status(ok: bool) -> ExitCode {
    match ok {
        true => ExitCode::SUCCESS,
        false => ExitCode::FAILURE,
    }
}

/// Checks all of them, also after one that is wrong.
fn files(names: &[String]) -> bool {
    let check = |f: &String| {
        let text = std::fs::read_to_string(f).map_err(|source| ruvi_build::Error::Io {
            path: f.into(),
            source,
        });
        report(text.and_then(|s| ruvi_build::check_str(&s, f)))
    };
    names.iter().filter(|f| !check(f)).count() == 0
}

fn report(result: Result<(), ruvi_build::Error>) -> bool {
    match result {
        Ok(()) => true,
        Err(ruvi_build::Error::Io { path, source }) => {
            println!(
                "{}:1:1: error: cannot read the file: {source}",
                path.display()
            );
            false
        }
        Err(e) => {
            // "file:line:col: message" -> "file:line:col: error: message"
            let s = e.to_string();
            match split_location(&s) {
                Some((loc, msg)) => println!("{loc}: error: {msg}"),
                None => println!("{s}"),
            }
            false
        }
    }
}

/// Splits `"a/b.rui:3:7: message"` into its location and message.
fn split_location(s: &str) -> Option<(&str, &str)> {
    let mut colons = s.match_indices(':').map(|(i, _)| i);
    // file may not contain ':' on Linux paths in practice; take the first three.
    let (_, b, c) = (colons.next()?, colons.next()?, colons.next()?);
    let loc = &s[..c];
    let msg = s[c + 1..].trim_start();
    s[..b].rsplit(':').next()?.parse::<u32>().ok()?;
    Some((loc, msg))
}
