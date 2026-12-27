//! Paths like `/orders/7`, and which `<route path="/orders/:id">` they fit.
//! What an app has with `import "ruvi:route";` is in `ruvi-build`,
//! `rust/route.rs`. It and `ruvi-build` itself use these too.

/// The parts of a path: `/orders/7/` has `orders` and `7`.
fn parts(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|p| !p.is_empty())
}

/// Whether `path` is one that `pattern` stands for. In it, `:id` is any one
/// part, and a `*` at the end is all that follows, also nothing.
///
/// ```
/// use ruvi::route::fits;
/// assert!(fits("/orders/7", "/orders/:id"));
/// assert!(fits("/orders", "/orders/*") && fits("/orders/7/edit", "/orders/*"));
/// assert!(!fits("/orders", "/orders/:id"));
/// ```
pub fn fits(path: &str, pattern: &str) -> bool {
    let mut have = parts(path);
    for want in parts(pattern) {
        if want == "*" {
            return true;
        }
        match have.next() {
            Some(p) if want.starts_with(':') || p == want => {}
            _ => return false,
        }
    }
    have.next().is_none()
}

/// The part of `path` with place `n`, from 0, or `""`: of `/orders/7`, 1 is `7`.
pub fn part(path: &str, n: usize) -> &str {
    parts(path).nth(n).unwrap_or_default()
}

/// Whether `path` is `to` or a page below it: what marks a menu's item as the
/// open one. Everything is below `/`, so that is only itself.
pub fn under(path: &str, to: &str) -> bool {
    let mut have = parts(path);
    match parts(to).next() {
        None => have.next().is_none(),
        Some(_) => parts(to).all(|want| have.next() == Some(want)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_fits_a_pattern() {
        for (path, pattern, yes) in [
            ("/", "/", true),
            ("", "/", true),
            ("/orders", "/", false),
            ("/", "/orders", false),
            ("/orders/", "/orders", true),
            ("/orders/7", "/orders", false),
            ("/orders/7", "/orders/:id", true),
            ("/orders/", "/orders/:id", false),
            ("/orders/7/edit", "/orders/:id", false),
            ("/orders/7/edit", "/orders/:id/edit", true),
            ("/orders/7/edit", "/orders/*", true),
            ("/orders", "/orders/*", true),
            ("/order", "/orders/*", false),
            ("/", "*", true),
            ("/a/b", "*", true),
        ] {
            assert_eq!(fits(path, pattern), yes, "{path} in {pattern}");
        }
    }

    #[test]
    fn a_page_is_under_those_before_it() {
        assert!(under("/orders/7", "/orders") && under("/orders", "/orders"));
        assert!(!under("/orders", "/orders/7") && !under("/orders-old", "/orders"));
        assert!(under("/", "/") && !under("/orders", "/"));
        assert_eq!((part("/orders/7", 1), part("/orders", 1)), ("7", ""));
    }
}
