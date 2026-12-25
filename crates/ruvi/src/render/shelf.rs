//! Which pictures are kept, which are read next and which are dropped. It
//! knows nothing of the GPU: `T` is what a picture is there.

use super::image::Key;
use std::collections::{HashMap, VecDeque};

/// Pictures read at the same time. Each can take 100 MB until it is on the
/// GPU, so not all of a long list at once.
const READERS: usize = 4;

/// How much the pictures from files may take on the GPU before those that
/// aren't on screen are dropped, the longest unused first. Embedded ones stay:
/// there are only so many, and reading one again would hold up a frame.
const BUDGET: usize = 128 << 20;

/// Files that couldn't be read, to be remembered as such.
const FAILURES: usize = 256;

enum State<T> {
    /// Not read yet.
    Waiting,
    Failed,
    /// And the bytes it takes.
    Ready(T, usize),
}

struct Kept<T> {
    state: State<T>,
    /// The last frame that asked for it.
    used: u64,
    /// It has a place on screen, or had; if not, it was only preloaded.
    shown: bool,
}

pub(super) struct Shelf<T> {
    kept: HashMap<Key, Kept<T>>,
    /// Those to read, the next one last.
    line: VecDeque<Key>,
    /// How many are being read.
    reading: usize,
    /// The bytes that the files take.
    bytes: usize,
    frame: u64,
}

impl<T> Default for Shelf<T> {
    fn default() -> Self {
        Self {
            kept: HashMap::new(),
            line: VecDeque::new(),
            reading: 0,
            bytes: 0,
            frame: 0,
        }
    }
}

impl<T> Shelf<T> {
    /// A new frame starts.
    pub fn begin(&mut self) {
        self.frame += 1;
    }

    pub fn get(&self, key: &Key) -> Option<&T> {
        match self.kept.get(key) {
            Some(Kept {
                state: State::Ready(t, _),
                ..
            }) => Some(t),
            _ => None,
        }
    }

    /// This frame shows `key`. True if it has to be read now: that is up to
    /// the caller, with [`Self::put`] or [`Self::wait`].
    pub fn show(&mut self, key: &Key) -> bool {
        let Some(k) = self.kept.get_mut(key) else {
            return true;
        };
        k.used = self.frame;
        if std::mem::replace(&mut k.shown, true) {
            return false;
        }
        match k.state {
            State::Ready(..) => false,
            // The file may be there by now.
            State::Failed => true,
            // Not for later any more, unless it is already being read.
            State::Waiting => {
                let at = self.line.iter().position(|l| l == key);
                at.and_then(|i| self.line.remove(i)).is_some()
            }
        }
    }

    /// Puts one that is on screen in line. The last one asked for goes first:
    /// after scrolling, that is what is shown.
    pub fn wait(&mut self, key: Key) {
        self.line.push_back(key.clone());
        self.keep(key, State::Waiting, true);
    }

    /// Puts `key` in line after all that are on screen, if it isn't known.
    pub fn preload(&mut self, key: Key) {
        if let Some(k) = self.kept.get_mut(&key) {
            k.used = self.frame;
            return;
        }
        self.line.push_front(key.clone());
        self.keep(key, State::Waiting, false);
    }

    /// The next one to read, if not enough are being read. [`Self::done`] has
    /// to follow.
    pub fn next(&mut self) -> Option<Key> {
        while self.reading < READERS {
            let key = self.line.pop_back()?;
            let Some(k) = self.kept.get(&key) else {
                continue;
            };
            // Scrolled past, or nothing left to have it early with. It is
            // read when it is shown.
            let past = k.shown && !self.recent(k);
            let full = !k.shown && matches!(key, Key::Path(_)) && self.bytes >= BUDGET;
            if past || full {
                self.kept.remove(&key);
                continue;
            }
            self.reading += 1;
            return Some(key);
        }
        None
    }

    /// One that [`Self::next`] gave was read: what it is on the GPU, and the
    /// bytes it takes. True if it has a place on screen.
    pub fn done(&mut self, key: Key, read: Option<(T, usize)>) -> bool {
        self.reading = self.reading.saturating_sub(1);
        let shown = self.kept.get(&key).is_some_and(|k| k.shown);
        self.put(key, read, shown);
        shown
    }

    /// Keeps one that was read.
    pub fn put(&mut self, key: Key, read: Option<(T, usize)>, shown: bool) {
        let state = read.map_or(State::Failed, |(t, bytes)| State::Ready(t, bytes));
        self.keep(key, state, shown);
        self.drop_unused();
    }

    fn keep(&mut self, key: Key, state: State<T>, shown: bool) {
        self.bytes += size(&key, &state);
        let used = self.kept.get(&key).map_or(self.frame, |k| k.used);
        let new = Kept { state, used, shown };
        if let Some(old) = self.kept.insert(key.clone(), new) {
            self.bytes -= size(&key, &old.state);
        }
    }

    /// This frame or the one before asked for it: one is half made when
    /// pictures come and go.
    fn recent(&self, k: &Kept<T>) -> bool {
        k.used + 1 >= self.frame
    }

    fn drop_unused(&mut self) {
        let failed = |k: &Kept<T>| matches!(k.state, State::Failed);
        let many = self.kept.len() > FAILURES;
        if self.bytes <= BUDGET && !many {
            return;
        }
        let mut old: Vec<(u64, Key)> = self
            .kept
            .iter()
            .filter(|(key, k)| {
                let big = self.bytes > BUDGET && size(key, &k.state) > 0;
                !self.recent(k) && (big || many && failed(k))
            })
            .map(|(key, k)| (k.used, key.clone()))
            .collect();
        old.sort_by_key(|(used, _)| *used);
        for (_, key) in old {
            let Some(k) = self.kept.get(&key) else {
                continue;
            };
            let bytes = size(&key, &k.state);
            if bytes == 0 || self.bytes > BUDGET {
                self.bytes -= bytes;
                self.kept.remove(&key);
            }
        }
    }
}

/// What counts towards the budget.
fn size<T>(key: &Key, state: &State<T>) -> usize {
    match (key, state) {
        (Key::Path(_), State::Ready(_, bytes)) => *bytes,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: usize = 1 << 20;

    fn key(p: impl ToString) -> Key {
        Key::Path(p.to_string())
    }

    /// Shows `keys` in a new frame, as the renderer does.
    fn frame(s: &mut Shelf<()>, keys: &[&str]) {
        s.begin();
        for k in keys {
            if s.show(&key(k)) {
                s.wait(key(k));
            }
        }
    }

    /// Reads all that are in line, each `bytes` big.
    fn read(s: &mut Shelf<()>, bytes: Option<usize>) -> (Vec<Key>, bool) {
        let (mut all, mut shown) = (Vec::new(), false);
        while let Some(k) = s.next() {
            shown |= s.done(k.clone(), bytes.map(|b| ((), b)));
            all.push(k);
        }
        (all, shown)
    }

    #[test]
    fn what_is_on_screen_is_read_before_what_is_preloaded() {
        let mut s = Shelf::default();
        s.preload(key("later 1"));
        s.preload(key("later 2"));
        s.preload(key("soon"));
        frame(&mut s, &["seen 1", "seen 2", "soon"]);
        let want = ["soon", "seen 2", "seen 1", "later 1", "later 2"].map(key);
        assert_eq!(read(&mut s, Some(MB)), (want.to_vec(), true));
    }

    #[test]
    fn a_preload_is_read_once_and_asks_for_no_frame() {
        let mut s = Shelf::default();
        s.preload(key("a"));
        s.preload(key("a"));
        assert_eq!(read(&mut s, Some(MB)), (vec![key("a")], false));
        s.preload(key("a"));
        frame(&mut s, &["a"]);
        assert!(s.get(&key("a")).is_some(), "there in its first frame");
        assert_eq!(read(&mut s, Some(MB)), (vec![], false));
    }

    #[test]
    fn a_preload_that_failed_is_tried_again_when_shown_but_only_then() {
        let mut s = Shelf::default();
        s.preload(key("a"));
        assert_eq!(read(&mut s, None).0.len(), 1);
        s.preload(key("a"));
        assert_eq!(read(&mut s, None).0.len(), 0);
        frame(&mut s, &["a"]);
        assert_eq!(read(&mut s, None).0.len(), 1);
        frame(&mut s, &["a"]);
        assert_eq!(read(&mut s, None).0.len(), 0);
    }

    #[test]
    fn many_broken_pictures_are_not_read_over_and_over() {
        let mut s = Shelf::default();
        let names: Vec<String> = (0..FAILURES + 50).map(|i| i.to_string()).collect();
        let names: Vec<&str> = names.iter().map(|n| &**n).collect();
        frame(&mut s, &names);
        assert_eq!(read(&mut s, None).0.len(), names.len());
        for _ in 0..3 {
            frame(&mut s, &names);
            assert_eq!(read(&mut s, None), (vec![], false));
        }
        // They are forgotten once they are gone from the screen.
        frame(&mut s, &["x"]);
        frame(&mut s, &["x", "y"]);
        read(&mut s, None);
        assert!(s.kept.len() < 5, "{}", s.kept.len());
    }

    #[test]
    fn what_was_scrolled_past_is_not_read() {
        let mut s = Shelf::default();
        frame(&mut s, &["a", "b"]);
        frame(&mut s, &["b", "c"]);
        frame(&mut s, &["c"]);
        frame(&mut s, &["c", "d"]);
        assert_eq!(read(&mut s, Some(MB)).0, ["d", "c"].map(key));
        frame(&mut s, &["a"]);
        assert_eq!(read(&mut s, Some(MB)).0, [key("a")], "it is, once back");
    }

    #[test]
    fn stays_in_its_budget_but_keeps_what_is_on_screen() {
        let mut s = Shelf::default();
        for i in 0..100 {
            let name = i.to_string();
            frame(&mut s, &["always", &name]);
            read(&mut s, Some(50 * MB));
            assert!(s.bytes <= BUDGET + 50 * MB, "{} MB", s.bytes / MB);
            assert!(s.get(&key("always")).is_some());
            assert!(s.get(&key(&name)).is_some());
        }
        assert!(s.get(&key("0")).is_none());
        // All on screen at once: over it, rather than read for ever.
        let names: Vec<String> = (0..10).map(|i| format!("n{i}")).collect();
        let names: Vec<&str> = names.iter().map(|n| &**n).collect();
        frame(&mut s, &names);
        read(&mut s, Some(50 * MB));
        frame(&mut s, &names);
        assert_eq!(read(&mut s, Some(50 * MB)).0, []);
        let sum = s.kept.iter().map(|(k, v)| size(k, &v.state)).sum::<usize>();
        assert_eq!(s.bytes, sum);
    }

    #[test]
    fn preloading_a_whole_folder_stops_at_the_budget() {
        let mut s = Shelf::default();
        s.begin();
        for i in 0..1000 {
            s.preload(key(i));
        }
        let (all, _) = read(&mut s, Some(10 * MB));
        assert_eq!(all.len(), BUDGET.div_ceil(10 * MB));
        assert_eq!(all[0], key(0), "in the order asked for");
        // The others are read when shown.
        frame(&mut s, &["999"]);
        assert_eq!(read(&mut s, Some(10 * MB)), (vec![key(999)], true));
    }
}
