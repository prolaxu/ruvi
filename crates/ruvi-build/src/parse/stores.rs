//! Stores from `<rscript>` structs: their fields, lists, getters and actions,
//! and one copy per use (or per list row) of a component's own store.

use super::*;

impl<'a, 'input> Ctx<'a, 'input> {
    /// Makes the app's stores; a store in a component file is kept to be
    /// made once per use of the component.
    pub(super) fn stores_from(
        &mut self,
        structs: &[rust::Struct],
        local: &[(String, usize, usize, String)],
    ) -> Result<(), Error> {
        self.structs = structs.to_vec();
        for st in structs {
            let rust::Kind::Store(name) = &st.kind else {
                continue;
            };
            if self.is_part(st) {
                self.check_store(st)?;
                continue;
            }
            let owner = local
                .iter()
                .find(|(f, a, b, _)| *f == st.file && (*a..=*b).contains(&st.line))
                .map(|l| l.3.clone());
            if let Some(d) = owner {
                if let Some(prev) = self.local_stores.get(&d) {
                    return Err(Self::rust_err(
                        &st.file,
                        st.line,
                        format!(
                        "a component has one store, its own state; {} is already this component's. A store the app shares goes in its own file: <rscript src=\"stores/name.rs\" />",
                        prev.name
                    ),
                    ));
                }
                self.check_store(st)?;
                self.local_stores.insert(d, st.clone());
                continue;
            }
            self.instantiate(st, name.clone(), None)?;
        }
        Ok(())
    }

    pub(super) fn check_store(&self, st: &rust::Struct) -> Result<(), Error> {
        let fail = |m: String| Err(Self::rust_err(&st.file, st.line, m));
        if !st.public {
            return fail(format!("store {} must be pub", st.name));
        }
        if st.generic {
            return fail(format!("store {} can't be generic", st.name));
        }
        if ["UiState", "RuviPrev"].contains(&st.name.as_str()) {
            return fail(format!(
                "{} is a name ruvi uses; rename the struct",
                st.name
            ));
        }
        Ok(())
    }

    /// The struct a field of this type is, if it is one with fields that can
    /// be shown.
    fn part(&self, t: &RustTy) -> Option<&rust::Struct> {
        let RustTy::Named(n) = t else { return None };
        let mut all = self.structs.iter();
        all.find(|s| s.name == *n && matches!(s.kind, rust::Kind::Store(_) | rust::Kind::Item))
    }

    /// Whether store `st` is a field of another one: then it is that one's,
    /// not a store of its own.
    fn is_part(&self, st: &rust::Struct) -> bool {
        let of = |s: &rust::Struct| {
            let mut fields = s.fields.iter();
            matches!(s.kind, rust::Kind::Store(_) | rust::Kind::Item)
                && fields.any(|f| f.public && f.ty == RustTy::Named(st.name.clone()))
        };
        self.structs.iter().any(of)
    }

    /// The store that `path` starts with, and what follows: `app.player`, in
    /// `app.player.volume`, if `app` has such a store.
    pub(super) fn split_store<'p>(&self, path: &'p str) -> Option<(usize, &'p str)> {
        let rest = |s: &Store| match path.strip_prefix(s.name.as_str())? {
            "" => Some(""),
            more => more.strip_prefix('.'),
        };
        let all = self.stores.iter().enumerate();
        all.filter_map(|(k, s)| Some((k, rest(s)?)))
            .min_by_key(|(_, rest)| rest.len())
    }

    /// Adds a store named `name` of type `st`: a field of `UiState`, with
    /// its fields, lists and getters. Returns its index.
    pub(super) fn instantiate(
        &mut self,
        st: &rust::Struct,
        name: String,
        rows: Option<(usize, usize)>,
    ) -> Result<usize, Error> {
        let fail = |m: String| Err(Self::rust_err(&st.file, st.line, m));
        self.check_store(st)?;
        if name.split('.').any(|n| !valid_name(n)) || RESERVED.contains(&name.as_str()) {
            return fail(format!("store name '{name}' can't be used; rename the struct or add #[ruvi(name = \"...\")]"));
        }
        if self.stores.iter().any(|s| s.name == name) {
            return fail(format!("two stores are named '{name}'"));
        }
        let s = self.stores.len();
        let key = rows.and_then(|_| {
            let mut keys: Vec<_> = self.rows_around().map(|a| a.key.clone()).collect();
            keys.reverse();
            keys.iter().any(Option::is_some).then_some(RowKey(keys))
        });
        let on_error = st.methods.iter().any(|m| {
            m.name == "on_error" && m.public && m.mutable == Some(true) && m.args.len() == 1
        });
        // `init` and `on_background`: run by ruvi, if the store has them.
        let hook = |wanted: &str| {
            let mut all = st.methods.iter();
            let m = all.find(|m| {
                m.name == wanted && m.public && m.mutable == Some(true) && m.args.is_empty()
            })?;
            Some(Call {
                answers: false,
                store: name.clone(),
                name: wanted.into(),
                index: Vec::new(),
                values: Vec::new(),
                row: None,
                fallible: m.fallible,
                on_error,
            })
        };
        self.stores.push(Store {
            name: name.clone(),
            ty: st.name.clone(),
            whole: false,
            init: hook("init"),
            refresh: hook("ruvi_refresh"),
            background: hook("on_background"),
            rows,
            key,
        });
        self.methods.push(st.methods.clone());
        for f in st.fields.iter().filter(|f| f.public) {
            if let RustTy::List(item) = &f.ty {
                let members = match self.structs.iter().find(|x| x.name == *item) {
                    Some(it) => self.item_members(it),
                    None => Vec::new(),
                };
                // Every row has a cell for each column.
                let some = match item.ends_with("Column") && self.is_column(item) {
                    true => MAX_COLUMNS,
                    false => 100,
                };
                let max = f.max.unwrap_or(some);
                if !(1..=MAX_LIST).contains(&max) {
                    return fail(format!("max for '{}' must be 1 to {MAX_LIST}", f.name));
                }
                let subs = match self.structs.iter().find(|x| x.name == *item) {
                    Some(it) => self.item_lists(it),
                    None => Vec::new(),
                };
                self.lists.push(ListDef {
                    name: f.name.clone(),
                    item: item.clone(),
                    computed: f.computed,
                    max,
                    store: s,
                    members,
                    subs,
                    parent: None,
                    within: rows.map(|(l, _)| l),
                    same: None,
                    by: None,
                    twin: None,
                });
            } else if let Some((ty, access)) = var_type(&f.ty) {
                self.vars.push(Var {
                    name: f.name.clone(),
                    ty,
                    store: s,
                    access,
                    editable: f.ty == (RustTy::Text { owned: true }),
                });
            }
        }
        // The stores in it: `app.player` for a field `player` of `app`.
        for f in st.fields.iter().filter(|f| f.public) {
            let Some(part) = self.part(&f.ty).cloned() else {
                continue;
            };
            if name.matches('.').count() >= MAX_PARTS {
                return fail(format!(
                    "'{name}.{}': stores can be {MAX_PARTS} deep in each other at most",
                    f.name
                ));
            }
            let in_it = self.instantiate(&part, format!("{name}.{}", f.name), rows)?;
            // The state in a row moves as one.
            self.stores[in_it].key = None;
        }
        // Getters, with what they read: fields directly, or through other methods.
        let methods = &st.methods;
        for m in methods {
            let getter = m.public && m.mutable == Some(false) && m.args.is_empty();
            let Some((ty, access)) = m.ret.as_ref().and_then(var_type) else {
                continue;
            };
            if !getter || self.vars.iter().any(|v| v.store == s && v.name == m.name) {
                continue;
            }
            let mut deps: Vec<Dep> = Vec::new();
            let mut seen = HashSet::new();
            let mut todo = vec![m.name.clone()];
            while let Some(name) = todo.pop() {
                if !seen.insert(name.clone()) {
                    continue;
                }
                let Some(mm) = methods.iter().find(|x| x.name == name) else {
                    deps.push(Dep::Whole(s));
                    continue;
                };
                if mm.opaque {
                    deps.push(Dep::Whole(s));
                }
                for r in &mm.reads {
                    match r {
                        Read::Call(c) => todo.push(c.clone()),
                        Read::Field(f) => {
                            if let Some(v) =
                                self.vars.iter().position(|v| v.store == s && v.name == *f)
                            {
                                deps.push(Dep::Var(v));
                            } else if let Some(l) =
                                self.lists.iter().position(|l| l.store == s && l.name == *f)
                            {
                                deps.push(Dep::List(l));
                            } else {
                                // One in it: as a whole, but not all of this.
                                let name = format!("{}.{f}", self.stores[s].name);
                                let part = self.stores.iter().position(|x| x.name == name);
                                let whole = part.unwrap_or(s);
                                self.stores[whole].whole = true;
                                deps.push(Dep::Whole(whole));
                            }
                        }
                    }
                }
            }
            if deps.contains(&Dep::Whole(s)) {
                self.stores[s].whole = true;
            }
            deps.sort_by_key(|d| format!("{d:?}"));
            deps.dedup();
            self.getters.push(Getter {
                name: m.name.clone(),
                store: s,
                ty,
                access,
                deps,
            });
        }
        Ok(s)
    }

    /// Whether a list's items of this name are `ruvi::Column`s.
    pub(super) fn is_column(&self, item: &str) -> bool {
        let mut all = self.structs.iter();
        all.any(|s| s.name == item && s.file == rust::COLUMN)
    }

    /// The store that is the current component's own state.
    fn own_store(&self) -> Option<usize> {
        match self.frames.last() {
            Some(f) => f.local,
            None => self.root_local,
        }
    }

    /// An expression written in the current component, to be read in
    /// another (a prop, or an attribute falling through to a child's root):
    /// its own members get the instance's name in front (`!open` ->
    /// `!dropdown_1.open`), so they still mean this instance.
    pub(super) fn localize(&self, src: &str) -> String {
        let mut members: HashMap<String, Prop> = HashMap::new();
        if let Some(s) = self.own_store() {
            self.members(s, &mut members);
        }
        // And the names of its rows.
        let here = self.frame_id();
        for a in self.rows_around().filter(|a| a.frame == here) {
            let by = a.by.iter().map(|b| &b.item);
            for n in std::iter::once(&a.item).chain(&a.index).chain(by) {
                members.insert(n.clone(), Prop::bound(row_mark(a.id, n)));
            }
        }
        if members.is_empty() {
            return src.to_string();
        }
        subst_words(src, &members, true, None)
    }

    /// The members of store `s`, each with the store's name in front.
    pub(super) fn members(&self, s: usize, members: &mut HashMap<String, Prop>) {
        let st = &self.stores[s].name;
        let names = self
            .vars
            .iter()
            .filter(|v| v.store == s)
            .map(|v| v.name.clone())
            .chain(
                self.lists
                    .iter()
                    .filter(|l| l.store == s)
                    .map(|l| l.name.clone()),
            )
            .chain(self.methods[s].iter().map(|m| m.name.clone()))
            .chain(self.stores.iter().filter_map(|p| {
                let part = p.name.strip_prefix(st.as_str())?.strip_prefix('.')?;
                (!part.contains('.')).then(|| part.to_string())
            }));
        for n in names {
            members.insert(n.clone(), Prop::bound(format!("{st}.{n}")));
        }
    }

    /// Inside a component with its own state: `path` with the instance's
    /// name in front when it starts with one of its members (`on` ->
    /// `toggle_1.on`), as `this` works in Vue.
    pub(super) fn local(&self, path: &str) -> String {
        let Some(s) = self.own_store() else {
            return path.to_string();
        };
        let head = path.split(['.', '(']).next().unwrap_or("").trim();
        let st = &self.stores[s];
        let part = |p: &Store| {
            let rest = p.name.strip_prefix(st.name.as_str());
            rest.and_then(|r| r.strip_prefix('.')) == Some(head)
        };
        let member = self.vars.iter().any(|v| v.store == s && v.name == head)
            || self.stores.iter().any(part)
            || self.store_list(s, head).is_some()
            || self.methods[s].iter().any(|m| m.name == head);
        if member {
            format!("{}.{}", st.name, path.trim())
        } else {
            path.to_string()
        }
    }
}

impl Ctx<'_, '_> {
    /// Each struct that is a field of `it`, or of one of those, with the path
    /// to it: `author.`; `it` itself first.
    fn parts_of<'s>(&'s self, it: &'s rust::Struct) -> Vec<(String, &'s rust::Struct)> {
        let mut out = vec![(String::new(), it)];
        let mut next = 0;
        while let Some((path, it)) = out.get(next).cloned() {
            next += 1;
            if path.matches('.').count() < MAX_PARTS {
                let fields = it.fields.iter().filter(|f| f.public);
                out.extend(
                    fields.filter_map(|f| Some((format!("{path}{}.", f.name), self.part(&f.ty)?))),
                );
            }
        }
        out
    }

    /// An item's `pub` `Vec` fields: name, item type and max.
    pub(super) fn item_lists(&self, it: &rust::Struct) -> Vec<(String, String, Option<usize>)> {
        let mut out = Vec::new();
        for (path, it) in self.parts_of(it) {
            for f in it.fields.iter().filter(|f| f.public) {
                if let RustTy::List(t) = &f.ty {
                    out.push((format!("{path}{}", f.name), t.clone(), f.max));
                }
            }
        }
        out
    }

    /// What `v-for` items offer: `pub` fields and `pub fn x(&self) -> T`.
    pub(super) fn item_members(&self, it: &rust::Struct) -> Vec<Member> {
        let parts = self.parts_of(it).into_iter();
        parts
            .flat_map(|(path, it)| own_members(&path, it))
            .collect()
    }
}

/// What `it` offers itself, each after `path`.
fn own_members(path: &str, it: &rust::Struct) -> Vec<Member> {
    let mut out: Vec<Member> = Vec::new();
    for f in it.fields.iter().filter(|f| f.public) {
        if let Some((ty, access)) = var_type(&f.ty) {
            out.push(Member {
                name: format!("{path}{}", f.name),
                ty,
                access,
                call: false,
                editable: f.ty == (RustTy::Text { owned: true }),
            });
        }
    }
    for m in &it.methods {
        if m.public && m.mutable == Some(false) && m.args.is_empty() {
            if let Some((ty, access)) = m.ret.as_ref().and_then(var_type) {
                let name = format!("{path}{}", m.name);
                if !out.iter().any(|x| x.name == name) {
                    out.push(Member {
                        name,
                        ty,
                        access,
                        call: true,
                        editable: false,
                    });
                }
            }
        }
    }
    out
}
