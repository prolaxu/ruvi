//! Rust for expressions: names resolved to state, list items and indexes,
//! and `{{ }}` templates as `format!` calls.

use super::*;

impl Gen {
    /// Code for whether overlay `o` is open: its own `v-if`, and that of any
    /// overlay it is in.
    pub(super) fn overlay_open(&self, ui: &Ui, o: &Overlay, at: At) -> String {
        let own = o.show.as_ref().map(|e| self.code(e, at));
        let around = ui.overlay_around(o).map(|p| self.overlay_open(ui, p, at));
        match (around, own) {
            (Some(a), Some(b)) => format!("({a}) && ({b})"),
            (Some(one), None) | (None, Some(one)) => one,
            (None, None) => "true".into(),
        }
    }

    /// Rust for an expression, run `at` a kind of place.
    pub(super) fn code(&self, e: &Expr, at: At) -> String {
        if at == At::Layout {
            self.laid_out.borrow_mut().push(e.clone());
        }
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
            Sym::Focused(k) => {
                let row = self.inputs[*k].map_or("0".into(), |l| self.row_of(l, at));
                format!("({base}.rui_focus == ::std::option::Option::Some(({k}, {row})))")
            }
            Sym::Event(k) => format!("ev.{}", ["x", "y", "start", "dx", "dy", "end"][*k as usize]),
            Sym::Space(0) => "aw".into(),
            Sym::Space(_) => "ah.unwrap_or(0.0)".into(),
            Sym::Payload(n, VarType::F32) => format!("(ev{n} as f32)"),
            Sym::Payload(n, VarType::String) => format!("::rui::__text(&ev{n})"),
            Sym::Payload(n, _) => format!("ev{n}"),
            Sym::PayloadField {
                n,
                field,
                access,
                call,
            } => read(format!("ev{n}.{field}"), *access, *call),
        }
    }

    /// A statement that shows `template` in the label at `text`, in the
    /// buffer it has: labels don't allocate once they are as long as they get.
    pub(super) fn write_label(&self, text: &str, template: &[Segment]) -> String {
        if let [Segment::Expr {
            expr,
            ty,
            precision: None,
        }] = template
        {
            let e = self.code(expr, At::Method);
            if expr.picks_literals() {
                return format!("{text} = {e};");
            }
            if *ty == VarType::String {
                return format!("::rui::__set(&mut {text}, &{e});");
            }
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
        format!(
            "::rui::__write(&mut {text}, ::std::format_args!({fmt:?}, {}));",
            args.join(", ")
        )
    }

    /// Statements that write what follows state in how box `b` is drawn into
    /// the box at `place`, each with what it reads.
    pub(super) fn write_box(&self, b: &GenBox, place: &str) -> Vec<(Vec<Expr>, String)> {
        let mut out = Vec::new();
        if let Some(e) = &b.bind_bg {
            let c = self.code(e, At::Method);
            out.push((
                vec![e.clone()],
                format!("{{ let x = {c}; let b = &mut {place}; b.bg_color_start = x; b.bg_color_end = x; }}"),
            ));
        }
        if let Some((w, c)) = &b.bind_border {
            let (cw, cc) = (self.code(w, At::Method), self.code(c, At::Method));
            out.push((
                vec![w.clone(), c.clone()],
                format!("{{ let (w, x) = ({cw}, {cc}); let b = &mut {place}; b.extra[0] = w; b.border_color = x; }}"),
            ));
        }
        if let Some(e) = &b.bind_radius {
            let c = self.code(e, At::Method);
            out.push((vec![e.clone()], format!("{place}.style[0] = {c};")));
        }
        if let Some(s) = &b.bind_shadow {
            let [x, y, blur, color] = s.each_ref().map(|e| self.code(e, At::Method));
            out.push((
                s.to_vec(),
                format!("{{ let (x, y, blur, color) = ({x}, {y}, {blur}, {color}); let b = &mut {place}; b.style[1] = blur; b.style[2] = x; b.style[3] = y; b.shadow_color = color; }}"),
            ));
        }
        // Fixed ones are in `initial_boxes`.
        if let Some(e) = b.opacity.as_ref().filter(|e| !matches!(e, Expr::Num(_))) {
            let c = self.code(e, At::Method);
            out.push((
                vec![e.clone()],
                format!("{place}.extra[2] = 1.0 - {c}.clamp(0.0, 1.0);"),
            ));
        }
        if let Some(e) = b.arc.as_ref().filter(|e| !matches!(e, Expr::Num(_))) {
            let c = self.code(e, At::Method);
            out.push((
                vec![e.clone()],
                format!("{place}.extra[3] = {c}.clamp(0.0001, 1.0);"),
            ));
        }
        if let Some(e) = b.line.as_ref().filter(|e| !matches!(e, Expr::Num(_))) {
            let c = self.code(e, At::Method);
            out.push((vec![e.clone()], format!("{place}.extra[3] = {c};")));
        }
        if let Some(e) = &b.off {
            let c = self.code(e, At::Method);
            let place = place.replace("self.rui_boxes", "self.rui_off");
            out.push((vec![e.clone()], format!("{place} = {c};")));
        }
        out
    }
}
