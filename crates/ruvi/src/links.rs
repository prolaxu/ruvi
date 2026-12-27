//! Links that open outside of the app, in the browser or the mail program.

use std::fmt::Write;
use std::io;

/// What a link may begin with. The desktop opens anything it is given, also
/// programs and files, and links often come from a server or a file.
// `ruvi-build` has the same list, in `parse/element.rs`, for a fixed `href`.
const SCHEMES: [&str; 4] = ["http", "https", "mailto", "tel"];

/// Opens `url` in the user's browser, or in the mail program for `mailto:` and
/// the phone for `tel:`:
///
/// ```ignore
/// pub fn help(&mut self) -> std::io::Result<()> {
///     ruvi::open_url("https://example.com/help")
/// }
/// ```
///
/// Call it in an action, on the UI's thread. In a browser it opens a new tab,
/// which the browser only allows after a click or a key. In a test nothing
/// opens: [`crate::testing::Screen::opened_url`] has it. For a button that does
/// nothing else, write `<btn href="https://...">`.
///
/// # Errors
///
/// If it is no `http:`, `https:`, `mailto:` or `tel:` link: a link from
/// somewhere else can't open a file or start a program. Or if nothing is there
/// to open it with, as always on iOS for now.
pub fn open_url(url: &str) -> io::Result<()> {
    let url = checked(url).map_err(|why| io::Error::new(io::ErrorKind::InvalidInput, why))?;
    #[cfg(not(target_family = "wasm"))]
    if crate::util::in_test() {
        OPENED.with_borrow_mut(|all| all.push_back(url));
        return Ok(());
    }
    crate::app::system::open(url)
}

/// What a click on something with an `href` does.
#[doc(hidden)]
pub fn follow(url: &str) {
    if url.trim().is_empty() {
        return;
    }
    if let Err(e) = open_url(url) {
        crate::util::say(&format!("can't open the link: {e}"));
    }
}

#[cfg(not(target_family = "wasm"))]
thread_local! {
    /// In a test: what would have been opened.
    static OPENED: std::cell::RefCell<std::collections::VecDeque<String>> =
        const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}

pub(crate) fn opened() -> Option<String> {
    #[cfg(not(target_family = "wasm"))]
    return OPENED.with_borrow_mut(std::collections::VecDeque::pop_front);
    #[cfg(target_family = "wasm")]
    None
}

/// The link as programs take it, or why it isn't opened.
fn checked(url: &str) -> Result<String, String> {
    let url = url.trim();
    let shown = || format!("{:?}", crate::clip(url, 80));
    let (scheme, rest) = url
        .split_once(':')
        .ok_or_else(|| format!("{} is no link: it begins with https:", shown()))?;
    let scheme = scheme.to_ascii_lowercase();
    if !SCHEMES.contains(&scheme.as_str()) {
        return Err(format!(
            "{} doesn't begin with http:, https:, mailto: or tel:",
            shown()
        ));
    }
    if rest.is_empty() || rest.contains(char::is_control) {
        return Err(format!("{} is no link", shown()));
    }
    if scheme.starts_with("http") {
        let host = rest.strip_prefix("//").unwrap_or_default();
        let host = host.split(['/', '?', '#']).next().unwrap_or_default();
        if host.is_empty() || host.contains(|c: char| c == '\\' || c.is_whitespace()) {
            return Err(format!("{} names no website", shown()));
        }
    }
    if scheme == "mailto" && attaches(rest) {
        // Some mail programs would add any of the user's files.
        return Err("a mailto: link can't attach files".into());
    }
    let mut out = format!("{scheme}:");
    for c in rest.chars() {
        // What a link has no place for is written with its number, which
        // means the same: a quote or a space can't end it anywhere.
        if c.is_ascii_alphanumeric() || "-._~:/?#[]@!$&()*+,;=%".contains(c) {
            out.push(c);
        } else {
            let mut bytes = [0; 4];
            for b in c.encode_utf8(&mut bytes).bytes() {
                let _ = write!(out, "%{b:02X}");
            }
        }
    }
    Ok(out)
}

/// Whether the part after the `?` has a field for a file, also in disguise.
fn attaches(mail: &str) -> bool {
    let (_, fields) = mail.split_once('?').unwrap_or_default();
    fields.split(['&', ';']).any(|f| {
        let name = f.split('=').next().unwrap_or_default();
        name.contains('%') || name.trim().to_ascii_lowercase().starts_with("attach")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_opened_as_they_are_meant() {
        for (url, want) in [
            ("https://ruvi.dev", "https://ruvi.dev"),
            (" HTTP://a.b:80/c?d=e&f#g ", "http://a.b:80/c?d=e&f#g"),
            ("https://a.b/100%25", "https://a.b/100%25"),
            (
                "https://a.b/two words\"'`",
                "https://a.b/two%20words%22%27%60",
            ),
            ("https://a.b/é", "https://a.b/%C3%A9"),
            ("mailto:a@b.c?subject=Hi", "mailto:a@b.c?subject=Hi"),
            ("tel:+49 30 12", "tel:+49%2030%2012"),
        ] {
            assert_eq!(checked(url).as_deref(), Ok(want));
        }
    }

    #[test]
    fn nothing_else_is_opened() {
        for url in [
            "",
            "ruvi.dev",
            "/etc/passwd",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "ms-settings:",
            "C:\\Windows\\notepad.exe",
            "--help",
            "-a:b",
            "smb://x/y",
            "http:",
            "https:///x",
            "https:x",
            "https:\\\\a.b",
            "https://a.b\\c",
            "https://a b/",
            "https://a.b/\nfile:///x",
            "https://a.b/\u{0}",
            "mailto:",
            "mailto:a@b.c?attach=/etc/passwd",
            "mailto:?subject=x&Attachment=/x",
            "mailto:?%61ttach=/x",
        ] {
            assert!(checked(url).is_err(), "{url:?}");
            assert!(open_url(url).is_err(), "{url:?}");
        }
        assert_eq!(opened(), None);
        follow("");
        follow("file:///x");
        assert_eq!(opened(), None);
    }

    #[test]
    fn a_test_only_hears_of_it() {
        open_url("https://a.b").unwrap();
        follow("tel:1");
        assert_eq!(opened().as_deref(), Some("https://a.b"));
        assert_eq!((opened().as_deref(), opened()), (Some("tel:1"), None));
    }
}
