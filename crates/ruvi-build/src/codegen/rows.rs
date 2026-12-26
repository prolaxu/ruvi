//! The rows of lists: what code calls the current row of a list and of those
//! around it, how rows are numbered, and where their items are.
//!
//! In a method, the innermost list's row is `i` and its item `it`; those
//! around it are `i0`, `i1`, ... and `it0`, `it1`, ..., outermost first. In a
//! layout function they are `cx.slot` and `cx.at[0]`, `cx.at[1]`, ... A row
//! number counts over all the rows around it: outer row `o`, inner row `j` is
//! `o * max + j`.

use super::*;

impl Gen {
    /// The lists around list `l`, outermost first, and itself.
    pub(super) fn chain(&self, l: usize) -> Vec<usize> {
        chain_of(&self.lists, l)
    }

    /// The spans around span `k`, outermost first, and itself.
    pub(super) fn span_chain(&self, k: usize) -> Vec<Span> {
        let mut out = vec![self.spans[k]];
        while let Some(p) = out[0].parent {
            out.insert(0, self.spans[p]);
        }
        out
    }

    /// How deep list `l` is around the current one; `None` for the current
    /// one itself.
    fn depth(&self, l: usize) -> Option<usize> {
        // An entry of `v-by` is in the row of its item.
        let l = self.lists[l].twin.unwrap_or(l);
        let cur = self.cur_list.get().unwrap_or(l);
        if cur == l {
            return None;
        }
        let at = self.chain(cur).iter().position(|&c| c == l);
        Some(at.unwrap_or(self.chain(l).len() - 1))
    }

    /// The current row of list `l`, in its list.
    pub(super) fn index(&self, l: usize, at: At) -> String {
        match (self.depth(l), at) {
            (None, At::Layout) => "cx.slot".into(),
            (Some(d), At::Layout) => format!("cx.at[{d}]"),
            (None, At::Method) => "i".into(),
            (Some(d), At::Method) => format!("i{d}"),
        }
    }

    /// The current item of list `l`, copied out by `items_let`.
    pub(super) fn item(&self, l: usize) -> String {
        self.depth(l).map_or("it".into(), |d| format!("it{d}"))
    }

    /// The number of list `l`'s current row.
    pub(super) fn row_of(&self, l: usize, at: At) -> String {
        let mut out = String::new();
        for (k, c) in self.chain(l).into_iter().enumerate() {
            let i = self.index(c, at);
            out = match k {
                0 => i,
                1 => format!("{out} * {} + {i}", self.lists[c].max),
                _ => format!("({out}) * {} + {i}", self.lists[c].max),
            };
        }
        out
    }

    /// The rows that row number `n` is, as a pattern and a value.
    pub(super) fn rows_from(&self, l: usize, n: &str) -> (String, String) {
        let chain = self.chain(l);
        if chain.len() == 1 {
            return (self.index(l, At::Method), n.into());
        }
        let mut under = 1;
        let mut each = Vec::new();
        for (k, &c) in chain.iter().enumerate().rev() {
            let max = self.lists[c].max;
            let mut part = n.to_string();
            if under > 1 {
                part += &format!(" / {under}");
            }
            if k > 0 {
                part += &format!(" % {max}");
            }
            each.insert(0, part);
            under *= max;
        }
        let names: Vec<String> = chain.iter().map(|&c| self.index(c, At::Method)).collect();
        (
            format!("({})", names.join(", ")),
            format!("({})", each.join(", ")),
        )
    }

    /// Store `s` as a place in code: `notes`, or for a component's state in
    /// a list row, that row's copy (`toggle_1[cx.slot]`).
    pub(super) fn store_at(&self, s: usize, at: At) -> String {
        let name = &self.stores[s];
        match self.store_rows[s] {
            None => name.clone(),
            Some((l, _)) => in_row(name, &self.row_of(l, at)),
        }
    }

    /// List `l` itself, a `Vec` of the state `base`.
    /// With `v-by`, the items in that order.
    pub(super) fn list_in(&self, l: usize, base: &str, at: At) -> String {
        self.ordered(l, base, at, self.vec_in(l, base, at))
    }

    /// The `Vec` that list `l` is, however it is ordered.
    fn vec_in(&self, l: usize, base: &str, at: At) -> String {
        let def = &self.lists[l];
        match def.parent {
            None => format!("{base}.{}.{}", self.store_at(def.store, at), def.name),
            Some(p) => format!(
                "{}[{}].{}",
                self.list_in(p, base, at),
                self.index(p, at),
                def.name
            ),
        }
    }

    /// The items in `list`, which is list `l`, in the order it has.
    fn ordered(&self, l: usize, base: &str, at: At, list: String) -> String {
        match self.lists[l].by {
            None => list,
            Some(by) => format!("::ruvi::__by(&{list}, &{})", self.vec_in(by, base, at)),
        }
    }

    /// Where the current item of list `l` is in its `Vec`.
    pub(super) fn place(&self, l: usize, at: At) -> String {
        let i = self.index(l, at);
        let base = if at == At::Layout { "v" } else { "self" };
        match self.lists[l].by {
            None => i,
            Some(by) => format!("::ruvi::__at(&{}, {i})", self.vec_in(by, base, at)),
        }
    }

    /// List `l`, reached through the items already copied out around it.
    pub(super) fn list_by_item(&self, l: usize) -> String {
        let def = &self.lists[l];
        match def.parent {
            None => self.list_in(l, "self", At::Method),
            Some(p) => {
                let list = format!("{}.{}", self.item(p), def.name);
                self.ordered(l, "self", At::Method, list)
            }
        }
    }

    /// The current item of list `l` in `base`, as an `Option`: an earlier
    /// step may have removed it. `get` is `get` or `get_mut`.
    pub(super) fn item_in(&self, l: usize, base: &str, get: &str) -> String {
        let def = &self.lists[l];
        let i = self.index(l, At::Method);
        let one = |list: String| match (def.by, get) {
            (Some(by), "get_mut") => {
                let by = self.vec_in(by, base, At::Method);
                format!("::ruvi::__by_mut(&mut {list}, &{by}, {i})")
            }
            _ => format!("{}.{get}({i})", self.ordered(l, base, At::Method, list)),
        };
        match def.parent {
            None => one(self.vec_in(l, base, At::Method)),
            Some(p) => format!(
                "{}.and_then(|o| {})",
                self.item_in(p, base, get),
                one(format!("o.{}", def.name))
            ),
        }
    }

    /// Whether list `l` and those around it have their current rows.
    pub(super) fn has_rows(&self, l: usize) -> String {
        let each: Vec<String> = self
            .chain(l)
            .into_iter()
            .map(|c| {
                let list = self.list_in(c, "self", At::Method);
                format!("{} < {list}.len()", self.index(c, At::Method))
            })
            .collect();
        each.join(" && ")
    }

    /// Statements that copy the current items of list `l` and those around
    /// it out of the state, once `has_rows` holds.
    pub(super) fn items_let(&self, l: usize) -> String {
        let mut out = String::new();
        let mut names = Vec::new();
        for c in self.chain(l) {
            let (it, i) = (self.item(c), self.index(c, At::Method));
            let _ = write!(out, "let {it} = {}[{i}].clone(); ", self.list_by_item(c));
            names.push(format!("&{it}"));
        }
        // With `v-by`, it can be the entry that is used.
        if names.len() > 1 || self.lists[l].by.is_some() {
            let _ = write!(out, "let _ = ({}); ", names.join(", "));
        }
        out
    }

    /// The same in a function that returns an `Option`, by reference or
    /// copied.
    pub(super) fn items_try(&self, l: usize, copied: bool) -> String {
        let mut out = String::new();
        let clone = if copied { ".clone()" } else { "" };
        for c in self.chain(l) {
            let (it, i) = (self.item(c), self.index(c, At::Method));
            let list = self.list_by_item(c);
            let _ = write!(out, "let {it} = {list}.get({i})?{clone}; let _ = &{it}; ");
        }
        out
    }

    /// The innermost list span whose first row holds box (or label) `i`.
    pub(super) fn innermost(&self, i: usize, texts: bool) -> Option<usize> {
        // One in another comes after it.
        self.spans.iter().rposition(|sp| {
            let r = if texts { sp.texts } else { sp.boxes };
            (r.0..r.1).contains(&i)
        })
    }

    /// A call of a store's method on the state `base`.
    pub(super) fn call(&self, c: &Call, base: &str) -> String {
        let store = match c.row {
            None => c.store.clone(),
            Some(l) => in_row(&c.store, &self.row_of(l, At::Method)),
        };
        let mut args: Vec<String> = c.index.iter().map(|&l| self.place(l, At::Method)).collect();
        for (n, ty) in &c.values {
            args.push(match ty {
                ValTy::Is(VarType::F32) => format!("ev{n} as _"),
                // To a `String`, `&str` or `Cow<str>`.
                ValTy::Is(VarType::String) => {
                    format!("::std::convert::Into::into(ev{n}.as_str())")
                }
                ValTy::Item(_) => format!("ev{n}.clone()"),
                ValTy::ItemRef(_) => format!("&ev{n}"),
                ValTy::List(e) => format!("&{}", self.code(e, At::Method)),
                ValTy::Code(code) => code.clone(),
                _ => format!("ev{n}"),
            });
        }
        let mut call = format!("{base}.{store}.{}({})", c.name, args.join(", "));
        if c.fallible {
            let report = if c.on_error {
                format!("{base}.{store}.on_error(::std::string::ToString::to_string(&e))")
            } else {
                format!("::ruvi::report({:?}, &e)", c.path())
            };
            call = format!("if let ::std::result::Result::Err(e) = {call} {{ {report}; }}");
        }
        if c.answers {
            call = format!("used = {call}");
        }
        match c.index.last() {
            Some(&l) => format!("{{ if {} {{ {call}; }} }}", self.has_rows(l)),
            None => format!("{{ {call}; }}"),
        }
    }
}
