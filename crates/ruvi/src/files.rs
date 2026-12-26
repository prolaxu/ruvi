//! The desktop's file dialogs.

use crate::Background;
use std::cell::RefCell;
use std::collections::VecDeque;
#[cfg(all(
    feature = "dialogs",
    not(any(target_os = "android", target_os = "ios", target_family = "wasm"))
))]
use std::future::Future;
use std::path::PathBuf;
use std::sync::Weak;
use winit::window::Window;

/// The desktop's dialog to choose files or a folder. The window stays alive
/// under it; what was chosen comes to the store's `on_background`, and is
/// empty if the user cancelled:
///
/// ```ignore
/// #[derive(ruvi::Store)]
/// pub struct Photos {
///     pub photo: String,
///     #[ruvi(skip)]
///     chosen: ruvi::Background<Vec<std::path::PathBuf>>,
/// }
///
/// impl Photos {
///     pub fn choose(&mut self) {
///         ruvi::Files::new()
///             .filter("Pictures", &["png", "jpg", "webp"])
///             .open(&self.chosen);
///     }
///     pub fn on_background(&mut self) {
///         while let Some(files) = self.chosen.take() {
///             if let Some(f) = files.first() {
///                 self.photo = f.display().to_string();
///             }
///         }
///     }
/// }
/// ```
///
/// Phones and browsers have no such dialogs: there it is as if the user
/// cancelled.
///
/// Call it in an action, on the UI's thread. In a test no dialog opens:
/// [`crate::testing::Screen::choose_files`] says what is chosen.
#[derive(Clone, Debug, Default)]
#[must_use = "it opens with open, open_many, folder or save"]
pub struct Files {
    title: Option<String>,
    folder: Option<PathBuf>,
    name: Option<String>,
    filters: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Copy)]
enum Kind {
    Open,
    Many,
    Folder,
    Save,
}

impl Files {
    pub fn new() -> Self {
        Self::default()
    }

    /// The dialog's title. The desktop has its own if there is none.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The folder it starts in.
    pub fn start_in(mut self, folder: impl Into<PathBuf>) -> Self {
        self.folder = Some(folder.into());
        self
    }

    /// For [`Files::save`]: the name it suggests.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Shows only files with these extensions, written without the dot. More
    /// than one filter lets the user pick.
    pub fn filter(mut self, name: impl Into<String>, extensions: &[&str]) -> Self {
        let all = extensions.iter().map(|e| e.trim_start_matches('.').into());
        self.filters.push((name.into(), all.collect()));
        self
    }

    /// Asks for one file to open.
    pub fn open(self, to: &Background<Vec<PathBuf>>) {
        self.ask(Kind::Open, to);
    }

    /// Asks for any number of files to open.
    pub fn open_many(self, to: &Background<Vec<PathBuf>>) {
        self.ask(Kind::Many, to);
    }

    /// Asks for a folder.
    pub fn folder(self, to: &Background<Vec<PathBuf>>) {
        self.ask(Kind::Folder, to);
    }

    /// Asks where to save a file. The desktop asks before one is replaced.
    pub fn save(self, to: &Background<Vec<PathBuf>>) {
        self.ask(Kind::Save, to);
    }

    fn ask(self, kind: Kind, to: &Background<Vec<PathBuf>>) {
        let answer = ANSWERS.with_borrow_mut(|a| a.as_mut().map(VecDeque::pop_front));
        if let Some(chosen) = answer {
            to.sender().send(chosen.unwrap_or_default());
            return;
        }
        self.dialog(kind, to);
    }

    /// Phones and browsers have no dialogs that give a path, and an app may be
    /// built without the feature `dialogs`.
    #[cfg(any(
        not(feature = "dialogs"),
        target_os = "android",
        target_os = "ios",
        target_family = "wasm"
    ))]
    fn dialog(self, _: Kind, to: &Background<Vec<PathBuf>>) {
        crate::util::say("there are no file dialogs here");
        to.sender().send(Vec::new());
    }

    #[cfg(all(
        feature = "dialogs",
        not(any(target_os = "android", target_os = "ios", target_family = "wasm"))
    ))]
    fn dialog(self, kind: Kind, to: &Background<Vec<PathBuf>>) {
        let mut d = rfd::AsyncFileDialog::new();
        if let Some(t) = self.title {
            d = d.set_title(t);
        }
        if let Some(f) = self.folder {
            d = d.set_directory(f);
        }
        if let Some(n) = self.name {
            d = d.set_file_name(n);
        }
        for (name, extensions) in &self.filters {
            d = d.add_filter(name, extensions);
        }
        if let Some(w) = WINDOW.with_borrow(Weak::upgrade) {
            d = d.set_parent(&*w);
        }
        // Made here, as macOS wants, and waited for on another thread.
        match kind {
            Kind::Open => wait(to, d.pick_file(), |f| f.into_iter().collect()),
            Kind::Many => wait(to, d.pick_files(), Option::unwrap_or_default),
            Kind::Folder => wait(to, d.pick_folder(), |f| f.into_iter().collect()),
            Kind::Save => wait(to, d.save_file(), |f| f.into_iter().collect()),
        }
    }
}

#[cfg(all(
    feature = "dialogs",
    not(any(target_os = "android", target_os = "ios", target_family = "wasm"))
))]
fn wait<T: 'static>(
    to: &Background<Vec<PathBuf>>,
    dialog: impl Future<Output = Option<T>> + Send + 'static,
    all: fn(Option<T>) -> Vec<rfd::FileHandle>,
) {
    to.run(move || {
        let files = all(pollster::block_on(dialog));
        files.iter().map(|f| f.path().to_path_buf()).collect()
    });
}

thread_local! {
    /// The window dialogs open over.
    static WINDOW: RefCell<Weak<Window>> = const { RefCell::new(Weak::new()) };
    /// In a test: what the next dialogs answer.
    static ANSWERS: RefCell<Option<VecDeque<Vec<PathBuf>>>> = const { RefCell::new(None) };
}

pub(crate) fn open_over(window: Weak<Window>) {
    WINDOW.set(window);
}

/// From now on no dialog opens on this thread; `next` answers one, and one
/// without an answer is cancelled.
pub(crate) fn pretend(next: Option<Vec<PathBuf>>) {
    ANSWERS.with_borrow_mut(|a| a.get_or_insert_default().extend(next));
}
