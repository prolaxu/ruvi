//! What a reader takes for one character: a letter with its accents, a family
//! of emoji, a flag. The caret goes over it at once, and Backspace takes all
//! of it.

use unicode_segmentation::{GraphemeCursor, GraphemeIncomplete};

/// Where the character before `i` starts. `i` counts `char`s, as the caret
/// does.
pub(crate) fn before(text: &str, i: usize) -> usize {
    step(text, i, |c, text| c.prev_boundary(text, 0))
}

/// Where the character after `i` ends.
pub(crate) fn after(text: &str, i: usize) -> usize {
    step(text, i, |c, text| c.next_boundary(text, 0))
}

fn step(
    text: &str,
    i: usize,
    go: impl Fn(&mut GraphemeCursor, &str) -> Result<Option<usize>, GraphemeIncomplete>,
) -> usize {
    let at = text.char_indices().nth(i).map_or(text.len(), |(b, _)| b);
    let mut cursor = GraphemeCursor::new(at, text.len(), true);
    let to = go(&mut cursor, text).ok().flatten().unwrap_or(at);
    text[..to].chars().count()
}
