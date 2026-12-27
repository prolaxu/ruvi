//! What the app runs on.

use std::fmt;

/// The system an app runs on, or in a browser the one that runs that.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Os {
    Linux,
    Windows,
    MacOs,
    Android,
    Ios,
    Other,
}

impl fmt::Display for Os {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Os::Linux => "Linux",
            Os::Windows => "Windows",
            Os::MacOs => "macOS",
            Os::Android => "Android",
            Os::Ios => "iOS",
            Os::Other => "another system",
        })
    }
}

/// What [`platform`] tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Platform {
    pub os: Os,
    /// It runs in a browser.
    pub web: bool,
    /// On a phone or a tablet, in a browser too.
    pub mobile: bool,
    /// Fingers are used. On a desktop that is known once one touched the
    /// window: no system says whether its screen feels them.
    pub touch: bool,
}

/// What the app runs on, for what a layout can't know: which keys to name, or
/// that there are no file dialogs.
///
/// ```
/// let here = ruvi::platform();
/// let keys = if here.os == ruvi::Os::MacOs { "Cmd+S" } else { "Ctrl+S" };
/// ```
///
/// Whether there is room is a matter of the window's width, `md:` and the like,
/// and not of this: a desktop has narrow windows too. Whether the app is dark
/// is [`crate::theme::is_dark`]. Call it on the UI's thread.
pub fn platform() -> Platform {
    #[cfg(target_family = "wasm")]
    let (os, points) = crate::web::system();
    #[cfg(not(target_family = "wasm"))]
    let (os, points) = (here(), false);
    let mobile = matches!(os, Os::Android | Os::Ios);
    Platform {
        os,
        web: cfg!(target_family = "wasm"),
        mobile,
        touch: mobile || points || TOUCHED.get(),
    }
}

#[cfg(not(target_family = "wasm"))]
fn here() -> Os {
    match std::env::consts::OS {
        "linux" => Os::Linux,
        "windows" => Os::Windows,
        "macos" => Os::MacOs,
        "android" => Os::Android,
        "ios" => Os::Ios,
        _ => Os::Other,
    }
}

/// What a browser calls itself; `points` is how many fingers its screen feels.
#[cfg(any(test, target_family = "wasm"))]
pub(crate) fn by_name(agent: &str, points: i32) -> Os {
    let has = |name: &str| agent.contains(name);
    if has("Android") {
        Os::Android
    } else if has("iPhone") || has("iPad") || has("Macintosh") && points > 1 {
        // An iPad says that it is a Mac, which has no such screen.
        Os::Ios
    } else if has("Macintosh") {
        Os::MacOs
    } else if has("Windows") {
        Os::Windows
    } else if has("Linux") || has("CrOS") {
        Os::Linux
    } else {
        Os::Other
    }
}

thread_local! {
    static TOUCHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A finger is on the window.
pub(crate) fn touched() {
    TOUCHED.set(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browsers_name_their_system() {
        for (agent, points, want) in [
            ("Mozilla/5.0 (X11; Linux x86_64)", 0, Os::Linux),
            ("Mozilla/5.0 (Linux; Android 14; SM-A137F)", 5, Os::Android),
            (
                "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)",
                5,
                Os::Ios,
            ),
            (
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)",
                5,
                Os::Ios,
            ),
            (
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)",
                0,
                Os::MacOs,
            ),
            ("Mozilla/5.0 (Windows NT 10.0; Win64; x64)", 10, Os::Windows),
            ("", 0, Os::Other),
        ] {
            assert_eq!(by_name(agent, points), want, "{agent}");
        }
    }

    #[test]
    fn a_finger_is_remembered() {
        let before = platform();
        assert!(!before.touch && !before.web && !before.mobile);
        touched();
        assert!(platform().touch);
    }
}
