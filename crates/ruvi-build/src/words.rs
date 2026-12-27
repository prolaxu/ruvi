//! The names of what the kit says by itself, for `word('ok')` and
//! `<defaults for="words">`. `ruvi::words` has what they are.

/// Each name, and how many `{}` it has in English.
pub const WORDS: &[(&str, usize)] = &[
    ("ok", 0),
    ("cancel", 0),
    ("close", 0),
    ("minimize", 0),
    ("maximize", 0),
    ("restore", 0),
    ("clear", 0),
    ("set", 0),
    ("search", 0),
    ("loading", 0),
    ("refresh", 0),
    ("more", 0),
    ("remove", 1),
    ("resize", 0),
    ("expand", 0),
    ("collapse", 0),
    ("navigation", 0),
    ("breadcrumbs", 0),
    ("to_top", 0),
    ("to_end", 0),
    ("pages", 0),
    ("page", 0),
    ("page_number", 1),
    ("page_of", 2),
    ("first_page", 0),
    ("previous_page", 0),
    ("next_page", 0),
    ("last_page", 0),
    ("rating", 0),
    ("star", 0),
    ("stars", 1),
    ("increase", 0),
    ("decrease", 0),
    ("partly_checked", 0),
    ("range_start", 1),
    ("range_end", 1),
    ("previous_year", 0),
    ("previous_month", 0),
    ("next_month", 0),
    ("next_year", 0),
    ("earlier_years", 0),
    ("later_years", 0),
    ("pick_month", 0),
    ("pick_year", 0),
    ("today", 0),
    ("now", 0),
    ("marked", 0),
    ("am", 0),
    ("pm", 0),
    ("date_format", 0),
    ("months", 0),
    ("months_short", 0),
    ("weekdays", 0),
    ("days", 0),
    ("days_short", 0),
    ("ordinals", 0),
    ("hour", 0),
    ("minute", 0),
    ("second", 0),
    ("hex", 0),
    ("hue", 0),
    ("saturation", 0),
    ("brightness", 0),
    ("opacity", 0),
    ("red", 0),
    ("orange", 0),
    ("amber", 0),
    ("green", 0),
    ("teal", 0),
    ("cyan", 0),
    ("blue", 0),
    ("violet", 0),
    ("pink", 0),
    ("gray", 0),
    ("white", 0),
    ("black", 0),
    ("required", 0),
    ("min_length", 1),
    ("max_length", 1),
    ("min_picked", 1),
    ("max_picked", 1),
    ("min", 1),
    ("max", 1),
    ("between", 2),
    ("number", 0),
    ("integer", 0),
    ("email", 0),
    ("url", 0),
    ("date", 0),
    ("time", 0),
    ("hex_color", 0),
    ("pattern", 0),
    ("same", 0),
    ("pick_file", 0),
    ("pick_files", 0),
    ("drop_files", 0),
    ("files", 1),
    ("upload", 0),
    ("stop", 0),
    ("uploading", 0),
    ("uploaded", 0),
    ("failed", 0),
    ("file_kind", 1),
    ("file_size", 2),
    ("files_size", 1),
    ("file_twice", 1),
    ("file_unreadable", 1),
    ("one_file", 0),
    ("max_files", 1),
    ("rows_per_page", 0),
    ("all_rows", 0),
    ("rows_of", 3),
    ("rows", 1),
    ("no_data", 0),
    ("no_results", 0),
    ("sorted_up", 0),
    ("sorted_down", 0),
    ("select_row", 1),
    ("select_all", 0),
    ("rows_picked", 1),
    ("sort_by", 0),
    ("columns", 0),
    ("expand_row", 1),
    ("carousel", 0),
    ("slide_of", 2),
    ("previous_slide", 0),
    ("next_slide", 0),
    ("you", 0),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_runtime_has_the_same_words() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../ruvi/src/words.rs");
        let code = std::fs::read_to_string(path).expect("ruvi's words");
        let all = syn::parse_file(&code).expect("Rust");
        let table = all.items.iter().find_map(|i| match i {
            syn::Item::Const(c) if c.ident == "ENGLISH" => Some(&c.expr),
            _ => None,
        });
        let Some(syn::Expr::Reference(r)) = table.map(|e| &**e) else {
            panic!("no table");
        };
        let syn::Expr::Array(rows) = &*r.expr else {
            panic!("no array");
        };
        let text = |e: &syn::Expr| match e {
            syn::Expr::Lit(l) => match &l.lit {
                syn::Lit::Str(s) => s.value(),
                _ => panic!("no text"),
            },
            _ => panic!("no literal"),
        };
        let theirs = rows.elems.iter().map(|e| match e {
            syn::Expr::Tuple(t) => (text(&t.elems[0]), text(&t.elems[1]).matches("{}").count()),
            _ => panic!("no pair"),
        });
        let ours = WORDS.iter().map(|(n, k)| (n.to_string(), *k));
        assert_eq!(ours.collect::<Vec<_>>(), theirs.collect::<Vec<_>>());
    }
}
