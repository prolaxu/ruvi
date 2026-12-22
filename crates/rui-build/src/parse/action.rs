//! Event handlers: `@click="store.save"`, `n += 1`, `$emit(...)`, and the
//! indexes an action takes inside `v-for`.

use super::*;

impl<'a, 'input> Ctx<'a, 'input> {
    /// `@click="store.action"`: a `pub fn action(&mut self)` of a store, or
    /// inside `v-for`, one that takes the item's index: `store.open(i)`.
    pub(super) fn action(&self, node: XNode, key: &str, src: &str) -> Result<Action, Error> {
        self.in_drag.set(key.starts_with("@drag"));
        let r = self.action_steps(node, key, src);
        self.in_drag.set(false);
        r
    }

    pub(super) fn action_steps(&self, node: XNode, key: &str, src: &str) -> Result<Action, Error> {
        let mut steps = Vec::new();
        let (mut any_emit, mut emitted_list) = (false, None);
        for stmt in split_top(src, ';') {
            let stmt = stmt.trim();
            if stmt.is_empty() {
                continue;
            }
            if let Some((ev, value)) = emitted(stmt) {
                let (value, handler) = self.emit(node, key, ev, value)?;
                if let Some(h) = handler {
                    emitted_list = emitted_list.or(h.action.list);
                    if let (Some(p), Some(e)) = (h.value, value) {
                        if h.action.steps.iter().any(|s| s.uses_payload(p.n)) {
                            steps.push(Step::Let(p.n, p.ty, e));
                        }
                    }
                    steps.extend(h.action.steps.iter().cloned());
                }
                any_emit = true;
                continue;
            }
            let step = match assignment(stmt) {
                Some((lhs, op, rhs)) => self.set(node, key, lhs, &op, &rhs)?,
                None => {
                    let (values, call) = self.call(node, key, stmt)?;
                    steps.extend(values);
                    Step::Call(call)
                }
            };
            steps.push(step);
        }
        if steps.is_empty() && !any_emit {
            return Err(self.err(node, format!("{key} is empty")));
        }
        // Inside an auto-close overlay (a menu): the click also closes it.
        if key == "@click" {
            if let Some(close) = self.auto_close.last() {
                steps.extend(close.steps.iter().cloned());
            }
        }
        let id = match steps.as_slice() {
            // In a nested list the row number means (outer, inner), so the
            // same call elsewhere needs a handler of its own.
            [Step::Call(c)] if self.outer.is_none() => c.path(),
            _ => {
                let n = self.handlers.get() + 1;
                self.handlers.set(n);
                format!("@{n}")
            }
        };
        let list = self.alias.as_ref().map(|a| a.list).or(emitted_list);
        let row = self.per_row(&steps);
        Ok(Action {
            id,
            steps,
            list,
            row,
        })
    }

    /// `$emit('picked', value)`: the value, checked against the component's
    /// declaration, and the use site's handler if it gave one.
    #[allow(clippy::type_complexity)]
    fn emit(
        &self,
        node: XNode,
        key: &str,
        ev: &str,
        value: Option<&str>,
    ) -> Result<(Option<Expr>, Option<&Handler>), Error> {
        let Some(frame) = self.frames.last() else {
            return Err(self.err(node, format!("{key}: $emit only works inside a component")));
        };
        let Some(event) = frame.emits.iter().find(|e| e.name == ev) else {
            let have = if frame.emits.is_empty() {
                "(none)".to_string()
            } else {
                event_names(&frame.emits)
            };
            let hint = match ev.strip_prefix("update:") {
                Some(p) => format!("; for v-model, set the prop itself: {p} = ..."),
                None => String::new(),
            };
            return Err(self.err(node, format!("{key}: this component doesn't list '{ev}' in its Emits; its events are: {have}{hint}")));
        };
        let want = event.value.as_ref().and_then(var_type).map(|(t, _)| t);
        let e = match (want, value) {
            (None, None) => None,
            (Some(ty), Some(src)) => Some(self.expr_src(node, key, src, ty)?),
            (Some(ty), None) => {
                return Err(self.err(node, format!("{key}: '{ev}' carries a {}: write $emit('{ev}', value)", ty.name())))
            }
            (None, Some(_)) => {
                return Err(self.err(node, format!("{key}: '{ev}' carries no value; declare its type in #[derive(rui::Emits)], like Picked(i32)")))
            }
        };
        Ok((e, frame.events.get(ev)))
    }

    /// Whether a step uses component state that has a copy per row.
    fn per_row(&self, steps: &[Step]) -> bool {
        let per_row = |s: usize| self.stores[s].rows.is_some();
        steps.iter().any(|st| {
            let mut any = match st {
                Step::Call(c) => c.row,
                Step::Set { var, .. } => per_row(self.vars[*var].store),
                Step::StopIf(_) | Step::Let(..) => false,
            };
            if let Some(e) = st.expr() {
                e.each_sym(&mut |s| match s {
                    Sym::Var(v) => any |= per_row(self.vars[*v].store),
                    Sym::Getter(g) => any |= per_row(self.getters[*g].store),
                    _ => {}
                });
            }
            any
        })
    }

    /// An id no other handler has.
    pub(super) fn handler_id(&self) -> String {
        let n = self.handlers.get() + 1;
        self.handlers.set(n);
        format!("@{n}")
    }

    /// The element's `disabled`: `Expr::Bool` if no state changes it.
    pub(super) fn disabled(&self, node: XNode) -> Result<Expr, Error> {
        let src = self.raw(node, "disabled").unwrap_or_default();
        let src = src.trim();
        let off = match src.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            _ if src.is_empty() => Expr::Bool(true),
            bound => self.expr_src(node, "disabled", bound.unwrap_or(src), VarType::Bool)?,
        };
        Ok(off.fold().unwrap_or(off))
    }

    /// `:disabled="saving"`: `action`, doing nothing while that holds;
    /// `None` when it always does.
    pub(super) fn unless_disabled(
        &self,
        node: XNode,
        action: Option<Action>,
    ) -> Result<Option<Action>, Error> {
        if !self.has(node, "disabled") {
            return Ok(action);
        }
        let off = self.disabled(node)?;
        let Some(mut a) = action else {
            return Ok(None);
        };
        match off {
            Expr::Bool(true) => return Ok(None),
            Expr::Bool(false) => return Ok(Some(a)),
            _ => {}
        }
        a.steps.insert(0, Step::StopIf(off));
        a.row = self.per_row(&a.steps);
        a.list = a.list.or(self.alias.as_ref().map(|a| a.list));
        // Its own handler: the same call elsewhere isn't disabled.
        a.id = self.handler_id();
        Ok(Some(a))
    }

    /// The node's handler for `key`: parsed at its use site if it fell
    /// through from one, else here.
    pub(super) fn event(&self, node: XNode, key: &str, src: &str) -> Result<Action, Error> {
        let given = self
            .attrs(node)
            .into_iter()
            .rev()
            .find(|a| a.name == key)
            .and_then(|a| a.action);
        match given {
            Some(a) => self.after_own(node, key, a),
            None => self.action(node, key, src),
        }
    }

    /// As in Vue, a handler from the use site doesn't replace the one the
    /// component's root has for the same event: it runs after it.
    pub(super) fn after_own(&self, node: XNode, key: &str, given: Action) -> Result<Action, Error> {
        let mut attrs = node.attributes();
        let Some(own) = attrs.find(|a| decode(a.name()) == key) else {
            return Ok(given);
        };
        let mut a = self.action(node, key, &self.sub(own.value()))?;
        a.id = self.handler_id();
        a.list = a.list.or(given.list);
        a.row |= given.row;
        a.steps.extend(given.steps);
        Ok(a)
    }

    /// `count += 1`, `on = !on`, `draft = ''`: changes a store field.
    pub(super) fn set(
        &self,
        node: XNode,
        key: &str,
        lhs: &str,
        op: &str,
        rhs: &str,
    ) -> Result<Step, Error> {
        let scope = Scope { cx: self };
        let var = match scope.path(lhs.trim()) {
            Ok((Sym::Var(v), _)) => v,
            Ok((Sym::Getter(_), _)) => {
                return Err(self.err(
                    node,
                    format!(
                    "{key}: '{lhs}' is a getter, worked out from other fields; set those instead"
                ),
                ))
            }
            Ok(_) => {
                return Err(self.err(
                    node,
                    format!("{key}: only a store's own field can be set, not '{lhs}'"),
                ))
            }
            Err(m) => return Err(self.err(node, format!("{key}: {m}"))),
        };
        let v = &self.vars[var];
        let (value, ty) = self.parse_expr(node, key, rhs)?;
        if ty != v.ty {
            return Err(self.err(
                node,
                format!(
                    "{key}: '{lhs}' is a {} but '{}' is a {}",
                    v.ty.name(),
                    rhs.trim(),
                    ty.name()
                ),
            ));
        }
        match (v.ty, op) {
            (_, "=") => {}
            (VarType::F32, "+=" | "-=" | "*=" | "/=") => {}
            (VarType::String, "+=") => {}
            _ => {
                return Err(self.err(
                    node,
                    format!("{key}: {op} doesn't work on a {}", v.ty.name()),
                ))
            }
        }
        if v.ty == VarType::String && !v.editable && !(op == "=" && value.fold().is_some()) {
            return Err(self.err(node, format!("{key}: '{lhs}' is a &str in Rust, so it can only be set to fixed text like '...'; make it a String to set it to anything")));
        }
        Ok(Step::Set {
            var,
            op: op.to_string(),
            value,
        })
    }

    /// `store.method`, `store.method(i)` or `store.method(i, value, ...)`:
    /// the call, after the steps that work out its values.
    fn call(&self, node: XNode, key: &str, a: &str) -> Result<(Vec<Step>, Call), Error> {
        let a = self.local(a.trim());
        let a = a.as_str();
        let (path, args) = match a.split_once('(') {
            Some((p, rest)) => match rest.strip_suffix(')') {
                Some(args) => (p.trim(), Some(args.trim())),
                None => return Err(self.err(node, format!("{key}: missing ')' in '{a}'"))),
            },
            None => (a, None),
        };
        let Some((store, name)) = path.split_once('.') else {
            let eg = self.stores.first().map_or("notes", |s| s.name.as_str());
            return Err(self.err(
                node,
                format!("{key} calls a store's method: write {key}=\"{eg}.{path}\""),
            ));
        };
        let Some(s) = self.stores.iter().position(|x| x.name == store) else {
            let names: Vec<&str> = self.stores.iter().map(|s| s.name.as_str()).collect();
            return Err(self.err(
                node,
                format!(
                    "{key}: no store '{store}'; the stores are: {}",
                    names.join(", ")
                ),
            ));
        };
        let ty = &self.stores[s].ty;
        let actions = || {
            let mut v: Vec<&str> = self.methods[s]
                .iter()
                .filter(|m| m.public && m.mutable == Some(true))
                .map(|m| m.name.as_str())
                .collect();
            v.sort();
            if v.is_empty() {
                format!(
                    "{ty} has no actions yet: add pub fn {name}(&mut self) {{ ... }} to impl {ty}"
                )
            } else {
                format!("its actions are: {}", v.join(", "))
            }
        };
        let Some(m) = self.methods[s].iter().find(|m| m.name == name) else {
            return Err(self.err(
                node,
                format!("{key}: {ty} has no method '{name}'; {}", actions()),
            ));
        };
        if !m.public {
            return Err(self.err(node, format!("{key}: {ty}::{name} is private; make it pub")));
        }
        if m.mutable != Some(true) {
            return Err(self.err(
                node,
                format!("{key}: {ty}::{name} must take &mut self to be an action"),
            ));
        }
        // `false` from a key's handler: it had no use for the key.
        let answers = key.starts_with("@keydown") && m.ret == Some(RustTy::Bool);
        if m.ret.is_some() && !m.fallible && !answers {
            return Err(self.err(node, format!("{key}: {ty}::{name} is an action, so it returns nothing, or a Result whose errors go to on_error")));
        }
        // In the handler of an event with a value, the last argument can be
        // that value; as in Vue, a method written alone gets it too.
        let (mut m_args, mut args, mut event) = (m.args.as_slice(), args, None);
        let mut steps = Vec::new();
        let mut values = Vec::new();
        let last = args.map(|a| a.rsplit(',').next().unwrap_or("").trim());
        let payload = self.payload.get();
        let fits =
            |p: Payload| matches!(m_args, [t] if var_type(t).is_some_and(|(t, _)| t == p.ty));
        match payload {
            None if last == Some("$event") => {
                return Err(self.err(
                    node,
                    format!("{key} carries no value, so there is no $event"),
                ))
            }
            Some(p)
                if last == Some("$event")
                    || (args.is_none()
                        && m_args.len() == 1
                        && (self.alias.is_none() || fits(p))) =>
            {
                let Some((t, rest)) = m_args.split_last() else {
                    return Err(self.err(node, format!("{key}: {ty}::{name} takes no arguments")));
                };
                if !var_type(t).is_some_and(|(t, _)| t == p.ty) {
                    return Err(self.err(
                        node,
                        format!(
                            "{key} carries a {}, but the last argument of {ty}::{name} is not one",
                            p.ty.name()
                        ),
                    ));
                }
                m_args = rest;
                event = Some((p.n, p.ty));
                args = args.and_then(|a| a.rsplit_once(',')).map(|(a, _)| a.trim());
            }
            _ => {}
        }
        // Whatever comes after the indexes is worked out just before the call.
        if let Some(given) = args.filter(|a| !a.is_empty()) {
            let given: Vec<&str> = split_top(given, ',').into_iter().map(str::trim).collect();
            let name_of = |a: &Option<Alias>| a.as_ref().and_then(|a| a.index.clone());
            let of_store =
                |a: &Option<Alias>| a.as_ref().is_some_and(|a| self.lists[a.list].store == s);
            let first = match &self.outer {
                Some(_) => &self.outer,
                None => &self.alias,
            };
            let is = |k: usize, a: &Option<Alias>| {
                name_of(a).is_some_and(|n| given.get(k) == Some(&n.as_str()))
                    && matches!(m_args.get(k), Some(RustTy::Num { .. }))
            };
            let indexes = match (is(0, first) && of_store(first), &self.outer) {
                (false, _) => 0,
                (true, Some(_)) if is(1, &self.alias) => 2,
                (true, _) => 1,
            };
            // Without the index's name in `v-for`, the message below says it.
            let plain = given.len() == m_args.len() && m_args.iter().all(|t| var_type(t).is_some());
            // Only indexes, of a list of this store: they must be the right
            // ones, in order, which is checked below.
            let named = |g: &&str| {
                [&self.alias, &self.outer]
                    .iter()
                    .any(|a| name_of(a).as_deref() == Some(*g))
            };
            let only_indexes = given.iter().all(named) && of_store(first);
            if plain && indexes < given.len() && !only_indexes {
                for (src, t) in given[indexes..].iter().zip(&m_args[indexes..]) {
                    let (want, _) = var_type(t).expect("checked");
                    let e = self.expr_src(node, key, src, want)?;
                    let n = self.handlers.get() + 1;
                    self.handlers.set(n);
                    steps.push(Step::Let(n, want, e));
                    values.push((n, want));
                }
                m_args = &m_args[..indexes];
                args = args.map(|a| match indexes {
                    0 => "",
                    _ => {
                        let used: usize = split_top(a, ',')[..indexes]
                            .iter()
                            .map(|x| x.len() + 1)
                            .sum();
                        a[..used - 1].trim()
                    }
                });
            }
        }
        // How the value is written after the indexes, for messages.
        let tail = if event.is_some() { ", $event" } else { "" };
        let n_args = match m_args {
            [] => 0,
            [RustTy::Num { .. }] => 1,
            [RustTy::Num { .. }, RustTy::Num { .. }] => 2,
            _ => {
                return Err(self.err(
                    node,
                    format!(
                        "{key}: write what {ty}::{name} takes, like {store}.{name}({}); it can take numbers, bools, text and colors",
                        vec!["..."; m_args.len()].join(", ")
                    ),
                ))
            }
        };
        if n_args > 0 && self.alias.is_none() {
            return Err(self.err(
                node,
                format!(
                    "{key}: {ty}::{name} takes a value: write {store}.{name}(...), or use it inside v-for to give it the item's index"
                ),
            ));
        }
        let inner = self.alias.clone();
        let outer = self.outer.clone();
        let idx = |a: &Option<Alias>| {
            a.as_ref()
                .and_then(|a| a.index.clone())
                .unwrap_or_else(|| "i".into())
        };
        let want = match (n_args, &outer) {
            (0, _) => String::new(),
            (1, None) => idx(&inner),
            (1, Some(_)) => idx(&outer),
            (_, Some(_)) => format!("{}, {}", idx(&outer), idx(&inner)),
            (_, None) => {
                return Err(self.err(
                    node,
                    format!("{key}: {ty}::{name} takes two indexes, for a v-for inside another; here there is one list"),
                ))
            }
        };
        if n_args == 2 || (outer.is_some() && n_args > 0) {
            let unnamed = |a: &Option<Alias>| a.as_ref().is_some_and(|a| a.index.is_none());
            if unnamed(&outer) || (n_args == 2 && unnamed(&inner)) {
                return Err(self.err(node, format!("{key}: {ty}::{name} takes {}; name the index in v-for, like v-for=\"(g, gi) in ...\"", if n_args == 2 { "the outer and inner indexes" } else { "the outer row's index" })));
            }
            // The names must be written out, so which index goes where is clear.
            let given = args
                .unwrap_or("")
                .split(',')
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(", ");
            if given != want {
                return Err(self.err(node, format!("{key}: write {store}.{name}({want}{tail}); name the indexes in both v-for, like v-for=\"(g, gi) in ...\" and v-for=\"(t, ti) in g.tasks\"")));
            }
        } else if let Some(args) = args.or(event.map(|_| "")) {
            match (args, n_args) {
                ("", 0) => {}
                (x, 1) if x == want => {}
                ("", _) => return Err(self.err(node, format!("{key}: {ty}::{name} takes the item index: {store}.{name}({want}{tail})"))),
                (_, 0) => return Err(self.err(node, format!("{key}: {ty}::{name} takes no arguments"))),
                (_, _) => return Err(self.err(node, format!("{key}: {ty}::{name} takes one value; write v-for=\"(item, i) in ...\" and {store}.{name}(i{tail})"))),
            }
        }
        // The list the (first) index is of: the outer one when nested.
        let first = if outer.is_some() { &outer } else { &inner };
        let index = match (first, n_args) {
            (_, 0) => None,
            (Some(a), _) if self.lists[a.list].store == s => Some(self.lists[a.list].name.clone()),
            (Some(a), _) => {
                let l = &self.lists[a.list];
                return Err(self.err(
                    node,
                    format!(
                        "{key}: the index is of {}.{}, so the action must be on the {} store",
                        self.stores[l.store].name, l.name, self.stores[l.store].name
                    ),
                ));
            }
            (None, _) => None,
        };
        let nested = match (&inner, n_args) {
            (Some(a), 2) => Some(self.lists[a.list].name.clone()),
            _ => None,
        };
        let on_error = self.methods[s].iter().any(|m| {
            m.name == "on_error" && m.public && m.mutable == Some(true) && m.args.len() == 1
        });
        // A component's state in a list row: the row's own copy.
        let row = self.stores[s].rows.map(|(l, _)| self.row_code(l));
        values.extend(event);
        Ok((
            steps,
            Call {
                store: match &row {
                    Some(r) => format!("{store}[{r}]"),
                    None => store.to_string(),
                },
                name: name.to_string(),
                index,
                nested,
                outer: outer.is_some() && n_args == 1,
                values,
                row: row.is_some(),
                answers,
                fallible: m.fallible,
                on_error,
            },
        ))
    }

    /// In an action here, the slot of list `l`'s row being clicked: `i`, or
    /// in a nested list `i0` (the outer row) and `i`.
    pub(super) fn row_code(&self, l: usize) -> String {
        match (&self.alias, &self.outer) {
            (Some(a), _) if a.list == l => match self.lists[l].parent {
                None => "i".into(),
                Some(_) => format!("(i0 * {} + i)", self.lists[l].max),
            },
            _ => "i0".into(),
        }
    }
}
