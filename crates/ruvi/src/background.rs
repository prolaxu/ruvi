//! Work off the UI thread, and what it finds back in a store.

use crate::clock::Instant;
use std::cell::{Cell, OnceCell, RefCell};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::Duration;

/// Work in the background for a store: a request, a big file, a slow query.
/// The window stays usable while it runs. When it is done ruvi calls the
/// store's `on_background`, which takes the result:
///
/// ```ignore
/// #[derive(ruvi::Store)]
/// pub struct Posts {
///     pub items: Vec<Post>,
///     pub loading: bool,
///     #[ruvi(skip)]
///     load: ruvi::Background<Vec<Post>>,
/// }
///
/// impl Posts {
///     pub fn refresh(&mut self) {
///         self.loading = true;
///         self.load.run(|| fetch_posts());
///     }
///     pub fn on_background(&mut self) {
///         while let Some(items) = self.load.take() {
///             self.items = items;
///             self.loading = false;
///         }
///     }
/// }
/// ```
///
/// Each `run` is a thread of its own. If the work panics there is no result;
/// return a `Result` for what can go wrong. A browser has no threads for it:
/// there the work runs a moment later, and the page waits until it is done.
pub struct Background<T> {
    channel: OnceCell<(mpsc::Sender<T>, mpsc::Receiver<T>)>,
    /// Which of [`WAITING`] is its own; 0 for none.
    waiting: Cell<u64>,
}

impl<T> Default for Background<T> {
    fn default() -> Self {
        Self {
            channel: OnceCell::new(),
            waiting: Cell::new(0),
        }
    }
}

impl<T> fmt::Debug for Background<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Background")
    }
}

impl<T: Send + 'static> Background<T> {
    fn channel(&self) -> &(mpsc::Sender<T>, mpsc::Receiver<T>) {
        self.channel.get_or_init(mpsc::channel)
    }

    /// Runs `work` on a thread of its own; [`Background::take`] gives its
    /// result. Call it from the UI: an action, `init` or an app's handler.
    pub fn run(&self, work: impl FnOnce() -> T + Send + 'static) {
        let sender = self.sender();
        // Counted before the thread starts, and until it ends, even in a panic.
        let running = Running::new(sender.bell.clone());
        let work = move || {
            let _running = running;
            sender.send(work());
        };
        #[cfg(not(target_family = "wasm"))]
        std::thread::spawn(work);
        #[cfg(target_family = "wasm")]
        crate::web::later(work);
    }

    /// Something that sends results from any thread, as many as it likes:
    /// for progress, or a connection that stays open.
    pub fn sender(&self) -> Sender<T> {
        Sender {
            to: self.channel().0.clone(),
            bell: Bell::here(),
        }
    }

    /// Hands over `value` once `delay` is over, without a thread. Another call
    /// before that starts the time again, and only its value comes: so what
    /// should happen when the user stops doing something happens once.
    ///
    /// ```ignore
    /// // #[ruvi(skip)] quiet: ruvi::Background<()>,
    /// // <col @resize="page.resized">, or whatever comes often
    /// pub fn resized(&mut self) {
    ///     self.quiet.after(Duration::from_millis(300), ());
    /// }
    /// pub fn on_background(&mut self) {
    ///     while self.quiet.take().is_some() {
    ///         self.save();
    ///     }
    /// }
    /// ```
    ///
    /// For a text box, `debounce="300"` does that to its `@change`. In a test
    /// the time goes on with [`crate::testing::Screen::wait`]. Call it from the
    /// UI, like [`Background::run`].
    pub fn after(&self, delay: Duration, value: T) {
        static IDS: AtomicU64 = AtomicU64::new(1);
        self.cancel();
        let id = IDS.fetch_add(1, Relaxed);
        self.waiting.set(id);
        let to = self.sender();
        let wait = Waiting {
            id,
            delay,
            since: None,
            send: Box::new(move || {
                to.send(value);
            }),
        };
        WAITING.with_borrow_mut(|all| all.push(wait));
    }

    /// Forgets what [`Background::after`] still waits with.
    pub fn cancel(&self) {
        let id = self.waiting.replace(0);
        if id != 0 {
            WAITING.with_borrow_mut(|all| all.retain(|w| w.id != id));
        }
    }

    /// The next result, if there is one.
    pub fn take(&self) -> Option<T> {
        self.channel.get()?.1.try_recv().ok()
    }
}

/// Lets something through only once in a while: the first time, and then not
/// before some time is over. For a store's action that comes too often, like
/// a click that asks a server.
///
/// ```ignore
/// // #[ruvi(skip)] asked: ruvi::Throttle,
/// pub fn refresh(&mut self) {
///     if self.asked.ready(Duration::from_secs(5)) {
///         self.load.run(|| fetch());
///     }
/// }
/// ```
///
/// To do something once the user stops, see [`Background::after`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Throttle(Option<Instant>);

impl Throttle {
    /// Whether `every` is over since this was last true.
    pub fn ready(&mut self, every: Duration) -> bool {
        let now = crate::clock::tick();
        let ready = self
            .0
            .is_none_or(|last| now.saturating_duration_since(last) >= every);
        if ready {
            self.0 = Some(now);
        }
        ready
    }
}

/// A value of [`Background::after`].
struct Waiting {
    id: u64,
    delay: Duration,
    /// When a window first saw it.
    since: Option<Instant>,
    send: Box<dyn FnOnce()>,
}

thread_local! {
    static WAITING: RefCell<Vec<Waiting>> = const { RefCell::new(Vec::new()) };
}

/// Sends what waited long enough. Returns whether there was any, and when to
/// look again.
pub(crate) fn due(now: Instant) -> (bool, Option<Instant>) {
    let (mut ready, mut next) = (Vec::new(), None::<Instant>);
    WAITING.with_borrow_mut(|all| {
        let mut i = 0;
        while let Some(w) = all.get_mut(i) {
            // Too long for the clock is never.
            let end = w.since.get_or_insert(now).checked_add(w.delay);
            match end {
                Some(end) if end <= now => {
                    ready.push(all.remove(i).send);
                    continue;
                }
                Some(end) => next = Some(next.map_or(end, |n| n.min(end))),
                None => {}
            }
            i += 1;
        }
    });
    let any = !ready.is_empty();
    ready.into_iter().for_each(|send| send());
    (any, next)
}

/// Sends results to a [`Background`] from another thread.
pub struct Sender<T> {
    to: mpsc::Sender<T>,
    bell: Arc<Bell>,
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        Self {
            to: self.to.clone(),
            bell: self.bell.clone(),
        }
    }
}

impl<T> Sender<T> {
    /// Hands over `value` and wakes the UI. False if the store is gone, so
    /// a thread that sends in a loop knows when to stop.
    pub fn send(&self, value: T) -> bool {
        let sent = self.to.send(value).is_ok();
        if sent {
            self.bell.ring();
        }
        sent
    }
}

/// Tells one UI thread that background work has something for it. There is
/// one per thread, so tests that run side by side don't wake each other.
#[derive(Default)]
pub(crate) struct Bell {
    state: Mutex<Rung>,
    changed: Condvar,
    /// Wakes a real window's event loop.
    wake: OnceLock<Box<dyn Fn() + Send + Sync>>,
}

#[derive(Default)]
struct Rung {
    /// Results were sent since the UI last looked.
    rung: bool,
    /// Threads at work.
    running: usize,
}

thread_local! {
    static BELL: Arc<Bell> = Arc::default();
}

impl Bell {
    /// This thread's.
    pub fn here() -> Arc<Bell> {
        BELL.with(Arc::clone)
    }

    pub fn on_ring(&self, wake: impl Fn() + Send + Sync + 'static) {
        let _ = self.wake.set(Box::new(wake));
    }

    fn change(&self, f: impl FnOnce(&mut Rung)) {
        f(&mut self.state.lock().unwrap_or_else(|e| e.into_inner()));
        self.changed.notify_all();
    }

    pub fn ring(&self) {
        self.change(|s| s.rung = true);
        if let Some(wake) = self.wake.get() {
            wake();
        }
    }

    /// Whether it rang since this was last asked.
    pub fn take(&self) -> bool {
        let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut s.rung)
    }

    /// Waits until it rings or all work is done, for at most `limit`. True
    /// if it rang.
    pub fn wait(&self, limit: Duration) -> Result<bool, StillRunning> {
        let end = Instant::now() + limit;
        let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if s.rung || s.running == 0 {
                return Ok(std::mem::take(&mut s.rung));
            }
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(StillRunning);
            }
            s = match self.changed.wait_timeout(s, left) {
                Ok((s, _)) => s,
                Err(e) => e.into_inner().0,
            };
        }
    }
}

#[derive(Debug)]
pub(crate) struct StillRunning;

/// A thread at work, until dropped.
struct Running(Arc<Bell>);

impl Running {
    fn new(bell: Arc<Bell>) -> Self {
        bell.change(|s| s.running += 1);
        Self(bell)
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.0.change(|s| s.running -= 1);
    }
}
