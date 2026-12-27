//! `<route path="/orders/:id">` shows what is in it while the app's `route` is
//! at such a path, and `to="/orders/7"` goes there on a click.

use super::*;

const IMPORT: &str = "it needs import \"ruvi:route\"; at the top of an <rscript>";

impl<'a, 'input> Ctx<'a, 'input> {
    /// Whether `node` is a `<route>`, and not a component of the app's own.
    pub(super) fn is_route(&self, node: XNode) -> bool {
        node.has_tag_name("route") && !self.components.contains_key("route")
    }

    /// Whether the app has the store of `import "ruvi:route";`.
    fn has_route(&self) -> bool {
        let mut all = self.stores.iter();
        all.any(|s| s.name == "route" && s.ty == "Route")
    }

    /// When `node`, a `<route>`, shows: its path fits, and none of those right
    /// before it, `others`, did. It is added to them.
    pub(super) fn route(
        &mut self,
        node: XNode,
        others: &mut Vec<(String, Expr)>,
    ) -> Result<Expr, Error> {
        if !self.has_route() {
            return Err(self.err(node, format!("<route> shows a page of the app: {IMPORT}")));
        }
        self.check_attrs(node, &["path", "v-if"])?;
        self.check_stray_text(node)?;
        let path = node.attribute("path").unwrap_or_default().trim();
        if let Err(what) = pattern(path) {
            return Err(self.err(node, what));
        }
        if others.iter().any(|(p, _)| covers(p, path)) {
            return Err(self.err(
                node,
                format!("this <route> never shows: one before it takes all of '{path}'"),
            ));
        }
        let fits = match path {
            "*" => Expr::Bool(true),
            _ => {
                let src = format!("on_path(route.path, '{path}')");
                self.expr_src(node, "path", &src, VarType::Bool)?
            }
        };
        let before = others.iter().filter(|(p, _)| both(p, path));
        let show = before.fold(fits.clone(), |all, (_, e)| and(not(e.clone()), all));
        others.push((path.to_string(), fits));
        self.routes.push(path.to_string());
        Ok(show)
    }

    /// What is in a `<route>`. The names in its path are there: `id`.
    pub(super) fn in_route(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
    ) -> Result<Vec<Node>, Error> {
        let around = match self.frames.last() {
            Some(f) => f.props.clone(),
            None => self.slot_props.clone(),
        };
        let mut here = around.clone();
        let path = node.attribute("path").unwrap_or_default();
        for (n, part) in parts(path).enumerate() {
            if let Some(name) = part.strip_prefix(':') {
                let value = Prop::bound(format!("path_part(route.path, {n})"));
                here.insert(name.to_string(), value);
            }
        }
        self.set_props(here);
        let nodes = self.children(node, clip, flow);
        self.set_props(around);
        nodes
    }

    /// Where a click on `node` goes, as an expression; none if it has no `to`,
    /// or an empty one.
    pub(super) fn to(&self, node: XNode) -> Result<Option<String>, Error> {
        let to = match self.raw(node, "to") {
            None => return Ok(None),
            Some(v) if v.trim().is_empty() => return Ok(None),
            Some(v) => match binding(&v) {
                Some(e) => e.to_string(),
                None => {
                    let to = v.trim();
                    let part = |p: &str| !p.contains([':', '*', '\'']);
                    if !to.starts_with('/') || !parts(to).all(part) {
                        return Err(self.err(
                            node,
                            format!("to is the path of a page, like to=\"/orders\" or :to=\"'/orders/' + o.id\", not '{to}'; href opens links"),
                        ));
                    }
                    let nowhere = self.err(node, format!("no <route> is for '{to}'"));
                    self.opened.borrow_mut().push((to.to_string(), nowhere));
                    format!("'{to}'")
                }
            },
        };
        if !self.has_route() {
            return Err(self.err(node, format!("to opens a page of the app: {IMPORT}")));
        }
        Ok(Some(to))
    }

    /// `action`, and then the page of a `to`.
    pub(super) fn go(&self, node: XNode, action: Option<Action>) -> Result<Option<Action>, Error> {
        let Some(to) = self.to(node)? else {
            return Ok(action);
        };
        if self.has(node, "href") && self.href(node)?.is_some() {
            return Err(self.err(node, "to and href both say what a click opens; take one"));
        }
        let go = self.action(node, "to", &format!("route.go({to})"))?;
        let go = self.unless_disabled(node, Some(go))?;
        Ok(match (action, go) {
            (Some(mut a), Some(go)) => {
                a.steps.extend(go.steps);
                a.id = self.handler_id();
                a.list = a.list.or(go.list);
                a.row = self.per_row(&a.steps);
                Some(a)
            }
            (a, go) => a.or(go),
        })
    }

    /// That every fixed `to` has a `<route>`, in an app that has some.
    pub(super) fn check_routes(&self) -> Result<(), Error> {
        let opened = self.opened.take();
        if self.routes.is_empty() {
            return Ok(());
        }
        for (to, mut nowhere) in opened {
            if self.routes.iter().any(|r| r != "*" && covers(r, &to)) {
                continue;
            }
            let mut have = self.routes.clone();
            have.sort_unstable();
            have.dedup();
            if let Error::Schema { message, .. } = &mut nowhere {
                *message += &format!("; there are: {}", have.join(", "));
            }
            return Err(nowhere);
        }
        Ok(())
    }
}

/// The parts of a path, as `ruvi::route` has them.
fn parts(path: &str) -> impl Iterator<Item = &str> {
    path.trim().split('/').filter(|p| !p.is_empty())
}

/// Whether `path` is one for a `<route>`.
fn pattern(path: &str) -> Result<(), String> {
    const LIKE: &str = "like path=\"/orders\", path=\"/orders/:id\" or path=\"/orders/*\"";
    if path == "*" {
        return Ok(());
    }
    if !path.starts_with('/') || path.contains(['\'', '\\', '{', '"']) {
        return Err(format!(
            "a <route> has a path, {LIKE}; path=\"*\" is any other"
        ));
    }
    let all: Vec<&str> = parts(path).collect();
    let mut names = HashSet::new();
    for (k, p) in all.iter().enumerate() {
        if let Some(name) = p.strip_prefix(':') {
            if !valid_name(name) {
                return Err(format!("':{name}' in a path: a name has a-z, 0-9 and _"));
            }
            if !names.insert(name) {
                return Err(format!("':{name}' is in this path twice"));
            }
        } else if p.contains('*') && (*p != "*" || k + 1 < all.len()) {
            return Err(format!("a * stands alone, at the end of a path, {LIKE}"));
        }
    }
    Ok(())
}

/// Whether all paths of `b` are paths of `a`: `/orders/:id` has `/orders/new`.
fn covers(a: &str, b: &str) -> bool {
    let mut b = parts(b);
    for p in parts(a) {
        match (p, b.next()) {
            ("*", _) => return true,
            (_, None | Some("*")) => return false,
            (p, Some(q)) if p.starts_with(':') || p == q => {}
            _ => return false,
        }
    }
    b.next().is_none()
}

/// Whether some path is one of both.
fn both(a: &str, b: &str) -> bool {
    let (mut a, mut b) = (parts(a), parts(b));
    loop {
        match (a.next(), b.next()) {
            (Some("*"), _) | (_, Some("*")) | (None, None) => return true,
            (Some(p), Some(q)) if p == q || p.starts_with(':') || q.starts_with(':') => {}
            _ => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn which_routes_hide_others() {
        assert!(covers("/orders/:id", "/orders/new") && !covers("/orders/new", "/orders/:id"));
        assert!(covers("*", "/") && covers("/a/*", "/a") && covers("/a/*", "/a/:b"));
        assert!(!covers("/a/:b", "/a/*") && !covers("/", "/a"));
        assert!(both("/orders/new", "/orders/:id") && both("/:a/x", "/y/:b"));
        assert!(!both("/orders", "/orders/:id") && !both("/a", "/b") && both("/a", "/a/*"));
    }
}
