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
        if ["UiState", "RuiPrev"].contains(&st.name.as_str()) {
            return fail(format!("{} is a name rui uses; rename the struct", st.name));
        }
        Ok(())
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
        if !valid_name(&name) || RESERVED.contains(&name.as_str()) {
            return fail(format!("store name '{name}' can't be used; rename the struct or add #[rui(name = \"...\")]"));
        }
        if self.stores.iter().any(|s| s.name == name) {
            return fail(format!("two stores are named '{name}'"));
        }
        let s = self.stores.len();
        let key = rows.and_then(|_| {
            let of = |a: &Option<Alias>| a.as_ref().and_then(|a| a.key.clone());
            let key = RowKey {
                outer: of(&self.outer),
                own: of(&self.alias),
            };
            (key.outer.is_some() || key.own.is_some()).then_some(key)
        });
        let on_error = st.methods.iter().any(|m| {
            m.name == "on_error" && m.public && m.mutable == Some(true) && m.args.len() == 1
        });
        // `init` and `on_background`: run by rui, if the store has them.
        let hook = |wanted: &str| {
            let mut all = st.methods.iter();
            let m = all.find(|m| {
                m.name == wanted && m.public && m.mutable == Some(true) && m.args.is_empty()
            })?;
            Some(Call {
                answers: false,
                store: name.clone(),
                name: wanted.into(),
                index: None,
                nested: None,
                values: Vec::new(),
                outer: false,
                row: false,
                fallible: m.fallible,
                on_error,
            })
        };
        self.stores.push(Store {
            name: name.clone(),
            ty: st.name.clone(),
            whole: false,
            init: hook("init"),
            refresh: hook("rui_refresh"),
            background: hook("on_background"),
            rows,
            key,
        });
        self.methods.push(st.methods.clone());
        for f in st.fields.iter().filter(|f| f.public) {
            if let RustTy::List(item) = &f.ty {
                let members = match self.structs.iter().find(|x| x.name == *item) {
                    Some(it) => item_members(it),
                    None => Vec::new(),
                };
                let max = f.max.unwrap_or(100);
                if !(1..=MAX_LIST).contains(&max) {
                    return fail(format!("max for '{}' must be 1 to {MAX_LIST}", f.name));
                }
                let subs = match self.structs.iter().find(|x| x.name == *item) {
                    Some(it) => item_lists(it),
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
                                deps.push(Dep::Whole(s));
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
        let Some(s) = self.own_store() else {
            return src.to_string();
        };
        let st = &self.stores[s].name;
        let mut members: HashMap<String, Prop> = HashMap::new();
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
            .chain(self.methods[s].iter().map(|m| m.name.clone()));
        for n in names {
            members.insert(n.clone(), Prop::bound(format!("{st}.{n}")));
        }
        subst_words(src, &members, true, None)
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
        let member = self.vars.iter().any(|v| v.store == s && v.name == head)
            || self.lists.iter().any(|l| l.store == s && l.name == head)
            || self.methods[s].iter().any(|m| m.name == head);
        if member {
            format!("{}.{}", st.name, path.trim())
        } else {
            path.to_string()
        }
    }
}

/// What `v-for` items offer: `pub` fields and `pub fn x(&self) -> T`.
/// An item's `pub` `Vec` fields: name, item type and max.
pub(super) fn item_lists(it: &rust::Struct) -> Vec<(String, String, Option<usize>)> {
    it.fields
        .iter()
        .filter(|f| f.public)
        .filter_map(|f| match &f.ty {
            RustTy::List(t) => Some((f.name.clone(), t.clone(), f.max)),
            _ => None,
        })
        .collect()
}

pub(super) fn item_members(it: &rust::Struct) -> Vec<Member> {
    let mut out = Vec::new();
    for f in it.fields.iter().filter(|f| f.public) {
        if let Some((ty, access)) = var_type(&f.ty) {
            out.push(Member {
                name: f.name.clone(),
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
                if !out.iter().any(|x| x.name == m.name) {
                    out.push(Member {
                        name: m.name.clone(),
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
