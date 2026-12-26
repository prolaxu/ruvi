//! Files from outside: dropped on the window, or chosen in a dialog. Both go
//! to the `@drop-files` of an element.

use super::*;
use crate::{Background, Files, Watches};
use std::path::PathBuf;

/// What of it an engine knows.
#[derive(Default)]
pub(super) struct Dropping {
    /// Files are held over the window.
    pub(super) held: bool,
    /// Those let go so far: they come one by one.
    new: Vec<PathBuf>,
    /// Dropped, but not known where.
    lost: Vec<PathBuf>,
    /// A dialog is open: which watch it is for, its box and the list's item
    /// that was.
    asked: Option<(usize, Option<usize>, Background<Vec<PathBuf>>)>,
}

impl<V: View> Engine<V> {
    /// Files are held over the window, or not any more.
    pub fn files_held(&mut self, held: bool) {
        if self.takes(Watches::DropFiles) || self.takes(Watches::DragFiles) {
            self.redraw |= held != self.dropping.held;
            self.dropping.held = held;
        }
    }

    /// One of the files that were dropped together.
    pub fn file_dropped(&mut self, path: PathBuf) {
        self.files_held(false);
        self.dropping.new.push(path);
    }

    /// All of those that were dropped have come. No system says where they
    /// were let go. If only one element in view takes files, it is that one,
    /// and else the one that the pointer is found on next.
    pub(super) fn files_landed(&mut self) {
        if self.dropping.new.is_empty() {
            return;
        }
        let files = std::mem::take(&mut self.dropping.new);
        let mut all = (0..self.watch.len()).filter(|&k| self.takes_files(k));
        match (all.next(), all.next()) {
            (Some(k), None) => self.give_files(k, None, files),
            (Some(_), Some(_)) => self.dropping.lost = files,
            (None, _) => {}
        }
    }

    /// The pointer is somewhere again.
    pub(super) fn find_lost(&mut self) {
        if self.dropping.lost.is_empty() {
            return;
        }
        let files = std::mem::take(&mut self.dropping.lost);
        if let Some(k) = self.takes_files_at(self.cursor) {
            self.give_files(k, None, files);
        }
    }

    /// Opens the dialog `files` for the element that was clicked, or the
    /// nearest one around that takes files.
    pub(super) fn ask_files(&mut self, files: Files, many: bool) {
        let Some(k) = self.takes_files_at(self.clicked) else {
            crate::util::say(
                "Files::open_here is for a click on, or in, an element with @drop-files",
            );
            return;
        };
        let to = Background::default();
        match many {
            true => files.open_many(&to),
            false => files.open(&to),
        }
        let item = self.item_of(self.watch.place(k).1);
        self.dropping.asked = Some((k, item, to));
    }

    /// Takes what was chosen, if it has come.
    pub(super) fn files_chosen(&mut self) {
        let Some((k, item, files)) = self.dropping.asked.take() else {
            return;
        };
        match files.take() {
            Some(files) => self.give_files(k, Some(item), files),
            None => self.dropping.asked = Some((k, item, files)),
        }
    }

    /// `item`: the one it was, if that isn't the one there now.
    fn give_files(&mut self, k: usize, item: Option<Option<usize>>, files: Vec<PathBuf>) {
        let (watch, index) = self.watch.place(k);
        let item = item.unwrap_or_else(|| self.item_of(index));
        if crate::files::hand_over(&files) {
            let id = self.view.meta().watches[watch].id;
            self.view.notice(id, &crate::Notice::default(), item);
        }
    }

    fn takes(&self, what: Watches) -> bool {
        self.view.meta().watches.iter().any(|w| w.what == what)
    }

    /// Whether watch `k` is a `@drop-files` that can be dropped on now.
    fn takes_files(&self, k: usize) -> bool {
        let (watch, index) = self.watch.place(k);
        self.view.meta().watches[watch].what == Watches::DropFiles && self.can_drop_on(index)
    }

    /// Whether box `i` is in view, on top and not disabled.
    pub(super) fn can_drop_on(&self, i: usize) -> bool {
        self.in_view(i) && self.reachable(i) && !self.is_off(i)
    }

    /// The innermost that is at `at`.
    fn takes_files_at(&self, at: (f32, f32)) -> Option<usize> {
        let on = |&k: &usize| self.takes_files(k) && self.hit(self.watch.place(k).1, at);
        let all = (0..self.watch.len()).filter(on);
        all.max_by_key(|&k| self.groups.place(self.watch.place(k).1))
    }
}
