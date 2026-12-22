//! Checks `.rui` files without building anything, for editors and CI.
//!
//! ```text
//! rui-check app.rui other.rui      # check files
//! rui-check --stdin app.rui < app.rui   # check unsaved text, reported as app.rui
//! ```
//!
//! Prints one `file:line:col: error: message` line per problem and exits with
//! status 1 if there was any.

use std::io::Read;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut ok = true;
    match args.as_slice() {
        [flag, name] if flag == "--stdin" => {
            let mut source = String::new();
            if let Err(e) = std::io::stdin().read_to_string(&mut source) {
                eprintln!("rui-check: reading stdin: {e}");
                return ExitCode::from(2);
            }
            ok &= report(rui_build::check_str(&source, name));
        }
        [] => {
            eprintln!("usage: rui-check FILE... | rui-check --stdin NAME");
            return ExitCode::from(2);
        }
        files => {
            for f in files {
                let result = std::fs::read_to_string(f)
                    .map_err(|source| rui_build::Error::Io {
                        path: f.into(),
                        source,
                    })
                    .and_then(|s| rui_build::check_str(&s, f));
                ok &= report(result);
            }
        }
    }
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn report(result: Result<(), rui_build::Error>) -> bool {
    match result {
        Ok(()) => true,
        Err(rui_build::Error::Io { path, source }) => {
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
