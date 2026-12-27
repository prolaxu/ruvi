//! Settings that are still there when the app starts again.

use crate::dev::Value;
use std::borrow::Cow;
use std::io;
#[cfg(not(target_family = "wasm"))]
use std::path::Path;

/// Settings kept on the user's computer, each under a key: what was open, how
/// big the window was, dark or light.
///
/// ```ignore
/// const SAVED: ruvi::Saved = ruvi::Saved::new("notes");
///
/// impl Page {
///     pub fn init(&mut self) {
///         self.name = SAVED.get("name").unwrap_or_default();
///     }
///     pub fn rename(&mut self) -> std::io::Result<()> {
///         SAVED.set("name", &self.name)
///     }
/// }
/// ```
///
/// They are in `settings.json` in [`crate::data_dir`], or in the browser's
/// `localStorage`. Each `set` that changes something writes that file anew and
/// waits until the disk has it: call it when a slider is let go, not on each
/// step. The old file stays until the new one is complete, so no crash leaves
/// half a file. One that can't be read as JSON is kept as
/// `settings.json.broken`, and the app starts without settings.
///
/// It is for a few small things. For many or big ones use files or a database,
/// and never put a password here: any program of the user can read it.
///
/// In a test nothing is read from the disk or written there: every test, on
/// its own thread, starts without settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Saved {
    app: &'static str,
}

impl Saved {
    /// The settings of `app`: the name of its folder, as for
    /// [`crate::data_dir`]. It doesn't read anything yet.
    pub const fn new(app: &'static str) -> Self {
        Self { app }
    }

    /// What was saved as `key`. `None` if nothing was, or it isn't a `T`.
    pub fn get<T: Load>(&self, key: &str) -> Option<T> {
        T::load(&place::get(self.app, key)?)
    }

    /// Saves `value` as `key`.
    ///
    /// # Errors
    ///
    /// If it can't be written. What was saved before is still there then, and
    /// `get` gives the new value until the app ends. (In a browser it doesn't.)
    pub fn set(&self, key: &str, value: impl Save) -> io::Result<()> {
        place::set(self.app, key, Some(value.save()))
    }

    /// Forgets `key`.
    ///
    /// # Errors
    ///
    /// Like [`Saved::set`].
    pub fn remove(&self, key: &str) -> io::Result<()> {
        place::set(self.app, key, None)
    }

    /// Forgets everything.
    ///
    /// # Errors
    ///
    /// Like [`Saved::set`].
    pub fn clear(&self) -> io::Result<()> {
        place::clear(self.app)
    }

    /// All keys that something is saved as.
    pub fn keys(&self) -> Vec<String> {
        place::keys(self.app)
    }
}

/// What [`Saved::set`] takes: text, numbers, `bool`, [`crate::theme::Mode`],
/// and lists, pairs and `Option`s of them. For a type of yours, make a map:
///
/// ```
/// use ruvi::dev::Value;
/// use ruvi::saved::{Load, Save};
///
/// struct Server { host: String, port: u16 }
///
/// impl Save for Server {
///     fn save(&self) -> Value {
///         Value::map([("host", self.host.save()), ("port", self.port.save())])
///     }
/// }
/// impl Load for Server {
///     fn load(v: &Value) -> Option<Self> {
///         Some(Server { host: String::load(v.get("host")?)?, port: u16::load(v.get("port")?)? })
///     }
/// }
/// # let s = Server::load(&Server { host: "a".into(), port: 1 }.save()).unwrap();
/// # assert_eq!((&*s.host, s.port), ("a", 1));
/// ```
pub trait Save {
    fn save(&self) -> Value;
}

/// What [`Saved::get`] gives.
pub trait Load: Sized {
    /// `None` if `v` is something else.
    fn load(v: &Value) -> Option<Self>;
}

impl<T: Save + ?Sized> Save for &T {
    fn save(&self) -> Value {
        (**self).save()
    }
}

impl Save for str {
    fn save(&self) -> Value {
        self.into()
    }
}

impl Save for String {
    fn save(&self) -> Value {
        self.as_str().into()
    }
}

impl Load for String {
    fn load(v: &Value) -> Option<Self> {
        v.as_str().map(Into::into)
    }
}

impl Save for Cow<'_, str> {
    fn save(&self) -> Value {
        (**self).into()
    }
}

impl Load for Cow<'static, str> {
    fn load(v: &Value) -> Option<Self> {
        String::load(v).map(Cow::Owned)
    }
}

impl Save for bool {
    fn save(&self) -> Value {
        (*self).into()
    }
}

impl Load for bool {
    fn load(v: &Value) -> Option<Self> {
        match v {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

macro_rules! numbers {
    ($($t:ty)*) => {$(
        impl Save for $t {
            fn save(&self) -> Value {
                Value::Num(self.to_string())
            }
        }
        impl Load for $t {
            fn load(v: &Value) -> Option<Self> {
                match v {
                    Value::Num(n) => n.parse().ok(),
                    _ => None,
                }
            }
        }
    )*};
}
numbers!(i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize);

macro_rules! floats {
    ($($t:ty)*) => {$(
        impl Save for $t {
            fn save(&self) -> Value {
                (*self).into()
            }
        }
        impl Load for $t {
            fn load(v: &Value) -> Option<Self> {
                match v {
                    // JSON has no infinity, so that is text.
                    Value::Num(n) | Value::Text(n) => n.parse().ok(),
                    _ => None,
                }
            }
        }
    )*};
}
floats!(f32 f64);

impl Save for crate::theme::Mode {
    fn save(&self) -> Value {
        self.name().into()
    }
}

impl Load for crate::theme::Mode {
    fn load(v: &Value) -> Option<Self> {
        v.as_str()?.parse().ok()
    }
}

impl<T: Save> Save for Option<T> {
    fn save(&self) -> Value {
        self.as_ref().map_or(Value::Null, Save::save)
    }
}

impl<T: Load> Load for Option<T> {
    fn load(v: &Value) -> Option<Self> {
        match v {
            Value::Null => Some(None),
            v => T::load(v).map(Some),
        }
    }
}

impl<T: Save> Save for [T] {
    fn save(&self) -> Value {
        Value::List(self.iter().map(Save::save).collect())
    }
}

impl<T: Save> Save for Vec<T> {
    fn save(&self) -> Value {
        self.as_slice().save()
    }
}

impl<T: Load> Load for Vec<T> {
    fn load(v: &Value) -> Option<Self> {
        match v {
            Value::List(all) => all.iter().map(T::load).collect(),
            _ => None,
        }
    }
}

/// A [`crate::Color`] is one.
impl<T: Save, const N: usize> Save for [T; N] {
    fn save(&self) -> Value {
        self.as_slice().save()
    }
}

impl<T: Load, const N: usize> Load for [T; N] {
    fn load(v: &Value) -> Option<Self> {
        Vec::load(v)?.try_into().ok()
    }
}

impl<A: Save, B: Save> Save for (A, B) {
    fn save(&self) -> Value {
        Value::List(vec![self.0.save(), self.1.save()])
    }
}

impl<A: Load, B: Load> Load for (A, B) {
    fn load(v: &Value) -> Option<Self> {
        match v {
            Value::List(l) if l.len() == 2 => Some((A::load(&l[0])?, B::load(&l[1])?)),
            _ => None,
        }
    }
}

/// Sets or removes `key`. False if that is how it was.
#[cfg(not(target_family = "wasm"))]
fn change(all: &mut Fields, key: &str, value: Option<Value>) -> bool {
    let at = all.iter().position(|f| f.0 == key);
    match (at, value) {
        (Some(i), Some(v)) => {
            let other = all[i].1 != v;
            all[i].1 = v;
            other
        }
        (None, Some(v)) => {
            all.push((key.into(), v));
            true
        }
        (Some(i), None) => {
            all.remove(i);
            true
        }
        (None, None) => false,
    }
}

#[cfg(not(target_family = "wasm"))]
type Fields = Vec<(String, Value)>;

/// What is in the file; nothing if there is none, or it is broken.
#[cfg(not(target_family = "wasm"))]
fn read(path: &Path) -> io::Result<Fields> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let found = std::str::from_utf8(&bytes).ok().and_then(Value::parse);
    if let Some(Value::Map(all)) = found {
        return Ok(all);
    }
    // Kept for whoever wants to repair it: the next `set` writes a new one.
    let mut aside = path.as_os_str().to_owned();
    aside.push(".broken");
    let kept = std::fs::rename(path, &aside);
    crate::util::say(&format!(
        "{} is no JSON, so the app starts without settings{}",
        path.display(),
        if kept.is_ok() {
            "; it is kept as .broken"
        } else {
            ""
        }
    ));
    // Not to be written over then.
    kept.map(|()| Vec::new())
}

/// One key on each line, for people who look into it.
#[cfg(not(target_family = "wasm"))]
fn write(path: &Path, all: &Fields) -> io::Result<()> {
    let lines = all.iter().map(|(k, v)| {
        let key = Value::from(k.as_str());
        format!("  {key}: {v}")
    });
    let lines: Vec<String> = lines.collect();
    let text = match lines.is_empty() {
        true => "{}\n".to_string(),
        false => format!("{{\n{}\n}}\n", lines.join(",\n")),
    };
    replace(path, text.as_bytes())
}

/// Puts `bytes` into the file at `path`, all of them or, if something goes
/// wrong, none: they go to a new file first, which then takes its place.
#[cfg(not(target_family = "wasm"))]
fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    use std::io::Write;
    // What a link leads to, and not the link.
    let path = &std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut new = path.as_os_str().to_owned();
    // Two programs, or a crash before, don't get in the way.
    new.push(format!(".{}.new", std::process::id()));
    let done = std::fs::File::create(&new).and_then(|mut f| {
        f.write_all(bytes)?;
        // Else a power cut could leave the new name with nothing in it.
        f.sync_all()?;
        std::fs::rename(&new, path)
    });
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

/// Changes the file, and what is known of it. The file is read first: another
/// window of the app, started for itself, may have saved something else.
#[cfg(not(target_family = "wasm"))]
fn update(path: &Path, known: &mut Fields, f: impl Fn(&mut Fields) -> bool) -> io::Result<()> {
    f(known);
    let mut all = read(path)?;
    let changed = f(&mut all);
    known.clone_from(&all);
    match changed {
        true => write(path, &all),
        false => Ok(()),
    }
}

/// Files, or in a test only the memory.
#[cfg(not(target_family = "wasm"))]
mod place {
    use super::{change, read, update, Fields, Value};
    use std::cell::RefCell;
    use std::io;
    use std::path::PathBuf;
    use std::sync::Mutex;

    /// Of each app, once it was read.
    type All = Vec<(&'static str, Fields)>;
    static KNOWN: Mutex<All> = Mutex::new(Vec::new());
    thread_local! {
        static OF_TEST: RefCell<All> = const { RefCell::new(Vec::new()) };
    }

    fn path(app: &str) -> io::Result<PathBuf> {
        let dir = crate::data_dir(app);
        let dir = dir.ok_or_else(|| io::Error::other("there is no folder for settings"))?;
        Ok(dir.join("settings.json"))
    }

    /// `f` with what is known of `app`, and whether that is all there is.
    fn with<R>(app: &'static str, f: impl FnOnce(&mut Fields, bool) -> R) -> R {
        fn of<'a>(all: &'a mut All, app: &'static str, new: fn(&str) -> Fields) -> &'a mut Fields {
            let at = all.iter().position(|a| a.0 == app).unwrap_or_else(|| {
                all.push((app, new(app)));
                all.len() - 1
            });
            &mut all[at].1
        }
        if crate::util::in_test() {
            return OF_TEST.with_borrow_mut(|all| f(of(all, app, |_| Vec::new()), true));
        }
        let saved = |app: &str| {
            path(app).and_then(|p| read(&p)).unwrap_or_else(|e| {
                crate::util::say(&format!("can't read the settings: {e}"));
                Vec::new()
            })
        };
        let mut all = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
        f(of(&mut all, app, saved), false)
    }

    pub fn get(app: &'static str, key: &str) -> Option<Value> {
        with(app, |all, _| {
            let one = all.iter().find(|f| f.0 == key);
            one.map(|f| f.1.clone())
        })
    }

    fn save(app: &'static str, f: impl Fn(&mut Fields) -> bool) -> io::Result<()> {
        with(app, |all, only_here| {
            if only_here {
                f(all);
                return Ok(());
            }
            update(&path(app)?, all, f)
        })
    }

    pub fn set(app: &'static str, key: &str, value: Option<Value>) -> io::Result<()> {
        save(app, |all| change(all, key, value.clone()))
    }

    pub fn clear(app: &'static str) -> io::Result<()> {
        save(app, |all| !std::mem::take(all).is_empty())
    }

    pub fn keys(app: &'static str) -> Vec<String> {
        with(app, |all, _| all.iter().map(|f| f.0.clone()).collect())
    }
}

/// `localStorage`, which all pages of the site share: so a key has the app's
/// name in front.
#[cfg(target_family = "wasm")]
mod place {
    use super::Value;
    use std::io;
    use web_sys::Storage;

    fn storage() -> io::Result<Storage> {
        let found = web_sys::window().and_then(|w| w.local_storage().ok()?);
        // The user can forbid it.
        found.ok_or_else(|| io::Error::other("this page can't save anything"))
    }

    fn all_keys(of: &Storage) -> Vec<String> {
        let len = of.length().unwrap_or(0);
        (0..len).filter_map(|i| of.key(i).ok()?).collect()
    }

    pub fn get(app: &str, key: &str) -> Option<Value> {
        let text = storage().ok()?.get_item(&format!("{app}/{key}")).ok()?;
        Value::parse(&text?)
    }

    pub fn set(app: &str, key: &str, value: Option<Value>) -> io::Result<()> {
        let (all, key) = (storage()?, format!("{app}/{key}"));
        match value {
            Some(v) => all.set_item(&key, &v.to_string()),
            None => all.remove_item(&key),
        }
        .map_err(|_| io::Error::other("the browser has no room for more settings"))
    }

    pub fn clear(app: &str) -> io::Result<()> {
        keys(app).iter().try_for_each(|k| set(app, k, None))
    }

    pub fn keys(app: &str) -> Vec<String> {
        let Ok(all) = storage() else {
            return Vec::new();
        };
        let start = format!("{app}/");
        let own = all_keys(&all).into_iter();
        own.filter_map(|k| Some(k.strip_prefix(&start)?.to_string()))
            .collect()
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use super::*;
    use crate::theme::Mode;
    use std::fs;
    use std::path::PathBuf;

    /// A folder of its own, gone after the test.
    struct Dir(PathBuf);

    impl Dir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("ruvi-{name}-{}", std::process::id()));
            fs::create_dir_all(&dir).expect("a folder");
            Self(dir)
        }

        fn file(&self) -> PathBuf {
            self.0.join("settings.json")
        }

        fn names(&self) -> Vec<String> {
            let all = fs::read_dir(&self.0).expect("the folder");
            let mut all: Vec<_> = all
                .map(|f| {
                    f.expect("a file")
                        .file_name()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect();
            all.sort();
            all
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn put(path: &Path, known: &mut Fields, key: &str, value: impl Save) -> io::Result<()> {
        update(path, known, |all| change(all, key, Some(value.save())))
    }

    #[test]
    fn values_come_back_as_they_were() {
        const S: Saved = Saved::new("ruvi-test");
        fn same<T: Save + Load + PartialEq + std::fmt::Debug>(v: T) {
            S.set("x", &v).unwrap();
            assert_eq!(S.get::<T>("x"), Some(v));
        }
        same(String::from("a \"b\"\n\\ é😀"));
        same(true);
        same(u64::MAX);
        same(i64::MIN);
        same(0.1_f32);
        same(f64::INFINITY);
        same(Mode::Auto);
        same(vec!["a".to_string(), String::new()]);
        same(Some(3_u8));
        same(None::<u8>);
        same((800_u32, 600_u32));
        same([0.5_f32, 0.0, 1.0, 1.0]);
        same(vec![(1, "one".to_string())]);
        // Something else than what was saved, or too big for it.
        S.set("x", 300).unwrap();
        assert_eq!((S.get::<u8>("x"), S.get::<String>("x")), (None, None));
        assert_eq!(S.get::<[f32; 4]>("x"), None);
        S.set("y", "text").unwrap();
        assert_eq!(S.keys(), ["x", "y"]);
        S.remove("x").unwrap();
        S.remove("never").unwrap();
        assert_eq!((S.get::<i32>("x"), S.keys()), (None, vec!["y".into()]));
        assert_eq!(Saved::new("ruvi-other").get::<String>("y"), None);
        S.clear().unwrap();
        assert!(S.keys().is_empty());
        // And all of that without a file.
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_default();
        assert!(!home.join(".local/share/ruvi-test").exists());
    }

    #[test]
    fn a_file_is_replaced_and_not_changed() {
        let dir = Dir::new("saved");
        let (path, mut known) = (dir.file(), Vec::new());
        assert_eq!(read(&path).unwrap(), []);
        put(&path, &mut known, "name", "Ada").unwrap();
        put(&path, &mut known, "size", (800, 600)).unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(text, "{\n  \"name\": \"Ada\",\n  \"size\": [800,600]\n}\n");
        // What a crash while writing leaves changes nothing.
        fs::write(dir.0.join("settings.json.1.new"), "{\"na").unwrap();
        assert_eq!(read(&path).unwrap(), known);
        fs::remove_file(dir.0.join("settings.json.1.new")).unwrap();
        assert_eq!(dir.names(), ["settings.json"]);
        // The same again isn't written.
        let time = |p: &Path| fs::metadata(p).unwrap().modified().unwrap();
        let before = time(&path);
        put(&path, &mut known, "name", "Ada").unwrap();
        assert_eq!(time(&path), before);
    }

    #[test]
    fn two_programs_keep_what_the_other_saved() {
        let dir = Dir::new("shared");
        let (path, mut one, mut two) = (dir.file(), Vec::new(), Vec::new());
        put(&path, &mut one, "a", 1).unwrap();
        put(&path, &mut two, "b", 2).unwrap();
        put(&path, &mut one, "c", 3).unwrap();
        let keys: Vec<_> = read(&path).unwrap().into_iter().map(|f| f.0).collect();
        assert_eq!(keys, ["a", "b", "c"]);
    }

    #[test]
    fn a_broken_file_is_set_aside() {
        for broken in ["", "{\"a\": 1", "[1]", "\u{0}\u{0}"] {
            let dir = Dir::new("broken");
            let (path, mut known) = (dir.file(), Vec::new());
            fs::write(&path, broken).unwrap();
            assert_eq!(read(&path).unwrap(), []);
            put(&path, &mut known, "a", 1).unwrap();
            assert_eq!(dir.names(), ["settings.json", "settings.json.broken"]);
            let kept = fs::read_to_string(dir.0.join("settings.json.broken")).unwrap();
            assert_eq!(kept, broken);
        }
    }

    #[test]
    fn what_cannot_be_written_is_an_error() {
        let dir = Dir::new("unwritten");
        // A folder has its name.
        fs::create_dir(dir.file()).unwrap();
        let mut known = Vec::new();
        assert!(put(&dir.file(), &mut known, "a", 1).is_err());
        assert_eq!(known, [("a".into(), 1.into())], "the app goes on with it");
        assert_eq!(dir.names(), ["settings.json"], "nothing is left over");
        assert!(replace(&dir.0.join("no/such.json"), b"").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_stays_one() {
        let dir = Dir::new("linked");
        let real = dir.0.join("real.json");
        fs::write(&real, "{}").unwrap();
        std::os::unix::fs::symlink(&real, dir.file()).unwrap();
        put(&dir.file(), &mut Vec::new(), "a", 1).unwrap();
        assert!(fs::symlink_metadata(dir.file()).unwrap().is_symlink());
        assert!(fs::read_to_string(&real).unwrap().contains("\"a\": 1"));
    }
}
