//! Rust for expressions: names resolved to state, list items and indexes,
//! and `{{ }}` templates as `format!` calls.

use super::*;

impl Gen {
    /// Rust for an expression, run `at` a kind of place.
    pub(super) fn code(&self, e: &Expr, at: At) -> String {
        let sym = |s: &Sym| self.sym(s, at);
        let c = e.rust(&sym);
        if c.starts_with('(') || c.starts_with('!') {
            c
        } else {
            format!("({c})")
        }
    }

    pub(super) fn sym(&self, s: &Sym, at: At) -> String {
        let base = if at == At::Layout { "v" } else { "self" };
        let read = |place: String, access: Access, call: bool| {
            let place = if call { format!("{place}()") } else { place };
            match access {
                Access::Plain => place,
                Access::Num => format!("({place} as f32)"),
                Access::Text if call => format!("::rui::__text({place})"),
                Access::Text => format!("::rui::__text(&{place})"),
            }
        };
        match s {
            Sym::Var(i) => {
                let v = &self.vars[*i];
                read(
                    format!("{base}.{}.{}", self.store_at(v.store, at), v.name),
                    v.access,
                    false,
                )
            }
            Sym::ListLen(l) => {
                let d = &self.lists[*l];
                // A virtual list shows every item; others at most `max`.
                if self
                    .spans
                    .iter()
                    .any(|sp| sp.list == *l && sp.window.is_some())
                {
                    format!("({base}.{}.{}.len() as f32)", self.stores[d.store], d.name)
                } else {
                    format!(
                        "({base}.{}.{}.len().min({}) as f32)",
                        self.stores[d.store], d.name, d.max
                    )
                }
            }
            Sym::Getter(g) => {
                let g = &self.getters[*g];
                read(
                    format!("{base}.{}.{}", self.store_at(g.store, at), g.name),
                    g.access,
                    true,
                )
            }
            Sym::Item {
                list,
                field,
                access,
                call,
                ..
            } => {
                // The current row's item, or in a nested list the outer row's.
                let own = self.is_own(*list);
                let place = match at {
                    At::Layout => {
                        let l = &self.lists[*list];
                        let s = &self.stores[l.store];
                        match l.parent {
                            None if own => format!("v.{s}.{}[cx.slot]", l.name),
                            None => format!("v.{s}.{}[cx.outer]", l.name),
                            Some(p) => format!(
                                "v.{s}.{}[cx.outer].{}[cx.slot]",
                                self.lists[p].name, l.name
                            ),
                        }
                    }
                    _ if own => "it".into(),
                    _ => "it0".into(),
                };
                read(format!("{place}.{field}"), *access, *call)
            }
            Sym::Index(list) => {
                let own = self.is_own(*list);
                match (at, own) {
                    (At::Layout, true) => "(cx.slot as f32)".into(),
                    (At::Layout, false) => "(cx.outer as f32)".into(),
                    (_, true) => "(i as f32)".into(),
                    (_, false) => "(i0 as f32)".into(),
                }
            }
            Sym::Focused(k) => format!("({base}.rui_focus == ::std::option::Option::Some({k}))"),
            Sym::Event(0) => "ex".into(),
            Sym::Event(_) => "ey".into(),
        }
    }

    /// A `format!` call that renders a label's template.
    pub(super) fn format_call(&self, template: &[Segment]) -> String {
        if let [Segment::Expr {
            expr, precision, ..
        }] = template
        {
            let e = self.code(expr, At::Method);
            return match precision {
                None => format!("{e}.to_string()"),
                Some(p) => format!("::std::format!(\"{{:.{p}}}\", {e})"),
            };
        }
        let mut fmt = String::new();
        let mut args = Vec::new();
        for seg in template {
            match seg {
                Segment::Lit(s) => fmt.push_str(&s.replace('{', "{{").replace('}', "}}")),
                Segment::Expr {
                    expr, precision, ..
                } => {
                    match precision {
                        Some(p) => {
                            let _ = write!(fmt, "{{:.{p}}}");
                        }
                        None => fmt.push_str("{}"),
                    }
                    args.push(self.code(expr, At::Method));
                }
            }
        }
        format!("::std::format!({fmt:?}, {})", args.join(", "))
    }
}
