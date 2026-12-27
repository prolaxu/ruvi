//! What the kit says by itself, in the language of the app: "Cancel" on a
//! dialog, "At least 3 characters" under a field, the names of the months.
//!
//! For an app in one other language, a `<style>` says all of it:
//!
//! ```xml
//! <defaults for="words" cancel="Abbrechen" required="Bitte ausfüllen" />
//! ```
//!
//! To change it while the app runs, a store calls [`set`]. [`ENGLISH`] has all
//! there is. In a component of yours, `{{ word('cancel') }}` shows one.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::fmt::{self, Display, Write};

/// Every word, with what it is in English. `{}` is where a number or a name
/// goes, one after the other; lists have a `|` between their parts.
// `ruvi-build` has the same list, in `src/words.rs`: a test compares them.
pub const ENGLISH: &[(&str, &str)] = &[
    ("ok", "OK"),
    ("cancel", "Cancel"),
    ("close", "Close"),
    ("minimize", "Minimize"),
    ("maximize", "Maximize"),
    ("restore", "Restore"),
    ("clear", "Clear"),
    ("set", "Set"),
    ("search", "Search"),
    ("loading", "Loading"),
    ("refresh", "Refresh"),
    ("more", "More"),
    ("remove", "Remove {}"),
    ("resize", "Resize"),
    ("expand", "Expand"),
    ("collapse", "Collapse"),
    ("navigation", "Navigation"),
    ("breadcrumbs", "Breadcrumbs"),
    ("to_top", "Back to top"),
    ("to_end", "To the end"),
    ("pages", "Pages"),
    ("page", "Page"),
    ("page_number", "Page {}"),
    ("page_of", "Page {} of {}"),
    ("first_page", "First page"),
    ("previous_page", "Previous page"),
    ("next_page", "Next page"),
    ("last_page", "Last page"),
    ("rating", "Rating"),
    ("star", "1 star"),
    ("stars", "{} stars"),
    ("increase", "Increase"),
    ("decrease", "Decrease"),
    ("partly_checked", "partly checked"),
    ("range_start", "the start, up to {}"),
    ("range_end", "the end, from {}"),
    ("previous_year", "Previous year"),
    ("previous_month", "Previous month"),
    ("next_month", "Next month"),
    ("next_year", "Next year"),
    ("earlier_years", "Earlier years"),
    ("later_years", "Later years"),
    ("pick_month", "Pick a month"),
    ("pick_year", "Pick a year"),
    ("today", "Today"),
    ("now", "Now"),
    ("marked", "Marked"),
    ("am", "AM"),
    ("pm", "PM"),
    ("date_format", "YYYY-MM-DD"),
    (
        "months",
        "January|February|March|April|May|June|July|August|September|October|November|December",
    ),
    (
        "months_short",
        "Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec",
    ),
    ("weekdays", "Mo|Tu|We|Th|Fr|Sa|Su"),
    (
        "days",
        "Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday",
    ),
    ("days_short", "Mon|Tue|Wed|Thu|Fri|Sat|Sun"),
    // After 1, 2 and 3, and after any other number.
    ("ordinals", "st|nd|rd|th"),
    ("hour", "Hour"),
    ("minute", "Minute"),
    ("second", "Second"),
    ("hex", "Hex"),
    ("hue", "Hue"),
    ("saturation", "Saturation"),
    ("brightness", "Brightness"),
    ("opacity", "Opacity"),
    ("red", "Red"),
    ("orange", "Orange"),
    ("amber", "Amber"),
    ("green", "Green"),
    ("teal", "Teal"),
    ("cyan", "Cyan"),
    ("blue", "Blue"),
    ("violet", "Violet"),
    ("pink", "Pink"),
    ("gray", "Gray"),
    ("white", "White"),
    ("black", "Black"),
    ("required", "This is needed"),
    ("min_length", "At least {} characters"),
    ("max_length", "At most {} characters"),
    ("min_picked", "Pick at least {}"),
    ("max_picked", "Pick at most {}"),
    ("min", "At least {}"),
    ("max", "At most {}"),
    ("between", "From {} to {}"),
    ("number", "Not a number"),
    ("integer", "Not a whole number"),
    ("email", "Not an email address"),
    ("url", "Not a web address"),
    ("date", "Not a date"),
    ("time", "Not a time"),
    ("hex_color", "Not a color like #ff8800"),
    ("pattern", "Not written as it should be"),
    ("same", "These are not the same"),
    ("pick_file", "Choose a file"),
    ("pick_files", "Choose files"),
    ("drop_files", "Drop files here, or click to choose them"),
    ("files", "{} files"),
    ("upload", "Upload"),
    ("stop", "Stop"),
    ("uploading", "uploading"),
    ("uploaded", "uploaded"),
    ("failed", "failed"),
    ("file_kind", "{} isn't of the right kind"),
    ("file_size", "{} is bigger than {}"),
    ("files_size", "Together more than {}"),
    ("file_twice", "{} is there already"),
    ("file_unreadable", "{} can't be read"),
    ("one_file", "Only one file"),
    ("max_files", "At most {} files"),
    ("rows_per_page", "Rows per page"),
    ("all_rows", "All"),
    ("rows_of", "{}-{} of {}"),
    ("rows", "{} rows"),
    ("no_data", "Nothing here yet"),
    ("no_results", "Nothing found"),
    ("sorted_up", "sorted up"),
    ("sorted_down", "sorted down"),
    ("select_row", "Select {}"),
    ("select_all", "Select all"),
    ("rows_picked", "{} selected"),
    ("sort_by", "Sort by"),
    ("columns", "Columns"),
    ("expand_row", "Details of {}"),
    ("carousel", "Carousel"),
    ("slide_of", "Slide {} of {}"),
    ("previous_slide", "Previous slide"),
    ("next_slide", "Next slide"),
    ("you", "You"),
];

type Words = Vec<(String, String)>;

thread_local! {
    static SET: RefCell<Words> = const { RefCell::new(Vec::new()) };
    /// What the `<style>` of the window says whose turn it is.
    static STYLE: Cell<&'static [(&'static str, &'static str)]> = const { Cell::new(&[]) };
}

/// [`set`] was given a name that is no word of the kit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownWord {
    name: String,
    nearest: Option<&'static str>,
}

impl Display for UnknownWord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the kit has no word '{}'", self.name)?;
        match self.nearest {
            Some(n) => write!(f, "; did you mean '{n}'?"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for UnknownWord {}

/// Says these words from now on, in every window. Those that aren't in it are
/// as before [`set`]: what the `<style>` has, or English. So this changes the
/// language, and `set([])`, with the types written out, or [`reset`] goes back.
///
/// ```ignore
/// ruvi::words::set([
///     ("ok", "OK"),
///     ("cancel", "Annuler"),
///     ("min_length", "Au moins {} caractères"),
/// ])?;
/// ```
///
/// Call it in an action or in `init`, on the UI's thread.
///
/// # Errors
///
/// If the kit has no word of a name, which names the closest. The others are
/// set.
pub fn set<N, T>(words: impl IntoIterator<Item = (N, T)>) -> Result<(), UnknownWord>
where
    N: Into<String>,
    T: Into<String>,
{
    let words = words.into_iter().map(|(n, t)| (n.into(), t.into()));
    let is_one = |n: &String| ENGLISH.iter().any(|e| e.0 == n);
    let (known, unknown): (Words, Words) = words.partition(|(n, _)| is_one(n));
    let changed = SET.with_borrow_mut(|s| std::mem::replace(s, known) != *s);
    if changed {
        crate::theme::touch();
    }
    match unknown.into_iter().next() {
        None => Ok(()),
        Some((name, _)) => Err(UnknownWord {
            nearest: crate::theme::nearest(&name, ENGLISH.iter().map(|e| e.0)),
            name,
        }),
    }
}

/// Undoes [`set`].
pub fn reset() {
    let _ = set::<String, String>([]);
}

/// The word `name`, in the language that the app has now.
pub fn word(name: &'static str) -> Cow<'static, str> {
    let set = SET.with_borrow(|s| {
        let one = s.iter().find(|w| w.0 == name);
        one.map(|w| Cow::Owned(w.1.clone()))
    });
    set.unwrap_or_else(|| {
        let mut all = STYLE.get().iter().chain(ENGLISH);
        Cow::Borrowed(all.find(|w| w.0 == name).map_or("", |w| w.1))
    })
}

/// The part with place `n`, from 0, of a word that is a list: `part("months", 0)`.
pub fn part(name: &'static str, n: usize) -> String {
    word(name).split('|').nth(n).unwrap_or_default().to_string()
}

/// [`word`], with `values` where it has a `{}`.
pub fn with(name: &'static str, values: &[&dyn Display]) -> String {
    let word = word(name);
    let mut parts = word.split("{}");
    let mut out = parts.next().unwrap_or_default().to_string();
    let mut values = values.iter();
    for p in parts {
        if let Some(v) = values.next() {
            let _ = write!(out, "{v}");
        }
        out.push_str(p);
    }
    out
}

/// Undoes what a test did, if the thread still has it.
pub(crate) fn forget() {
    let set = SET.try_with(|s| {
        s.try_borrow_mut().is_ok_and(|mut s| {
            !s.is_empty() && {
                s.clear();
                true
            }
        })
    });
    if set.unwrap_or(false) {
        crate::theme::touch();
    }
}

/// It is the turn of a window whose `<style>` has these.
pub(crate) fn enter(style: &'static [(&'static str, &'static str)]) {
    STYLE.set(style);
}

/// Whether any word may be another than in English.
pub(crate) fn changed() -> bool {
    !STYLE.get().is_empty() || SET.with_borrow(|s| !s.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_what_was_set_last() {
        assert_eq!(word("cancel"), "Cancel");
        enter(&[("cancel", "Abbrechen"), ("ok", "Gut")]);
        assert_eq!((&*word("cancel"), &*word("close")), ("Abbrechen", "Close"));
        set([("cancel", "Annuler")]).unwrap();
        assert_eq!((&*word("cancel"), &*word("ok")), ("Annuler", "Gut"));
        // Another language: nothing is left of the one before.
        set([("close", "Cerrar")]).unwrap();
        assert_eq!((&*word("cancel"), &*word("close")), ("Abbrechen", "Cerrar"));
        reset();
        assert_eq!(word("close"), "Close");
        enter(&[]);
    }

    #[test]
    fn values_go_where_they_belong() {
        assert_eq!(with("min_length", &[&3.0_f32]), "At least 3 characters");
        assert_eq!(with("between", &[&1.5_f32, &9.0_f32]), "From 1.5 to 9");
        // A language that doesn't say it, or says it once more.
        set([("min", "zu klein"), ("max", "{}, {}")]).unwrap();
        assert_eq!(with("min", &[&3.0_f32]), "zu klein");
        assert_eq!(with("max", &[&3.0_f32]), "3, ");
        reset();
        assert_eq!(part("months", 11), "December");
        assert_eq!(part("months", 12), "");
    }

    #[test]
    fn a_misspelled_word_names_the_closest() {
        let e = set([("cancle", "Nein"), ("ok", "Ja")]).unwrap_err();
        assert_eq!(
            e.to_string(),
            "the kit has no word 'cancle'; did you mean 'cancel'?"
        );
        assert_eq!(word("ok"), "Ja", "the others are set");
        reset();
    }
}
