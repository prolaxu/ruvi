//! What differs from one system to the next: how much of the window the
//! system covers, the clipboard, which key is for shortcuts, and where an
//! app keeps its files.

use crate::engine::Clipboard;
use std::path::PathBuf;
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::Window;

/// On a phone, apps have the whole screen, their window comes and goes, and
/// there is a keyboard on the screen.
pub(crate) const PHONE: bool = cfg!(any(
    target_os = "android",
    target_os = "ios",
    target_family = "wasm"
));

/// A window's size, and how much of it bars, a notch or the keyboard cover:
/// left, top, right and bottom. All in physical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Room {
    pub size: (u32, u32),
    pub covered: [u32; 4],
}

impl Room {
    pub fn of(window: &Window) -> Self {
        #[cfg(target_os = "ios")]
        {
            // winit's inner size is the safe part of the window here.
            let (all, safe) = (window.outer_size(), window.inner_size());
            let at = window.inner_position().unwrap_or_default();
            let (left, top) = (at.x.max(0) as u32, at.y.max(0) as u32);
            Self::new(
                (all.width, all.height),
                [
                    left,
                    top,
                    all.width.saturating_sub(left + safe.width),
                    all.height.saturating_sub(top + safe.height),
                ],
            )
        }
        #[cfg(not(target_os = "ios"))]
        {
            let size = window.inner_size();
            #[cfg(target_os = "android")]
            let covered = super::android::covered();
            #[cfg(not(target_os = "android"))]
            let covered = [0; 4];
            Self::new((size.width, size.height), covered)
        }
    }

    /// With something left to draw on, whatever the system says.
    pub fn new(size: (u32, u32), covered: [u32; 4]) -> Self {
        let [left, top, right, bottom] = covered;
        let fits = left + right < size.0 && top + bottom < size.1;
        Self {
            size,
            covered: if fits { covered } else { [0; 4] },
        }
    }

    /// The part nothing covers, in physical pixels.
    pub fn free(&self) -> (u32, u32) {
        let [left, top, right, bottom] = self.covered;
        (self.size.0 - left - right, self.size.1 - top - bottom)
    }
}

/// Tells whether the desktop is set to dark, now and after every change, from
/// a thread of its own. Nothing if it doesn't say: then the app stays dark.
#[cfg(all(target_os = "linux", feature = "system-theme"))]
pub(super) fn watch_theme(tell: impl Fn(bool) + Send + 'static) {
    let work = move || {
        let _ = theme_changes(&tell);
    };
    let _ = std::thread::Builder::new()
        .name("ruvi theme".into())
        .spawn(work);
}

/// Through the settings portal, which every desktop has now.
#[cfg(all(target_os = "linux", feature = "system-theme"))]
fn theme_changes(tell: &dyn Fn(bool)) -> zbus::Result<()> {
    use zbus::zvariant::{OwnedValue, Value};
    const PLACE: (&str, &str) = ("org.freedesktop.appearance", "color-scheme");
    // 1 is dark, 2 light, and 0 no wish, which desktops call their default
    // and show light.
    fn dark(v: &Value<'_>) -> Option<bool> {
        match v {
            Value::U32(n) => Some(*n == 1),
            Value::Value(inner) => dark(inner),
            _ => None,
        }
    }
    let bus = zbus::blocking::Connection::session()?;
    let settings = zbus::blocking::Proxy::new(
        &bus,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
    )?;
    let changes = settings.receive_signal("SettingChanged")?;
    let asked: zbus::Result<OwnedValue> = settings.call("ReadOne", &PLACE);
    // Older ones only have this.
    let now = asked.or_else(|_| settings.call("Read", &PLACE))?;
    if let Some(dark) = dark(&now) {
        tell(dark);
    }
    for change in changes {
        let body = change.body();
        let (group, key, v): (&str, &str, Value<'_>) = body.deserialize()?;
        if let Some(dark) = dark(&v).filter(|_| (group, key) == PLACE) {
            tell(dark);
        }
    }
    Ok(())
}

/// On a Mac or an iPhone, Cmd does what Ctrl does elsewhere.
pub(super) fn shortcuts(m: ModifiersState) -> ModifiersState {
    match cfg!(target_vendor = "apple") && m.super_key() {
        true => (m - ModifiersState::SUPER) | ModifiersState::CONTROL,
        false => m,
    }
}

/// What holding `key` down changes about the others.
pub(super) fn modifier(key: &Key) -> Option<ModifiersState> {
    Some(match key {
        Key::Named(NamedKey::Control) => ModifiersState::CONTROL,
        Key::Named(NamedKey::Shift) => ModifiersState::SHIFT,
        Key::Named(NamedKey::Alt) => ModifiersState::ALT,
        Key::Named(NamedKey::Super) => ModifiersState::SUPER,
        _ => return None,
    })
}

/// The system's clipboard, opened when first used.
#[derive(Default)]
pub(super) struct SystemClipboard {
    #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
    open: Option<arboard::Clipboard>,
    /// iOS asks the user before an app reads what others copied: this is
    /// what was copied in this one.
    /// A browser only lets a page read it later, once the user agreed.
    #[cfg(any(target_os = "ios", target_family = "wasm"))]
    own: Option<String>,
}

#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
impl SystemClipboard {
    fn open(&mut self) -> Option<&mut arboard::Clipboard> {
        if self.open.is_none() {
            self.open = arboard::Clipboard::new().ok();
        }
        self.open.as_mut()
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
impl Clipboard for SystemClipboard {
    fn get(&mut self) -> Option<String> {
        self.open()?.get_text().ok()
    }

    fn set(&mut self, text: String) {
        if let Some(c) = self.open() {
            let _ = c.set_text(text);
        }
    }
}

#[cfg(target_os = "android")]
impl Clipboard for SystemClipboard {
    fn get(&mut self) -> Option<String> {
        super::android::copied()
    }

    fn set(&mut self, text: String) {
        super::android::copy(&text);
    }
}

#[cfg(target_os = "ios")]
impl Clipboard for SystemClipboard {
    fn get(&mut self) -> Option<String> {
        self.own.clone()
    }

    fn set(&mut self, text: String) {
        self.own = Some(text);
    }
}

#[cfg(target_family = "wasm")]
impl Clipboard for SystemClipboard {
    fn get(&mut self) -> Option<String> {
        self.own.clone()
    }

    fn set(&mut self, text: String) {
        crate::web::copy(&text);
        self.own = Some(text);
    }
}

/// Opens a link that is safe to open. No shell sees it.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub(crate) fn open(url: String) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    let mut command = if cfg!(windows) {
        let mut c = Command::new("rundll32.exe");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else if cfg!(target_os = "macos") {
        Command::new("/usr/bin/open")
    } else {
        Command::new("xdg-open")
    };
    command.arg(&url);
    for set in [Command::stdin, Command::stdout, Command::stderr] {
        set(&mut command, Stdio::null());
    }
    // Ctrl+C in the app's terminal isn't for the browser.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let name = command.get_program().to_string_lossy().into_owned();
    let mut child = command
        .spawn()
        .map_err(|e| std::io::Error::new(e.kind(), format!("{name}: {e}")))?;
    // It may be the browser itself, and run for hours. Without someone to wait
    // for it, it would stay in the system's list after that.
    let wait = move || match child.wait() {
        Ok(end) if !end.success() => {
            crate::util::say(&format!("{name} can't open {url} ({end})"));
        }
        _ => {}
    };
    std::thread::Builder::new()
        .name("ruvi link".into())
        .spawn(wait)?;
    Ok(())
}

#[cfg(target_os = "android")]
pub(crate) fn open(url: String) -> std::io::Result<()> {
    match super::android::view(&url) {
        true => Ok(()),
        false => Err(std::io::Error::other("no app opens such links")),
    }
}

#[cfg(target_os = "ios")]
pub(crate) fn open(_: String) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "ruvi can't open links on iOS yet",
    ))
}

#[cfg(target_family = "wasm")]
pub(crate) fn open(url: String) -> std::io::Result<()> {
    match crate::web::open(&url) {
        true => Ok(()),
        false => Err(std::io::Error::other("this page can't open links")),
    }
}

/// The folder the app keeps its files in, made if it isn't there. `app` is
/// the app's name or id, which on a phone the folder doesn't need: there
/// every app has its own.
///
/// | Linux | `$XDG_DATA_HOME/app`, else `~/.local/share/app` |
/// |---|---|
/// | Windows | `%APPDATA%\app` |
/// | macOS | `~/Library/Application Support/app` |
/// | Android, iOS | the app's own files |
///
/// `None` if there is no such place, as in a browser, or it can't be made.
pub fn data_dir(app: &str) -> Option<PathBuf> {
    let var = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    let home = || var("HOME").map(PathBuf::from);
    let dir = if cfg!(target_os = "android") {
        #[cfg(target_os = "android")]
        let own = super::android::files();
        #[cfg(not(target_os = "android"))]
        let own = None;
        own?
    } else if cfg!(target_os = "ios") {
        home()?.join("Documents")
    } else if cfg!(windows) {
        PathBuf::from(var("APPDATA")?).join(app)
    } else if cfg!(target_os = "macos") {
        home()?.join("Library/Application Support").join(app)
    } else {
        let shared = var("XDG_DATA_HOME").map(PathBuf::from);
        let shared = shared.filter(|p| p.is_absolute());
        shared
            .or_else(|| Some(home()?.join(".local/share")))?
            .join(app)
    };
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_is_what_nothing_covers() {
        let r = Room::new((1080, 2400), [0, 100, 0, 60]);
        assert_eq!(r.free(), (1080, 2240));
        // Before the window has its size.
        let r = Room::new((1, 1), [0, 100, 0, 60]);
        assert_eq!(r.free(), (1, 1));
    }
}
