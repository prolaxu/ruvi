//! Event handlers: `@click="store.save"`, `n += 1`, `$emit(...)`, and the
//! indexes an action takes inside `v-for`.

use super::*;

/// `item['done']`, where a prop names the field, as `item.done`.
fn field_named(src: &str) -> String {
    let named = src.strip_suffix(']').and_then(|s| s.split_once('['));
    let Some((item, name)) = named else {
        return src.to_string();
    };
    let name = name.trim_matches(['(', ')', '\'', ' ']);
    format!("{item}.{name}")
}

impl<'a, 'input> Ctx<'a, 'input> {
    /// `@click="store.action"`: a `pub fn action(&mut self)` of a store, or
    /// inside `v-for`, one that takes the item's index: `store.open(i)`.
    pub(super) fn action(&self, node: XNode, key: &str, src: &str) -> Result<Action, Error> {
        self.told.set(Told::by(key));
        // The files, which don't fit in a `ruvi::Notice`.
        let files = (key == "@drop-files").then(|| {
            let ty = ValTy::Is(VarType::String);
            self.payload.replace(vec![Payload { n: DROPPED, ty }])
        });
        let r = self.action_steps(node, key, src);
        if let Some(around) = files {
            self.payload.replace(around);
        }
        self.told.set(None);
        r
    }

    pub(super) fn action_steps(&self, node: XNode, key: &str, src: &str) -> Result<Action, Error> {
        let mut steps = Vec::new();
        let (mut any_emit, mut emitted_list) = (false, None);
        // Whether a statement has no condition, and else whether one holds.
        let (mut always, mut any) = (false, None);
        for stmt in split_top(src, ';') {
            let stmt = stmt.trim();
            if stmt.is_empty() {
                continue;
            }
            let (cond, stmt) = guarded(stmt);
            let start = steps.len();
            if let Some(cond) = cond {
                let e = self.expr_src(node, key, cond, VarType::Bool)?;
                steps.push(Step::When(e.fold().unwrap_or(e), 0));
            }
            any_emit |= cond.is_some();
            if let Some((ev, values)) = emitted(stmt) {
                if ev == "change" && values.is_empty() && self.edits_text() {
                    let given = self.given("@change");
                    if let Some(a) = given {
                        emitted_list = emitted_list.or(a.list);
                        steps.extend(a.steps.iter().cloned());
                    }
                } else if let Some(h) = self.emit(node, key, ev, &values, &mut steps)? {
                    emitted_list = emitted_list.or(h.action.list);
                    steps.extend(h.action.steps.iter().cloned());
                }
                any_emit = true;
            } else if let Some((lhs, op, rhs)) = assignment(stmt) {
                let list = self.set(node, key, lhs, &op, &rhs, &mut steps)?;
                emitted_list = emitted_list.or(list);
                any_emit = true;
            } else {
                let (values, call) = self.call(node, key, stmt)?;
                steps.extend(values);
                steps.push(Step::Call(call));
            }
            // What it does only under its condition, now that it is known how
            // much that is.
            let len = steps.len();
            match steps.get_mut(start).filter(|_| cond.is_some()) {
                None => always = true,
                Some(Step::When(Expr::Bool(false), _)) => steps.truncate(start),
                Some(Step::When(Expr::Bool(true), _)) => {
                    steps.remove(start);
                    always = true;
                }
                Some(Step::When(e, n)) => {
                    *n = len - start - 1;
                    any = Some(match any.take() {
                        Some(a) => Expr::Bin(expr::BinOp::Or, Box::new(a), Box::new(e.clone())),
                        None => e.clone(),
                    });
                    if len == start + 1 {
                        steps.pop(); // nothing to do in it
                    }
                }
                _ => {}
            }
        }
        if steps.is_empty() && !any_emit {
            return Err(self.err(node, format!("{key} is empty")));
        }
        // A key that no condition is there for goes on to what is around, and
        // so does the wheel.
        if (key.starts_with("@keydown") || key == "@wheel") && !always {
            let none = any.map_or(Expr::Bool(true), not);
            steps.insert(0, Step::PassIf(none.simplify()));
        }
        // Inside an auto-close overlay (a menu): the click also closes it.
        if key == "@click" {
            let last = self.closing.iter().rposition(|c| c.inside.is_some());
            for c in self.closing[..last.map_or(0, |k| k + 1)].iter().rev() {
                let Some(close) = &c.inside else { break };
                steps.extend(close.steps.iter().cloned());
                if !c.submenu {
                    break;
                }
            }
        }
        let id = match steps.as_slice() {
            // In a nested list the row number counts all the rows, so the
            // same call elsewhere needs a handler of its own. So does one in
            // a text box, which keeps the keyboard.
            [Step::Call(c)] if self.outer.is_empty() && self.cur_input.is_none() => c.path(),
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

    /// Whether the component being expanded is a text box: `@change` is an
    /// event of its root, which `$emit('change')` runs too, when a button in
    /// it changed the text.
    fn edits_text(&self) -> bool {
        let Some(f) = self.frames.last() else {
            return false;
        };
        let own = !f.emits.iter().any(|e| e.name == "change");
        let mut attrs = f.root.attributes();
        own && attrs.any(|a| decode(a.name()).starts_with("v-model"))
    }

    /// The use site's handler for an event of the component's root.
    fn given(&self, key: &str) -> Option<&Action> {
        let given = self.frames.last()?.fallthrough.iter().rev();
        given
            .filter(|a| a.name == key)
            .find_map(|a| a.action.as_ref())
    }

    /// `$emit('picked', value)`: the use site's handler if it gave one, with
    /// the values it reads, checked against the component's declaration,
    /// worked out in `steps`.
    fn emit(
        &self,
        node: XNode,
        key: &str,
        ev: &str,
        given: &[&str],
        steps: &mut Vec<Step>,
    ) -> Result<Option<&Handler>, Error> {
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
        let want: Vec<ValTy> = event
            .values
            .iter()
            .filter_map(|t| self.val_type(t))
            .collect();
        if given.len() != want.len() {
            let carries = || {
                let each: Vec<String> = want.iter().map(|t| format!("a {}", t.name())).collect();
                each.join(" and ")
            };
            let message = match (want.len(), given.len()) {
                (0, _) => format!("{key}: '{ev}' carries no value; declare its type in #[derive(ruvi::Emits)], like Picked(i32)"),
                (1, _) => format!("{key}: '{ev}' carries {}: write $emit('{ev}', value)", carries()),
                (n, _) => format!("{key}: '{ev}' carries {}: write $emit('{ev}', {})", carries(), vec!["value"; n].join(", ")),
            };
            return Err(self.err(node, message));
        }
        let handler = frame.events.get(ev);
        for (k, (src, ty)) in given.iter().zip(&want).enumerate() {
            let n = handler.map_or(0, |h| h.values[k].n);
            let step = self.value(node, key, src, ty, n)?;
            if handler.is_some_and(|h| h.action.steps.iter().any(|s| s.uses_payload(n))) {
                steps.push(step);
            }
        }
        Ok(handler)
    }

    /// What a value of this type is when an event carries it or a method
    /// takes it. `None`: neither can.
    pub(super) fn val_type(&self, t: &RustTy) -> Option<ValTy> {
        let known = |n: &String| self.structs.iter().any(|s| s.name == *n);
        match t {
            RustTy::Named(n) if known(n) => Some(ValTy::Item(n.clone())),
            RustTy::Ref(n) if known(n) => Some(ValTy::ItemRef(n.clone())),
            t => var_type(t).map(|(t, _)| ValTy::Is(t)),
        }
    }

    /// The step that works out `src` as value `n`, which must be a `want`.
    fn value(
        &self,
        node: XNode,
        key: &str,
        src: &str,
        want: &ValTy,
        n: usize,
    ) -> Result<Step, Error> {
        let name = match want {
            ValTy::Is(ty) => return Ok(Step::Let(n, *ty, self.expr_src(node, key, src, *ty)?)),
            ValTy::Item(name) | ValTy::ItemRef(name) => name,
            ValTy::List(_) | ValTy::Code(_) => unreachable!("only a v-watch has these"),
        };
        match self.item_value(src) {
            Some((from, have)) if have == *name => Ok(Step::LetItem(n, from)),
            Some((_, have)) => Err(self.err(
                node,
                format!("{key}: '{src}' is a {have} but this needs a {name}"),
            )),
            None => Err(self.err(
                node,
                format!("{key}: this needs a {name}, the item of a v-for, not '{src}'"),
            )),
        }
    }

    /// A list item by its name in `v-for`, or as an event's value: where it
    /// is, and its struct.
    pub(super) fn item_value(&self, src: &str) -> Option<(ItemFrom, String)> {
        let src = src.trim();
        let src = src
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or(src);
        if let Some(axis) = src.strip_prefix("$event") {
            let payload = self.payload.borrow();
            let (p, _, field) = self.event_part(&payload, axis).ok()?;
            return match &p.ty {
                ValTy::Item(name) if field.is_empty() => {
                    Some((ItemFrom::Payload(p.n), name.clone()))
                }
                _ => None,
            };
        }
        let (a, RowName::Item) = self.row_named(src)? else {
            return None;
        };
        Some((ItemFrom::Row(a.list), self.lists[a.list].item.clone()))
    }

    /// Whether a step uses component state that has a copy per row.
    pub(super) fn per_row(&self, steps: &[Step]) -> bool {
        let per_row = |s: usize| self.stores[s].rows.is_some();
        steps.iter().any(|st| {
            let mut any = match st {
                Step::Call(c) => c.row.is_some(),
                Step::Set { target, .. } => match target.sym {
                    Sym::Var(v) => per_row(self.vars[v].store),
                    _ => false,
                },
                _ => false,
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
        self.condition(node, "disabled")
    }

    /// An attribute that is there, true or false, or follows state:
    /// `Expr::Bool` if no state changes it.
    pub(super) fn condition(&self, node: XNode, key: &str) -> Result<Expr, Error> {
        let src = self.raw(node, key).unwrap_or_default();
        let src = src.trim();
        let on = match src.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            _ if src.is_empty() => Expr::Bool(true),
            bound => self.expr_src(node, key, bound.unwrap_or(src), VarType::Bool)?,
        };
        Ok(on.fold().unwrap_or(on))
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
        // A key goes on only when neither has a use for it.
        let pass = |a: &mut Action| match a.steps.first() {
            Some(Step::PassIf(e)) => {
                let e = e.clone();
                a.steps.remove(0);
                Some(e)
            }
            _ => None,
        };
        let mut given = given;
        let both = pass(&mut a).zip(pass(&mut given));
        a.steps.extend(given.steps);
        if let Some((own, given)) = both {
            a.steps.insert(0, Step::PassIf(and(own, given)));
        }
        Ok(a)
    }

    /// What setting `src` changes, and the expression that reads it: a
    /// store's field, a field of a `v-for` item, or whatever the use site
    /// bound to a prop.
    pub(super) fn writer(
        &self,
        node: XNode,
        key: &str,
        src: &str,
    ) -> Result<(Writer, String), Error> {
        if let Some((frame, name)) = marked(src) {
            let f = self.frames.get(frame);
            let Some((f, p)) = f.and_then(|f| Some((f, f.props.get(name)?))) else {
                return Err(self.err(node, format!("{key}: '{name}' can't be set here")));
            };
            return match &p.writer {
                Some(w) => Ok((w.clone(), p.expr.clone())),
                None => Err(self.cant_set(f, name, p)),
            };
        }
        let path = self.local(src.trim());
        let writer = Writer {
            target: Some(self.target(node, key, &path)?),
            ..Writer::default()
        };
        Ok((writer, path))
    }

    /// Why a component can't change its prop `name`: as in Vue, what the use
    /// site only gives it is the use site's.
    fn cant_set(&self, f: &Frame<'a, 'input>, name: &str, p: &Prop) -> Error {
        let tag = f.site.tag_name().name();
        let attr = name.replace('_', "-");
        let model = match name {
            "model" => "v-model".to_string(),
            _ => format!("v-model:{attr}"),
        };
        let given = match (&p.text, p.missing) {
            (_, Some(true)) => String::new(),
            (Some(_), _) => format!(", which {attr}=\"...\" only gives it"),
            (None, _) => format!(", which :{attr}=\"...\" only gives it"),
        };
        self.err(
            f.site,
            format!("<{tag}> changes its prop '{attr}'{given}; bind it with {model}=\"store.field\", or take the change with @update:{attr}=\"...\""),
        )
    }

    /// The field that `path` names, to be changed.
    pub(super) fn target(&self, node: XNode, key: &str, path: &str) -> Result<Target, Error> {
        let scope = Scope { cx: self };
        let path = &field_named(path);
        let (sym, ty) = scope
            .path(path)
            .map_err(|m| self.err(node, format!("{key}: {m}")))?;
        let getter = || {
            self.err(
                node,
                format!(
                    "{key}: '{path}' is a getter, worked out from other fields; set those instead"
                ),
            )
        };
        let (access, editable) = match &sym {
            Sym::Var(v) => (self.vars[*v].access, self.vars[*v].editable),
            Sym::Getter(_) => return Err(getter()),
            Sym::Item { call: true, field, .. } if !field.ends_with(".len") => {
                return Err(getter())
            }
            Sym::Item {
                list,
                field,
                access,
                call: false,
                ..
            } => {
                let l = &self.lists[*list];
                if l.computed {
                    return Err(self.err(
                        node,
                        format!("{key}: '{}' is computed, so a change to '{path}' would be lost; change the list it is worked out from", l.name),
                    ));
                }
                let mut all = l.members.iter();
                let m = all.find(|m| m.name == *field && !m.call);
                (*access, m.is_some_and(|m| m.editable))
            }
            _ => {
                return Err(self.err(
                    node,
                    format!("{key}: only a store's own field, or a field of a v-for item, can be set, not '{path}'"),
                ))
            }
        };
        Ok(Target {
            sym,
            ty,
            access,
            editable,
        })
    }

    /// `count += 1`, `on = !on`, `draft = ''`: changes a store field, in
    /// `steps`. The list whose row the use site's handlers need, if any.
    pub(super) fn set(
        &self,
        node: XNode,
        key: &str,
        lhs: &str,
        op: &str,
        rhs: &str,
        steps: &mut Vec<Step>,
    ) -> Result<Option<usize>, Error> {
        // An optional prop that this use doesn't give: nothing to change.
        let prop = marked(lhs).and_then(|(f, name)| self.frames.get(f)?.props.get(name));
        if prop.is_some_and(|p| p.missing == Some(true) && p.writer.is_none()) {
            self.parse_expr(node, key, rhs)?;
            return Ok(None);
        }
        let (w, read) = self.writer(node, key, lhs)?;
        let name = marked(lhs).map_or(lhs.trim(), |m| m.1);
        let (now, want) = self.parse_expr(node, key, &read)?;
        let (value, ty) = self.parse_expr(node, key, rhs)?;
        if ty != want {
            return Err(self.err(
                node,
                format!(
                    "{key}: '{name}' is a {} but '{}' is a {}",
                    want.name(),
                    rhs.trim(),
                    ty.name()
                ),
            ));
        }
        match (want, op) {
            (_, "=") => {}
            (VarType::F32, "+=" | "-=" | "*=" | "/=") => {}
            (VarType::String, "+=") => {}
            _ => {
                return Err(self.err(
                    node,
                    format!("{key}: {op} doesn't work on a {}", want.name()),
                ))
            }
        }
        let fixed = op == "=" && value.fold().is_some();
        let owned = w.target.as_ref().is_none_or(|t| t.editable);
        if want == VarType::String && !owned && !fixed {
            return Err(self.err(node, format!("{key}: '{name}' is a &str in Rust, so it can only be set to fixed text like '...'; make it a String to set it to anything")));
        }
        let value = match w.trim && want == VarType::String && op == "=" {
            true => Expr::Call(expr::Func::Trim, vec![value]),
            false => value,
        };
        // What it will be, for `@update:name`.
        let next = || {
            let op = match (op, want) {
                ("+=", VarType::String) => expr::BinOp::Concat,
                ("+=", _) => expr::BinOp::Add,
                ("-=", _) => expr::BinOp::Sub,
                ("*=", _) => expr::BinOp::Mul,
                ("/=", _) => expr::BinOp::Div,
                _ => return value.clone(),
            };
            Expr::Bin(op, Box::new(now.clone()), Box::new(value.clone()))
        };
        for h in &w.updates {
            let n = h.values[0].n;
            if h.action.steps.iter().any(|s| s.uses_payload(n)) {
                steps.push(Step::Let(n, want, next()));
            }
        }
        if let Some(target) = w.target {
            steps.push(Step::Set {
                target,
                op: op.to_string(),
                value: value.clone(),
            });
        }
        let mut list = None;
        for h in &w.updates {
            list = list.or(h.action.list);
            steps.extend(h.action.steps.iter().cloned());
        }
        Ok(list)
    }

    /// `v-watch="arrange(rows, fields(rows), sort_by)"`: an action that runs
    /// when something it reads has changed, before that is shown.
    pub(super) fn watch(&mut self, node: XNode) -> Result<(), Error> {
        if self.alias.is_some() {
            return Err(self.err(
                node,
                "this can't be in the rows of a v-for: its v-watch runs once, not for each",
            ));
        }
        let src = self.raw(node, "v-watch").unwrap_or_default();
        let a = self.action(node, "v-watch", &src)?;
        // What a slot shows a second time is watched already.
        if self.again == 0 {
            self.watches.push(a);
        }
        Ok(())
    }

    /// The call of method `m` of store `s` in a `v-watch`. Only there it can
    /// be given whole lists, and what reads the fields of their items.
    fn watcher(
        &self,
        node: XNode,
        s: usize,
        m: &rust::Method,
        args: &str,
    ) -> Result<(Vec<Step>, Call), Error> {
        let given: Vec<&str> = match args.trim() {
            "" => Vec::new(),
            args => split_top(args, ',').into_iter().map(str::trim).collect(),
        };
        let st = &self.stores[s];
        if given.len() != m.args.len() {
            return Err(self.err(
                node,
                format!(
                    "v-watch: {}::{} takes {} values, not {}",
                    st.ty,
                    m.name,
                    m.args.len(),
                    given.len()
                ),
            ));
        }
        let list = |src: &str| {
            let path = src.trim_start_matches(expr::ROW);
            let found = Scope { cx: self }.list(path);
            found.map_err(|m| self.err(node, format!("v-watch: {m}")))
        };
        let (mut steps, mut values) = (Vec::new(), Vec::new());
        for (src, want) in given.into_iter().zip(&m.args) {
            let fields = src
                .strip_prefix("fields(")
                .and_then(|r| r.strip_suffix(')'));
            if let Some(of) = fields {
                let (_, members) = list(of.trim())?;
                values.push((
                    0,
                    ValTy::Code(format!(
                        "|o, f| ::std::option::Option::Some(match f {{ {}_ => return ::std::option::Option::None }})",
                        expr::cells(&members, "")
                    )),
                ));
                continue;
            }
            // How many of its rows can be on screen without `virtual`.
            let slots = src.strip_prefix("slots(").and_then(|r| r.strip_suffix(')'));
            if let Some(of) = slots {
                let max = match list(of.trim())?.0 {
                    Sym::List(l) => self.lists[l].max,
                    _ => usize::MAX,
                };
                values.push((0, ValTy::Code(format!("{max}usize as _"))));
                continue;
            }
            if let RustTy::List(want) = want {
                // An optional prop that isn't given is put in as an empty text.
                if src.trim_matches(['(', ')', '\'']).is_empty() {
                    values.push((0, ValTy::Code("&[]".into())));
                    continue;
                }
                let (sym, _) = list(src)?;
                if let Sym::List(l) = sym {
                    if self.lists[l].store == s {
                        return Err(self.err(
                            node,
                            format!(
                                "v-watch: {}::{} has '{src}' already, as self.{}",
                                st.ty, m.name, self.lists[l].name
                            ),
                        ));
                    }
                    let have = &self.lists[l].item;
                    let columns = self.is_column(want) && self.is_column(have);
                    let known = want == "usize" || self.structs.iter().any(|x| x.name == *want);
                    if known && !columns && have != want {
                        return Err(self.err(
                            node,
                            format!("'{src}' is a list of {have}, but this needs a Vec<{want}>"),
                        ));
                    }
                }
                values.push((0, ValTy::List(Expr::Ref(sym))));
                continue;
            }
            let Some(want) = self.val_type(want) else {
                return Err(self.err(
                    node,
                    format!("v-watch: {}::{} can take numbers, bools, text, colors, lists as &[Item], fields(list) and slots(list)", st.ty, m.name),
                ));
            };
            let n = self.handlers.get() + 1;
            self.handlers.set(n);
            steps.push(self.value(node, "v-watch", src, &want, n)?);
            values.push((n, want));
        }
        Ok((
            steps,
            Call {
                store: st.name.clone(),
                name: m.name.clone(),
                index: Vec::new(),
                values,
                row: None,
                answers: false,
                fallible: false,
                on_error: false,
            },
        ))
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
        let Some((store, _)) = path.split_once('.') else {
            let eg = self.stores.first().map_or("notes", |s| s.name.as_str());
            return Err(self.err(
                node,
                format!("{key} calls a store's method: write {key}=\"{eg}.{path}\""),
            ));
        };
        let Some((s, name)) = self.split_store(path) else {
            let names: Vec<&str> = self.stores.iter().map(|s| s.name.as_str()).collect();
            return Err(self.err(
                node,
                format!(
                    "{key}: no store '{store}'; the stores are: {}",
                    names.join(", ")
                ),
            ));
        };
        let Store {
            ty, name: store, ..
        } = &self.stores[s];
        if name.is_empty() {
            return Err(self.err(
                node,
                format!("{key}: '{path}' is a store; call one of its methods, like {path}.<name>"),
            ));
        }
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
        if key == "v-watch" {
            return self.watcher(node, s, m, args.unwrap_or_default());
        }
        // In the handler of an event with a value, the last argument can be
        // that value; as in Vue, a method written alone gets it too.
        let (mut m_args, mut args) = (m.args.as_slice(), args);
        let mut event: Vec<(usize, ValTy)> = Vec::new();
        let mut steps = Vec::new();
        let mut values = Vec::new();
        let last = args.map(|a| a.rsplit(',').next().unwrap_or("").trim());
        let payload = self.payload.borrow();
        let fits = |t: &RustTy, p: &Payload| match (self.val_type(t), &p.ty) {
            (Some(ValTy::Item(a) | ValTy::ItemRef(a)), ValTy::Item(b)) => a == *b,
            (Some(ValTy::Is(a)), ValTy::Is(b)) => a == *b,
            _ => false,
        };
        let give = |t: &RustTy, p: &Payload| (p.n, self.val_type(t).expect("it fits"));
        match payload.as_slice() {
            // Of `@visible` it is a value like any other.
            [] if last == Some("$event")
                && !matches!(self.told.get(), Some(Told::Visible | Told::Held)) =>
            {
                return Err(self.err(
                    node,
                    format!("{key} carries no value, so there is no $event"),
                ))
            }
            [p] if last == Some("$event")
                || (args.is_none()
                    && m_args.len() == 1
                    && (self.alias.is_none() || fits(&m_args[0], p))) =>
            {
                let Some((t, rest)) = m_args.split_last() else {
                    return Err(self.err(node, format!("{key}: {ty}::{name} takes no arguments")));
                };
                if !fits(t, p) {
                    return Err(self.err(
                        node,
                        format!(
                            "{key} carries a {}, but the last argument of {ty}::{name} is not one",
                            p.ty.name()
                        ),
                    ));
                }
                m_args = rest;
                event.push(give(t, p));
                args = args.and_then(|a| a.rsplit_once(',')).map(|(a, _)| a.trim());
            }
            // Written alone, a method gets them all.
            [_, _, ..] if args.is_none() && m_args.len() == payload.len() => {
                if let Some(k) = (0..m_args.len()).find(|&k| !fits(&m_args[k], &payload[k])) {
                    return Err(self.err(
                        node,
                        format!(
                            "{key}: value {} it carries is a {}, but argument {0} of {ty}::{name} is not one",
                            k + 1,
                            payload[k].ty.name()
                        ),
                    ));
                }
                event.extend(m_args.iter().zip(payload.iter()).map(|(t, p)| give(t, p)));
                m_args = &[];
            }
            _ => {}
        }
        drop(payload);
        // The rows whose index it can take, outermost first: of this store's
        // lists. (Without any, those around are for the messages below.)
        let mut around: Vec<Alias> = self.rows_around().cloned().collect();
        around.reverse();
        let own = |a: &&Alias| self.lists[a.list].store == s;
        let has_own = around.iter().any(|a| own(&a));
        let of: Vec<Alias> = match has_own {
            true => around.iter().filter(own).cloned().collect(),
            false => around,
        };
        // The row whose index an argument is.
        let row = |g: &str| match self.row_named(g) {
            Some((a, RowName::Index)) => Some(a.id),
            _ => None,
        };
        // Whatever comes after the indexes is worked out just before the call.
        if let Some(given) = args.filter(|a| !a.is_empty()) {
            let given: Vec<&str> = split_top(given, ',').into_iter().map(str::trim).collect();
            let is = |k: usize| {
                given.get(k).and_then(|g| row(g)) == Some(of[k].id)
                    && matches!(m_args.get(k), Some(RustTy::Num { .. }))
            };
            let indexes = match has_own {
                true => (0..of.len()).take_while(|&k| is(k)).count(),
                false => 0,
            };
            // Without the index's name in `v-for`, the message below says it.
            let plain =
                given.len() == m_args.len() && m_args.iter().all(|t| self.val_type(t).is_some());
            // Only indexes, of a list of this store: they must be the right
            // ones, in order, which is checked below.
            let named = |g: &&str| row(g).is_some_and(|id| of.iter().any(|a| a.id == id));
            let only_indexes = has_own && given.iter().all(named);
            if plain && indexes < given.len() && !only_indexes {
                for (src, t) in given[indexes..].iter().zip(&m_args[indexes..]) {
                    let want = self.val_type(t).expect("checked");
                    let n = self.handlers.get() + 1;
                    self.handlers.set(n);
                    steps.push(self.value(node, key, src, &want, n)?);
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
        let tail = if event.is_empty() { "" } else { ", $event" };
        let numbers = m_args.iter().all(|a| matches!(a, RustTy::Num { .. }));
        let n_args = m_args.len();
        if !numbers || n_args > of.len().max(2) {
            return Err(self.err(
                node,
                format!(
                    "{key}: write what {ty}::{name} takes, like {store}.{name}({}); it can take numbers, bools, text, colors and list items",
                    vec!["..."; n_args].join(", ")
                ),
            ));
        }
        if n_args > 0 && self.alias.is_none() {
            return Err(self.err(
                node,
                format!(
                    "{key}: {ty}::{name} takes a value: write {store}.{name}(...), or use it inside v-for to give it the item's index"
                ),
            ));
        }
        if n_args > of.len() && n_args > 0 {
            return Err(self.err(
                node,
                format!("{key}: {ty}::{name} takes two indexes, for a v-for inside another; here there is one list"),
            ));
        }
        let nested = n_args > 1 || (n_args > 0 && of.len() > 1);
        let idx = |a: &Alias| a.index.clone().unwrap_or_else(|| "i".into());
        let want: Vec<String> = of[..n_args].iter().map(idx).collect();
        let want = want.join(", ");
        if nested {
            if of[..n_args].iter().any(|a| a.index.is_none()) {
                let what = match n_args {
                    1 => "the outer row's index".to_string(),
                    2 => "the outer and inner indexes".to_string(),
                    n => format!("the {n} indexes around it"),
                };
                return Err(self.err(node, format!("{key}: {ty}::{name} takes {what}; name the index in v-for, like v-for=\"(g, gi) in ...\"")));
            }
            // The names must be written out, so which index goes where is clear.
            let given: Vec<_> = args
                .unwrap_or("")
                .split(',')
                .map(|g| row(g.trim()))
                .collect();
            if given != of[..n_args].iter().map(|a| Some(a.id)).collect::<Vec<_>>() {
                return Err(self.err(node, format!("{key}: write {store}.{name}({want}{tail}); name the indexes in both v-for, like v-for=\"(g, gi) in ...\" and v-for=\"(t, ti) in g.tasks\"")));
            }
        } else if let Some(args) = args.or((!event.is_empty()).then_some("")) {
            match (args, n_args) {
                ("", 0) => {}
                (x, 1) if row(x) == Some(of[0].id) || x == want => {}
                ("", _) => return Err(self.err(node, format!("{key}: {ty}::{name} takes the item index: {store}.{name}({want}{tail})"))),
                (_, 0) => return Err(self.err(node, format!("{key}: {ty}::{name} takes no arguments"))),
                (_, _) => return Err(self.err(node, format!("{key}: {ty}::{name} takes one value; write v-for=\"(item, i) in ...\" and {store}.{name}(i{tail})"))),
            }
        }
        if let Some(a) = of.first().filter(|_| n_args > 0 && !has_own) {
            let l = &self.lists[a.list];
            return Err(self.err(
                node,
                format!(
                    "{key}: the index is of {}.{}, so the action must be on the {} store",
                    self.stores[l.store].name, l.name, self.stores[l.store].name
                ),
            ));
        }
        let index = of[..n_args].iter().map(|a| a.list).collect();
        let on_error = self.methods[s].iter().any(|m| {
            m.name == "on_error" && m.public && m.mutable == Some(true) && m.args.len() == 1
        });
        // A component's state in a list row: the row's own copy.
        let row = self.stores[s].rows.map(|(l, _)| l);
        values.extend(event);
        Ok((
            steps,
            Call {
                store: store.to_string(),
                name: name.to_string(),
                index,
                values,
                row,
                answers,
                fallible: m.fallible,
                on_error,
            },
        ))
    }
}

/// `open && page.close` -> the condition `open` and the statement.
pub(super) fn guarded(stmt: &str) -> (Option<&str>, &str) {
    if assignment(stmt).is_some() {
        return (None, stmt); // `on = a && b`
    }
    let (mut depth, mut quoted) = (0i32, false);
    let mut found = (None, stmt);
    for (i, c) in stmt.char_indices() {
        match c {
            '\'' => quoted = !quoted,
            _ if quoted => {}
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '&' | expr::AMP if depth == 0 => {
                let rest = &stmt[i + c.len_utf8()..];
                let Some(rest) = rest.strip_prefix(['&', expr::AMP]) else {
                    continue;
                };
                found = (Some(stmt[..i].trim()), rest.trim());
                if assignment(found.1).is_some() {
                    break; // the rest is what it is set to
                }
            }
            _ => {}
        }
    }
    found
}
