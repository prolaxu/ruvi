//! `v-for`: a list's row template, its slots, virtual lists and lists in
//! another list's rows.

use super::*;

impl<'a, 'input> Ctx<'a, 'input> {
    /// `v-for="t in g.tasks"` inside `v-for="g in store.groups"`: the list
    /// for the outer item's `Vec` field, made the first time it is used.
    pub(super) fn nested_list(
        &mut self,
        node: XNode,
        outer: &Alias,
        path: &str,
    ) -> Result<usize, Error> {
        // A virtual list has as many rows as it shows, however long it is.
        let (rows, most) = match self.for_node.is_some_and(|n| self.has(n, "virtual")) {
            true => (VIRTUAL_SLOTS, MAX_CELLS),
            false => (self.lists[outer.list].max, MAX_NESTED),
        };
        let o = &self.lists[outer.list];
        let Some(field) = path.strip_prefix(&format!("{}.", outer.item)) else {
            return Err(self.err(
                node,
                format!(
                    "a v-for inside another repeats over a list of the outer item, like v-for=\"x in {}.{}\"",
                    outer.item,
                    o.subs.first().map_or("items", |x| x.0.as_str())
                ),
            ));
        };
        let Some((_, ty, max)) = o.subs.iter().find(|x| x.0 == field).cloned() else {
            let have: Vec<&str> = o.subs.iter().map(|x| x.0.as_str()).collect();
            return Err(self.err(
                node,
                format!(
                    "v-for: '{}' items have no pub Vec field '{field}'{}",
                    o.name,
                    if have.is_empty() {
                        String::new()
                    } else {
                        format!("; their lists are: {}", have.join(", "))
                    }
                ),
            ));
        };
        if rows * max.unwrap_or(100) > most {
            return Err(self.err(
                node,
                format!(
                    "{} rows of {} items each is too many slots ({}, at most {most}); lower one with #[rui(max = N)] on the Vec field",
                    rows,
                    max.unwrap_or(100),
                    rows * max.unwrap_or(100)
                ),
            ));
        }
        if let Some(k) = self
            .lists
            .iter()
            .position(|l| l.parent == Some(outer.list) && l.name == field)
        {
            return Ok(k);
        }
        let members = match self.structs.iter().find(|x| x.name == ty) {
            Some(it) => item_members(it),
            None => Vec::new(),
        };
        let store = self.lists[outer.list].store;
        self.lists.push(ListDef {
            name: field.to_string(),
            item: ty,
            computed: self.lists[outer.list].computed,
            max: max.unwrap_or(100),
            store,
            members,
            subs: Vec::new(),
            parent: Some(outer.list),
        });
        Ok(self.lists.len() - 1)
    }

    /// `:key="t.id"` on a `v-for` of `t`, as the code after the item: `.id`.
    /// `:key="i"` is as good as none.
    fn row_key(
        &self,
        node: XNode,
        item: &str,
        index: Option<&str>,
        list: usize,
    ) -> Result<Option<String>, Error> {
        let Some(key) = self.attrs(node).into_iter().find(|a| a.name == ":key") else {
            return match self.has(node, "key") {
                true => Err(self.err(node, format!("key is bound: :key=\"{item}.id\""))),
                false => Ok(None),
            };
        };
        let src = key.value.trim();
        if index == Some(src) {
            return Ok(None);
        }
        let l = &self.lists[list];
        let field = src.strip_prefix(item).and_then(|f| f.strip_prefix('.'));
        let found = field.and_then(|f| l.members.iter().find(|m| m.name == f));
        match found {
            Some(m) if m.ty != VarType::Color => Ok(Some(match m.call {
                true => format!(".{}()", m.name),
                false => format!(".{}", m.name),
            })),
            _ => {
                let ok = l.members.iter().filter(|m| m.ty != VarType::Color);
                let have: Vec<_> = ok.map(|m| format!("{item}.{}", m.name)).collect();
                Err(self.err(
                    node,
                    format!(
                        "key is what no other item has, like an id: one of {}, not '{src}'",
                        have.join(", ")
                    ),
                ))
            }
        }
    }

    /// An element with `v-for="(item, i) in store.list"`: the element itself
    /// is the template for each item, laid out like its siblings.
    pub(super) fn list_node(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
    ) -> Result<Node, Error> {
        if self.outer.is_some() {
            return Err(self.err(node, "v-for goes two deep at most: a list in a list's rows"));
        }
        let spec = self.raw(node, "v-for").unwrap_or_default();
        let bad = || {
            self.err(
                node,
                format!("v-for is written \"item in store.list\" or \"(item, i) in store.list\", not '{spec}'"),
            )
        };
        let (names, path) = spec
            .split_once(" in ")
            .or_else(|| spec.split_once(" of "))
            .ok_or_else(bad)?;
        let names = names.trim();
        let names = names
            .strip_prefix('(')
            .and_then(|n| n.strip_suffix(')'))
            .unwrap_or(names);
        let mut parts = names.split(',').map(str::trim);
        let item = parts
            .next()
            .filter(|s| !s.is_empty())
            .ok_or_else(bad)?
            .to_string();
        let index = parts.next().map(str::to_string);
        if parts.next().is_some() {
            return Err(bad());
        }
        for n in std::iter::once(&item).chain(index.as_ref()) {
            self.check_rust_name(node, n, "v-for name")?;
            if let Some(a) = &self.alias {
                if a.item == *n || a.index.as_deref() == Some(n.as_str()) {
                    return Err(self.err(
                        node,
                        format!("v-for name '{n}' is already the outer v-for's; pick another"),
                    ));
                }
            }
            if self.stores.iter().any(|s| s.name == *n) {
                return Err(self.err(
                    node,
                    format!("v-for name '{n}' hides the store of that name; pick another"),
                ));
            }
        }
        let list = if let Some(outer) = self.alias.clone() {
            self.nested_list(node, &outer, path.trim())?
        } else {
            let path = self.local(path.trim());
            let path = path.as_str();
            let (store, name) = path.split_once('.').ok_or_else(|| {
                self.err(
                    node,
                    format!("v-for repeats over a store's list: write store.{path}"),
                )
            })?;
            let Some(s) = self.stores.iter().position(|x| x.name == store) else {
                return Err(self.err(node, format!("v-for: no store '{store}'")));
            };
            let Some(list) = self
                .lists
                .iter()
                .position(|l| l.store == s && l.name == name)
            else {
                let have: Vec<&str> = self
                    .lists
                    .iter()
                    .filter(|l| l.store == s)
                    .map(|l| l.name.as_str())
                    .collect();
                return Err(self.err(
                    node,
                    format!(
                        "v-for: {} has no pub Vec field '{name}'{}",
                        self.stores[s].ty,
                        if have.is_empty() {
                            String::new()
                        } else {
                            format!("; its lists are: {}", have.join(", "))
                        }
                    ),
                ));
            };
            list
        };
        let l = &self.lists[list];
        if l.members.is_empty() && l.subs.is_empty() {
            return Err(self.err(node, format!("v-for: the items of '{path}' have no pub fields; make the item struct and its fields pub, in an <rscript>")));
        }
        if node.has_tag_name("slot") {
            return Err(self.err(node, "v-for can't be on a <slot/>; wrap it in a <col>"));
        }
        let key = self.row_key(node, &item, index.as_deref(), list)?;
        let (b0, t0) = (self.boxes.len(), self.texts.len());
        let nested = self.alias.is_some();
        let outer_row = std::mem::replace(&mut self.row_box, b0);
        if nested && self.has(node, "virtual") {
            return Err(self.err(node, "a list inside another list's rows can't be virtual"));
        }
        self.outer = self.alias.take();
        self.alias = Some(Alias {
            item,
            index,
            list,
            key,
        });
        let outer_for = self.for_node.replace(node);
        let around = self.in_virtual;
        self.in_virtual |= outer_for.is_some_and(|n| self.has(n, "virtual"));
        let r = (|| {
            let show = if self.has(node, "v-if") {
                Some(self.cond(node, "v-if")?)
            } else {
                None
            };
            let mut item = self.node(node, clip, flow)?;
            let aligned = self.aligned(&item);
            flow.fit(&mut item, aligned);
            if item.span > 1 {
                return Err(self.err(
                    node,
                    "an element with v-for takes one cell of a grid; col-span is for the others",
                ));
            }
            if let Some(s) = show {
                item.show = Some(match item.show.take() {
                    Some(inner) => and(s, inner),
                    None => s,
                });
            }
            Ok(item)
        })();
        self.for_node = outer_for;
        self.in_virtual = around;
        self.row_box = outer_row;
        self.alias = self.outer.take();
        let item = r?;
        let (b1, t1) = (self.boxes.len(), self.texts.len());
        let window = if self.has(node, "virtual") {
            if flow.grid {
                return Err(self.err(
                    node,
                    "a virtual list can't go in a grid; put the cells in its rows",
                ));
            }
            if flow.row {
                return Err(self.err(node, "a virtual list goes top to bottom; put it in a <col>"));
            }
            if item.show.is_some() {
                return Err(self.err(
                    node,
                    "a virtual list can't hide rows with v-if; filter the list in the store",
                ));
            }
            let Height::Px(h) = item.height else {
                return Err(self.err(node, "a virtual list's rows need a fixed height, like class=\"h-14\", so it knows where every row is without laying them all out"));
            };
            if item
                .alts
                .iter()
                .any(|(_, a)| a.height != item.height || a.margin != item.margin)
            {
                return Err(self.err(node, "a virtual list's row height can't change with md:"));
            }
            let pitch = h + item.margin.top + item.margin.bottom + flow.gap;
            self.windows += 1;
            Some((self.windows - 1, pitch))
        } else {
            None
        };
        for b in &mut self.boxes[b0..b1] {
            b.in_list = true;
        }
        for t in &mut self.texts[t0..t1] {
            t.in_list = true;
        }
        // Slots 1.. are copies of slot 0 with shifted indices; codegen builds
        // them with a loop, but every index is reserved here.
        let max = if window.is_some() {
            VIRTUAL_SLOTS
        } else {
            self.lists[list].max
        };
        let (sb, st) = (b1 - b0, t1 - t0);
        // Every row's <scroll> scrolls on its own.
        let mut areas = self.scrolls.clone();
        areas.retain(|a| (b0..b1).contains(&a.index));
        for i in 1..max {
            self.scrolls.extend(areas.iter().map(|a| ScrollArea {
                index: a.index + i * sb,
                boxes: (a.boxes.0 + i * sb, a.boxes.1 + i * sb),
                texts: (a.texts.0 + i * st, a.texts.1 + i * st),
                ..*a
            }));
            for j in b0..b1 {
                let mut b = self.boxes[j].clone();
                b.copy = true;
                let ((x0, x1), (t0, t1)) = b.subtree;
                b.subtree = ((x0 + i * sb, x1 + i * sb), (t0 + i * st, t1 + i * st));
                if let Some(it) = &mut b.interact {
                    it.boxes = (it.boxes.0 + i * sb, it.boxes.1 + i * sb);
                    it.texts = (it.texts.0 + i * st, it.texts.1 + i * st);
                }
                self.boxes.push(b);
            }
            for j in t0..t1 {
                let mut t = self.texts[j].clone();
                t.copy = true;
                t.clip_box = t
                    .clip_box
                    .map(|c| if (b0..b1).contains(&c) { c + i * sb } else { c });
                self.texts.push(t);
            }
        }
        let free = item.free.clone();
        if free.is_some() && window.is_some() {
            return Err(self.err(
                node,
                "a virtual list's rows are placed one after another; they can't have left or top",
            ));
        }
        Ok(Node {
            free,
            grow: false,
            wide: false,
            align_self: None,
            span: 1,
            kind: NodeKind::List(ListNode {
                list,
                row: flow.row,
                wrap: flow.wrap,
                grid: flow.grid,
                gap: flow.gap,
                line_gap: flow.line_gap,
                align: flow.align,
                item: Box::new(item),
                slot_boxes: (b0, b1),
                slot_texts: (t0, t1),
                window,
            }),
            margin: Edges::default(),
            width: Width::Auto,
            height: Height::Auto,
            min_width: 0.0,
            max_width: None,
            min_height: 0.0,
            max_height: None,
            show: None,
            hidden: false,
            alts: Vec::new(),
            boxes: (b0, self.boxes.len()),
            texts: (t0, self.texts.len()),
        })
    }
}
