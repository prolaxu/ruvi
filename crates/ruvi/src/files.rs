//! Files from outside: the desktop's dialogs, and what a field takes of them.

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

/// Whether there are any dialogs.
#[cfg(not(target_family = "wasm"))]
const DIALOGS: bool = cfg!(all(
    feature = "dialogs",
    not(any(target_os = "android", target_os = "ios"))
));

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

    /// Asks for one file, like [`Files::open`]. What is chosen goes where files
    /// that are dropped go: to the `@drop-files` of the element that was
    /// clicked, or the nearest one around it. In a `@click` only.
    ///
    /// ```ignore
    /// // <col @drop-files="album.add"><btn label="Add" @click="album.choose" /></col>
    /// pub fn choose(&mut self) {
    ///     ruvi::Files::new().filter("Pictures", &["png", "jpg"]).open_many_here();
    /// }
    /// pub fn add(&mut self, files: String) {
    ///     self.photos.extend(ruvi::paths(&files).map(Photo::new));
    /// }
    /// ```
    pub fn open_here(self) {
        crate::asks::files_here(self, false);
    }

    /// [`Files::open_here`] for any number of files.
    pub fn open_many_here(self) {
        crate::asks::files_here(self, true);
    }

    /// Asks for a folder.
    pub fn folder(self, to: &Background<Vec<PathBuf>>) {
        self.ask(Kind::Folder, to);
    }

    /// Asks where to save a file. The desktop asks before one is replaced.
    pub fn save(self, to: &Background<Vec<PathBuf>>) {
        self.ask(Kind::Save, to);
    }

    /// Asks where to save a file and writes `content` into it, text or bytes.
    /// The answer is where it is, `None` if the user cancelled, or what went
    /// wrong:
    ///
    /// ```ignore
    /// // #[ruvi(skip)] written: ruvi::Background<std::io::Result<Option<PathBuf>>>,
    /// pub fn export(&mut self) {
    ///     let mut table = ruvi::Csv::new();
    ///     table.row(["Name", "Price"]);
    ///     for p in &self.products {
    ///         table.row([p.name.clone(), p.price.to_string()]);
    ///     }
    ///     ruvi::Files::new().name("products.csv").write(table, &self.written);
    /// }
    /// ```
    ///
    /// In a browser it is a download, with the name from [`Files::name`], and
    /// the answer is `None`: the browser doesn't say what becomes of it. A phone
    /// has no such dialog yet, which is an error.
    pub fn write(
        self,
        content: impl Into<Vec<u8>>,
        to: &Background<std::io::Result<Option<PathBuf>>>,
    ) {
        let content = content.into();
        #[cfg(target_family = "wasm")]
        {
            let name = self.name.as_deref().unwrap_or("download");
            let done = crate::web::download(name, &content);
            let failed = |_| std::io::Error::other("the browser can't save it");
            to.sender().send(done.map(|()| None).map_err(failed));
        }
        #[cfg(not(target_family = "wasm"))]
        {
            if !DIALOGS && !crate::util::in_test() {
                let why = "there is no dialog to save a file here";
                let e = std::io::Error::new(std::io::ErrorKind::Unsupported, why);
                to.sender().send(Err(e));
                return;
            }
            self.ask_then(Kind::Save, to, move |chosen| {
                let Some(path) = chosen.into_iter().next() else {
                    return Ok(None);
                };
                std::fs::write(&path, &content)?;
                Ok(Some(path))
            });
        }
    }

    fn ask(self, kind: Kind, to: &Background<Vec<PathBuf>>) {
        self.ask_then(kind, to, |chosen| chosen);
    }

    /// Sends what `then` makes of the files that were chosen.
    fn ask_then<T: Send + 'static>(
        self,
        kind: Kind,
        to: &Background<T>,
        then: impl FnOnce(Vec<PathBuf>) -> T + Send + 'static,
    ) {
        let answer = ANSWERS.with_borrow_mut(|a| a.as_mut().map(VecDeque::pop_front));
        if let Some(chosen) = answer {
            to.sender().send(then(chosen.unwrap_or_default()));
            return;
        }
        self.dialog(kind, to, then);
    }

    /// Phones and browsers have no dialogs that give a path, and an app may be
    /// built without the feature `dialogs`.
    #[cfg(any(
        not(feature = "dialogs"),
        target_os = "android",
        target_os = "ios",
        target_family = "wasm"
    ))]
    fn dialog<T: Send + 'static>(
        self,
        _: Kind,
        to: &Background<T>,
        then: impl FnOnce(Vec<PathBuf>) -> T,
    ) {
        crate::util::say("there are no file dialogs here");
        to.sender().send(then(Vec::new()));
    }

    #[cfg(all(
        feature = "dialogs",
        not(any(target_os = "android", target_os = "ios", target_family = "wasm"))
    ))]
    fn dialog<T: Send + 'static>(
        self,
        kind: Kind,
        to: &Background<T>,
        then: impl FnOnce(Vec<PathBuf>) -> T + Send + 'static,
    ) {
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
            Kind::Open => wait(to, d.pick_file(), |f| f.into_iter().collect(), then),
            Kind::Many => wait(to, d.pick_files(), Option::unwrap_or_default, then),
            Kind::Folder => wait(to, d.pick_folder(), |f| f.into_iter().collect(), then),
            Kind::Save => wait(to, d.save_file(), |f| f.into_iter().collect(), then),
        }
    }
}

#[cfg(all(
    feature = "dialogs",
    not(any(target_os = "android", target_os = "ios", target_family = "wasm"))
))]
fn wait<F: 'static, T: Send + 'static>(
    to: &Background<T>,
    dialog: impl Future<Output = Option<F>> + Send + 'static,
    all: fn(Option<F>) -> Vec<rfd::FileHandle>,
    then: impl FnOnce(Vec<PathBuf>) -> T + Send + 'static,
) {
    to.run(move || {
        let files = all(pollster::block_on(dialog));
        then(files.iter().map(|f| f.path().to_path_buf()).collect())
    });
}

/// The files that `@drop-files` hands over, or that `<file>` and `<uploader>`
/// hold: one path in each line of `text`.
pub fn paths(text: &str) -> impl Iterator<Item = PathBuf> + '_ {
    lines(text).map(PathBuf::from)
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split('\n').filter(|l| !l.is_empty())
}

/// Keeps `files` for the handler that runs next. False if there are none.
pub(crate) fn hand_over(files: &[PathBuf]) -> bool {
    let mut all = Vec::new();
    for f in files {
        // What is kept in text has to come out the same.
        match f.to_str().filter(|t| !t.contains('\n')) {
            Some(text) => all.push(text),
            None => crate::util::say(&format!("{f:?}: such a name isn't supported")),
        }
    }
    DROPPED.set(all.join("\n"));
    !all.is_empty()
}

/// `$event` of `@drop-files`.
#[doc(hidden)]
pub fn __dropped() -> String {
    DROPPED.with_borrow(Clone::clone)
}

/// The name of each file in `text`, with commas.
#[doc(hidden)]
pub fn __names(text: &str) -> String {
    lines(text).map(name).collect::<Vec<_>>().join(", ")
}

/// What comes after the last `/`, or `\` where paths have those.
fn name(path: &str) -> &str {
    let end = path.trim_end_matches(std::path::is_separator);
    end.rsplit(std::path::is_separator)
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or(path)
}

/// What `<file>` and `<uploader>` take: their props. 0 is no limit.
#[doc(hidden)]
#[derive(Clone, Debug, Default)]
pub struct __Limits {
    pub accept: String,
    pub multiple: bool,
    pub max_file_size: f32,
    pub max_total_size: f32,
    pub max_files: f32,
}

/// Which files were taken, and which weren't.
#[doc(hidden)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct __Sifted {
    /// A path in each line.
    pub taken: String,
    /// The size of those, together.
    pub bytes: f64,
    pub refused: String,
    /// Why, in the same lines: the name of the prop, or `duplicate` or
    /// `unreadable`.
    pub reasons: String,
    /// The first of those, for the user.
    pub message: String,
}

impl __Limits {
    /// The extensions that `accept` names, without the dot; none for any file.
    fn extensions(&self) -> Vec<String> {
        let mut all = Vec::new();
        for one in self.accept.split(',').map(str::trim) {
            let one = one.to_ascii_lowercase();
            if matches!(one.as_str(), "*" | "*/*" | ".*") {
                return Vec::new();
            }
            match one.split_once('/') {
                None => all.extend(Some(one.trim_start_matches('.').to_string())),
                Some((kind, of)) => match KINDS.iter().find(|k| k.0 == one) {
                    Some((_, known)) => all.extend(known.iter().map(|e| e.to_string())),
                    None if of == "*" && KINDS.iter().any(|k| k.0.starts_with(kind)) => {
                        let same = KINDS.iter().filter(|k| k.0.split('/').next() == Some(kind));
                        all.extend(same.flat_map(|k| k.1).map(|e| e.to_string()));
                    }
                    // Not one of those: nothing ends like that.
                    None if of == "*" => all.push(one),
                    None => all.push(of.to_string()),
                },
            }
        }
        all.retain(|e| !e.is_empty());
        all
    }

    /// Opens the dialog for them: what is chosen goes to the `@drop-files`
    /// around what was clicked.
    pub fn ask(&self) {
        let all = self.extensions();
        let mut files = Files::new();
        if !all.is_empty() {
            let each: Vec<&str> = all.iter().map(String::as_str).collect();
            files = files.filter(each.join(", ").to_uppercase(), &each);
        }
        match self.multiple {
            true => files.open_many_here(),
            false => files.open_here(),
        }
    }

    /// Looks at the files `new`, for a field that keeps `count` others with
    /// `bytes` in them; `known` tells whether it has one already.
    pub fn sift(
        &self,
        new: &str,
        count: usize,
        bytes: f64,
        known: impl Fn(&str) -> bool,
    ) -> __Sifted {
        use crate::words::{with, word};
        let kinds = self.extensions();
        let limit = |n: f32| (n > 0.0).then_some(f64::from(n));
        let most = match self.multiple {
            true => limit(self.max_files),
            false => Some(1.0),
        };
        let (mut taken, mut refused, mut reasons) = (Vec::new(), Vec::new(), Vec::new());
        let (mut size, mut message) = (0.0, String::new());
        for path in lines(new) {
            let name = name(path);
            // A folder has no content.
            let found = std::fs::metadata(path).ok().filter(|m| m.is_file());
            let len = found.map(|m| m.len() as f64);
            let ends = |e: &String| {
                let end = name.len().checked_sub(e.len() + 1);
                let end = end.and_then(|at| name.get(at..));
                end.is_some_and(|n| n.starts_with('.') && n[1..].eq_ignore_ascii_case(e))
            };
            let human = |n: f64| crate::fmt::bytes(n as u64);
            let why = if !kinds.is_empty() && !kinds.iter().any(ends) {
                Some(("accept", with("file_kind", &[&name])))
            } else if let Some(max) = limit(self.max_file_size).filter(|m| len > Some(*m)) {
                Some(("max-file-size", with("file_size", &[&name, &human(max)])))
            } else if len.is_none() {
                Some(("unreadable", with("file_unreadable", &[&name])))
            } else if known(path) || taken.contains(&path) {
                Some(("duplicate", with("file_twice", &[&name])))
            } else if let Some(max) =
                limit(self.max_total_size).filter(|m| bytes + size + len.unwrap_or_default() > *m)
            {
                Some(("max-total-size", with("files_size", &[&human(max)])))
            } else {
                let full = most.filter(|m| (count + taken.len()) as f64 >= *m);
                full.map(|max| match max == 1.0 {
                    true => ("max-files", word("one_file").to_string()),
                    false => ("max-files", with("max_files", &[&max])),
                })
            };
            match why {
                None => {
                    taken.push(path);
                    size += len.unwrap_or_default();
                }
                Some((reason, text)) => {
                    refused.push(path);
                    reasons.push(reason);
                    if message.is_empty() {
                        message = text;
                    }
                }
            }
        }
        if refused.len() > 1 {
            message += &format!(" (+{})", refused.len() - 1);
        }
        __Sifted {
            taken: taken.join("\n"),
            bytes: size,
            refused: refused.join("\n"),
            reasons: reasons.join("\n"),
            message,
        }
    }
}

/// How files of a kind end, for an `accept` like `image/*`. The desktop knows
/// no more about a file than its name.
const KINDS: &[(&str, &[&str])] = &[
    ("image/png", &["png"]),
    ("image/jpeg", &["jpg", "jpeg"]),
    ("image/gif", &["gif"]),
    ("image/webp", &["webp"]),
    ("image/svg+xml", &["svg"]),
    ("image/bmp", &["bmp"]),
    ("image/avif", &["avif"]),
    ("image/heic", &["heic", "heif"]),
    ("image/tiff", &["tif", "tiff"]),
    ("audio/mpeg", &["mp3"]),
    ("audio/wav", &["wav"]),
    ("audio/ogg", &["ogg", "oga", "opus"]),
    ("audio/flac", &["flac"]),
    ("audio/mp4", &["m4a"]),
    ("audio/aac", &["aac"]),
    ("video/mp4", &["mp4", "m4v"]),
    ("video/webm", &["webm"]),
    ("video/quicktime", &["mov"]),
    ("video/x-matroska", &["mkv"]),
    ("video/x-msvideo", &["avi"]),
    ("text/plain", &["txt"]),
    ("text/csv", &["csv"]),
    ("text/html", &["html", "htm"]),
    ("text/markdown", &["md"]),
    ("text/css", &["css"]),
    ("application/gzip", &["gz"]),
    ("application/msword", &["doc"]),
];

thread_local! {
    /// The window dialogs open over.
    static WINDOW: RefCell<Weak<Window>> = const { RefCell::new(Weak::new()) };
    /// What `@drop-files` hands over.
    static DROPPED: RefCell<String> = const { RefCell::new(String::new()) };
    /// In a test: what the next dialogs answer.
    static ANSWERS: RefCell<Option<VecDeque<Vec<PathBuf>>>> = const { RefCell::new(None) };
}

/// The window whose turn it is; none in a test.
pub(crate) fn window() -> Option<std::sync::Arc<Window>> {
    WINDOW.with_borrow(Weak::upgrade)
}

pub(crate) fn open_over(window: Weak<Window>) {
    WINDOW.set(window);
}

/// From now on no dialog opens on this thread; `next` answers one, and one
/// without an answer is cancelled.
pub(crate) fn pretend(next: Option<Vec<PathBuf>>) {
    ANSWERS.with_borrow_mut(|a| a.get_or_insert_default().extend(next));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn takes(accept: &str) -> __Limits {
        __Limits {
            accept: accept.into(),
            multiple: true,
            ..__Limits::default()
        }
    }

    #[test]
    fn accept_names_extensions() {
        for (accept, want) in [
            ("", &[][..]),
            (" .PNG, jpg,, .tar.gz ", &["png", "jpg", "tar.gz"]),
            ("image/jpeg,application/pdf", &["jpg", "jpeg", "pdf"]),
            ("text/*", &["txt", "csv", "html", "htm", "md", "css"]),
            (".png, */*", &[]),
        ] {
            assert_eq!(takes(accept).extensions(), want, "{accept}");
        }
        assert!(takes("image/*").extensions().contains(&"webp".into()));
        // A kind that isn't known takes nothing, rather than everything.
        assert_eq!(takes("font/*").extensions(), ["font/*"]);
    }

    #[test]
    fn a_name_ends_as_it_should() {
        let refused = |accept: &str, path: &str| {
            let s = takes(accept).sift(path, 0, 0.0, |_| false);
            s.reasons == "accept"
        };
        assert!(!refused(".png", "/x/A.PNG") && !refused(".tar.gz", "/x/a.tar.gz"));
        assert!(refused(".png", "/x/png") && refused(".png", "/x/apng"));
        assert!(refused(".png", "/x.png/a") && refused(".png", "/x/é"));
        assert!(refused("font/*", "/x/a.ttf"));
    }

    #[test]
    fn names_are_without_folders() {
        assert_eq!(__names("/a/b.png\n/c d.txt\ne"), "b.png, c d.txt, e");
        assert_eq!(__names("/a/folder/"), "folder");
        assert_eq!((__names(""), __names("/")), ("".into(), "/".into()));
        assert_eq!(paths("/a\n\n/b").count(), 2);
    }
}
