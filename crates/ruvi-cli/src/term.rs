//! How the command talks: colors where they can be seen, and a guess at what
//! a misspelled command was meant to be.

use std::fmt::Display;
use std::io::IsTerminal;
use std::process::ExitCode;

/// Whether to use colors on a stream: only in a terminal that knows them, and
/// not if the user said no (<https://no-color.org>).
fn colors(terminal: bool) -> bool {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    let dumb = std::env::var_os("TERM").is_some_and(|t| t == "dumb");
    // Old Windows consoles print the codes.
    let knows = !cfg!(windows) || set("WT_SESSION") || set("TERM");
    terminal && knows && !dumb && !set("NO_COLOR")
}

fn paint(on: bool, code: &str, text: impl Display) -> String {
    let text = text.to_string();
    match on && !text.is_empty() {
        true => format!("\x1b[{code}m{text}\x1b[0m"),
        false => text,
    }
}

/// For what is printed on stdout.
pub fn bold(text: impl Display) -> String {
    paint(colors(std::io::stdout().is_terminal()), "1", text)
}

pub fn green(text: impl Display) -> String {
    paint(colors(std::io::stdout().is_terminal()), "1;32", text)
}

pub fn cyan(text: impl Display) -> String {
    paint(colors(std::io::stdout().is_terminal()), "36", text)
}

pub fn dim(text: impl Display) -> String {
    paint(colors(std::io::stdout().is_terminal()), "2", text)
}

/// Prints what went wrong on stderr, as cargo does.
pub fn error(what: impl Display) {
    let on = colors(std::io::stderr().is_terminal());
    eprintln!("{}: {what}", paint(on, "1;31", "error"));
}

/// The same, and the status to exit with.
pub fn fail(what: impl Display) -> ExitCode {
    error(what);
    ExitCode::FAILURE
}

/// The same for a command that was given something it doesn't take.
pub fn misused(what: impl Display) -> ExitCode {
    error(what);
    ExitCode::from(2)
}

/// Prints something worth knowing on stderr.
pub fn note(what: impl Display) {
    let on = colors(std::io::stderr().is_terminal());
    eprintln!("{}: {what}", paint(on, "1;36", "note"));
}

/// The one of `known` that `word` was likely meant to be.
pub fn nearest<'a>(word: &str, known: &[&'a str]) -> Option<&'a str> {
    let near = known.iter().map(|k| (distance(word, k), *k)).min()?;
    (near.0 <= 1 + word.len() / 4).then_some(near.1)
}

/// How many letters to add, drop, change or swap with the next to get from
/// one word to the other.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rows = vec![(0..=b.len()).collect::<Vec<_>>()];
    for i in 1..=a.len() {
        let mut row = vec![i];
        for j in 1..=b.len() {
            let change = rows[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
            let mut best = change.min(rows[i - 1][j] + 1).min(row[j - 1] + 1);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            row.push(best);
        }
        rows.push(row);
    }
    rows[a.len()][b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guesses_what_was_meant() {
        let known = ["new", "dev", "check", "android", "ios"];
        assert_eq!(nearest("chekc", &known), Some("check"));
        assert_eq!(nearest("nwe", &known), Some("new"));
        assert_eq!(nearest("andriod", &known), Some("android"));
        assert_eq!(nearest("frobnicate", &known), None);
        assert_eq!(nearest("", &known), None);
    }
}
