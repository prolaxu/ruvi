//! `v-for`: a list's row template, its slots, virtual lists and lists in
//! another list's rows.

use super::*;

impl<'a, 'input> Ctx<'a, 'input> {
    /// The names of the `v-for`s that what is parsed now is in, innermost
    /// first.
    pub(super) fn rows_around(&self) -> impl Iterator<Item = &Alias> {
        self.alias.iter().chain(self.outer.iter().rev())
    }

    /// The id of the component being parsed, 0 for the page.
    pub(super) fn frame_id(&self) -> usize {
        self.frames.last().map_or(0, |f| f.id)
    }

    /// The `v-for` around that calls its item or index `name`, as written or
    /// as a `row_mark`. The names of the component (or page) this is written
    /// in come first: in others, the same name can mean another row.
    pub(super) fn row_named(&self, name: &str) -> Option<(&Alias, RowName)> {
        let (id, name) = match row_marked(name) {
            Some((id, name)) => (Some(id), name),
            None => (None, name),
        };
        let find = |here: &dyn Fn(&Alias) -> bool| {
            let mut around = self.rows_around().filter(|a| here(a));
            around.find_map(|a| match a.by.as_deref() {
                _ if a.item == name => Some((a, RowName::Item)),
                _ if a.index.as_deref() == Some(name) => Some((a, RowName::Index)),
                Some(by) if by.item == name => Some((by, RowName::Item)),
                _ => None,
            })
        };
        match id {
            Some(id) => find(&|a| a.id == id),
            None => {
                let here = self.frame_id();
                find(&|a| a.frame == here).or_else(|| find(&|_| true))
            }
        }
    }

    /// Whether the innermost `v-for` around is `virtual`.
    pub(super) fn for_virtual(&self) -> bool {
        self.for_node.is_some_and(|n| self.has(n, "virtual"))
    }

    /// Whether `node` repeats over an optional prop that wasn't given.
    pub(super) fn no_list(&self, node: XNode) -> bool {
        let spec = node.attribute("v-for").and_then(|s| s.rsplit_once(" in "));
        let frame = self.frames.last();
        let prop = spec.and_then(|(_, list)| frame?.props.get(list.trim()));
        prop.is_some_and(|p| p.missing == Some(true))
    }

    /// `v-for="n in 10"`: the names on its left, and up to which number it
    /// counts. `None` for one over a list.
    #[allow(clippy::type_complexity)]
    pub(super) fn counted(&self, node: XNode) -> Result<Option<(Vec<String>, usize)>, Error> {
        let spec = self.raw(node, "v-for").unwrap_or_default();
        let Some((names, to)) = spec.split_once(" in ").or_else(|| spec.split_once(" of ")) else {
            return Ok(None);
        };
        let scope = Scope { cx: self };
        let n = match expr::parse(to, &scope) {
            Ok((e, VarType::F32)) => match e.simplify() {
                Expr::Num(n) => n,
                _ => return Err(self.err(node, format!("v-for counts up to a number that is known when the app is built, not '{to}'; count to the most there can be, and leave out the rest: v-for=\"n in 20\" v-if=\"n <= {to}\""))),
            },
            _ => return Ok(None),
        };
        if n > MAX_COUNT as f32 || n.is_nan() {
            return Err(self.err(
                node,
                format!("v-for counts to {MAX_COUNT} at most, not {n}; use a list of a store"),
            ));
        }
        if self.has(node, "virtual") {
            return Err(self.err(
                node,
                "virtual is for a v-for over a list, not over a number",
            ));
        }
        let names = names.trim().trim_start_matches('(').trim_end_matches(')');
        let names: Vec<String> = names.split(',').map(|n| n.trim().to_string()).collect();
        if names.len() > 2 {
            return Err(self.err(node, "v-for over a number is written \"n in 10\""));
        }
        for n in &names {
            self.check_rust_name(node, n, "v-for name")?;
        }
        Ok(Some((names, n.max(0.0) as usize)))
    }

    /// Makes the names of a `counted` stand for `n`, and the second for the
    /// index. Returns the props to `set_props` again after it.
    pub(super) fn name_counts(&mut self, names: &[String], n: usize) -> HashMap<String, Prop> {
        let old = match self.frames.last() {
            Some(f) => f.props.clone(),
            None => self.slot_props.clone(),
        };
        let mut props = old.clone();
        for (name, n) in names.iter().zip([n, n.saturating_sub(1)]) {
            props.insert(name.clone(), Prop::bound(n.to_string()));
        }
        self.set_props(props);
        old
    }

    /// The list `name` of store `s`.
    pub(super) fn store_list(&self, s: usize, name: &str) -> Option<usize> {
        // The first is the store's own; the others repeat it elsewhere.
        let mut lists = self.lists.iter();
        lists.position(|l| l.parent.is_none() && l.same.is_none() && l.store == s && l.name == name)
    }

    /// How many rows list `l` has in all, in the rows of those around it.
    pub(super) fn rows_of(&self, l: usize) -> usize {
        let chain = chain_of(&self.lists, l).into_iter();
        chain.map(|l| self.lists[l].max).product()
    }

    /// List `l`, as one repeated in the rows this is in.
    fn list_here(&mut self, l: usize) -> usize {
        let within = self.alias.as_ref().map(|a| a.list);
        if self.lists[l].within == within && self.lists[l].by.is_none() {
            return l;
        }
        let first = self.lists[l].same.unwrap_or(l);
        let mut lists = self.lists.iter();
        let same = |x: &ListDef| x.same == Some(first) && x.within == within;
        if let Some(k) = lists.position(|x| same(x) && x.by.is_none() && x.twin.is_none()) {
            return k;
        }
        self.lists.push(ListDef {
            within,
            same: Some(first),
            ..self.lists[first].clone()
        });
        self.lists.len() - 1
    }

    /// `v-for="t in g.tasks"` inside `v-for="g in store.groups"`: the list
    /// for the `Vec` field of an item around it, made the first time it is
    /// used.
    fn nested_list(&mut self, node: XNode, outer: usize, field: &str) -> Result<usize, Error> {
        let o = &self.lists[outer];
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
        let mut lists = self.lists.iter();
        if let Some(k) = lists.position(|l| l.parent == Some(outer) && l.name == field) {
            return Ok(k);
        }
        let (members, subs) = match self.structs.iter().find(|x| x.name == ty) {
            Some(it) => (self.item_members(it), self.item_lists(it)),
            None => Default::default(),
        };
        let o = &self.lists[outer];
        self.lists.push(ListDef {
            name: field.to_string(),
            item: ty,
            computed: o.computed,
            max: max.unwrap_or(100),
            store: o.store,
            members,
            subs,
            parent: Some(outer),
            within: Some(outer),
            same: None,
            by: None,
            twin: None,
        });
        Ok(self.lists.len() - 1)
    }

    /// The list that `path` names here: one of an item around, or a store's.
    fn list_at(&mut self, node: XNode, path: &str) -> Result<usize, Error> {
        if let Some((head, field)) = path.split_once('.') {
            if let Some((a, RowName::Item)) = self.row_named(head) {
                let l = a.list;
                let l = self.nested_list(node, l, field)?;
                return Ok(self.list_here(l));
            }
        }
        let path = self.local(path);
        let path = path.as_str();
        let (store, _) = path.split_once('.').ok_or_else(|| {
            self.err(
                node,
                format!("v-for repeats over a store's list: write store.{path}"),
            )
        })?;
        let Some((s, name)) = self.split_store(path) else {
            return Err(self.err(node, format!("v-for: no store '{store}'")));
        };
        if let Some(l) = self.store_list(s, name) {
            return Ok(self.list_here(l));
        }
        let own = |l: &&ListDef| l.store == s && l.parent.is_none() && l.same.is_none();
        let have: Vec<&str> = self.lists.iter().filter(own).map(|l| &*l.name).collect();
        Err(self.err(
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
        ))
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
        if self.counted(node)?.is_some() {
            // `children` repeats it, and nothing holds it here.
            return Err(self.err(node, "v-for over a number makes several elements, and only one can be here; put a <col>, <row> or <box> around it"));
        }
        if self.outer.len() + 1 >= MAX_LISTS {
            return Err(self.err(
                node,
                format!("v-for goes {MAX_LISTS} deep at most, a list in a list's rows"),
            ));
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
        let list = self.list_at(node, path.trim())?;
        let by = self.by(node, list)?;
        let list = by.as_ref().map_or(list, |(_, list, _)| *list);
        if by
            .as_ref()
            .is_some_and(|b| b.0 == item || Some(&b.0) == index.as_ref())
        {
            return Err(self.err(
                node,
                format!("v-by calls its entry '{item}', as v-for does its item; pick another"),
            ));
        }
        if index.as_ref() == Some(&item) {
            return Err(self.err(
                node,
                format!("v-for calls both the item and its index '{item}'; pick another"),
            ));
        }
        for n in std::iter::once(&item).chain(&index) {
            self.check_rust_name(node, n, "v-for name")?;
            // In another component the same name stands for another row.
            let taken = self.row_named(n).map(|(a, _)| a.frame);
            if taken == Some(self.frame_id()) {
                return Err(self.err(
                    node,
                    format!("v-for name '{n}' is already the outer v-for's; pick another"),
                ));
            }
            if self.stores.iter().any(|s| s.name == *n) {
                return Err(self.err(
                    node,
                    format!("v-for name '{n}' hides the store of that name; pick another"),
                ));
            }
        }
        // Over a prop or a slot's value of the same name.
        let names: Vec<String> = std::iter::once(&item).chain(&index).cloned().collect();
        let props = |cx: &mut Self| match cx.frames.last_mut() {
            Some(f) => std::mem::take(&mut f.props),
            None => std::mem::take(&mut cx.slot_props),
        };
        let mut hidden = props(self);
        let kept: Vec<_> = names.iter().map(|n| hidden.remove_entry(n)).collect();
        self.set_props(hidden);
        let r = self.rows(node, clip, flow, list, item, index, by);
        let mut back = props(self);
        back.extend(kept.into_iter().flatten());
        self.set_props(back);
        r
    }

    /// The names that `sub` fills in where this is.
    pub(super) fn set_props(&mut self, props: HashMap<String, Prop>) {
        self.props_set += 1;
        match self.frames.last_mut() {
            Some(f) => f.props = props,
            None => self.slot_props = props,
        }
    }

    /// `v-by="v in shown"` on a `v-for` over `list`: the name, the list in
    /// that order, and the one with the order.
    fn by(&mut self, node: XNode, list: usize) -> Result<Option<(String, usize, usize)>, Error> {
        let Some(src) = self.raw(node, "v-by") else {
            return Ok(None);
        };
        let Some((name, path)) = src.split_once(" in ") else {
            return Err(self.err(node, format!("v-by is written \"v in shown\", with a list that says which item is in each row, not '{src}'")));
        };
        let name = name.trim().to_string();
        self.check_rust_name(node, &name, "v-by name")?;
        let order = self.list_at(node, path.trim())?;
        let same = |l: &ListDef, k: usize| Some(l.same.unwrap_or(k));
        // No more rows than the order has. 100 is what a list has that
        // doesn't say.
        let max = match self.lists[order].max {
            n @ 0..100 => n.min(self.lists[list].max),
            _ => self.lists[list].max,
        };
        let ordered = ListDef {
            max,
            same: same(&self.lists[list], list),
            by: Some(self.lists.len() + 1),
            ..self.lists[list].clone()
        };
        let twin = ListDef {
            same: same(&self.lists[order], order),
            twin: Some(self.lists.len()),
            ..self.lists[order].clone()
        };
        self.lists.extend([ordered, twin]);
        let n = self.lists.len();
        Ok(Some((name, n - 2, n - 1)))
    }

    /// The rows of `list` on the element `node`, each called `item`.
    #[allow(clippy::too_many_arguments)]
    fn rows(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
        list: usize,
        item: String,
        index: Option<String>,
        by: Option<(String, usize, usize)>,
    ) -> Result<Node, Error> {
        let path = self.raw(node, "v-for").unwrap_or_default();
        let path = path.rsplit([' ']).next().unwrap_or_default();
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
            let message = match self.is_copied() {
                true => "a list inside another list's rows can't be virtual",
                false => "a list in a popup of a v-for row can't be virtual",
            };
            return Err(self.err(node, message));
        }
        let max = match self.has(node, "virtual") {
            true => VIRTUAL_SLOTS,
            false => self.lists[list].max,
        };
        let most = if self.in_virtual || self.for_virtual() {
            MAX_CELLS
        } else {
            MAX_NESTED
        };
        if nested && self.room * max > most {
            return Err(self.err(
                node,
                format!(
                    "{} rows of {max} items each is too many slots ({}, at most {most}); lower one with #[ruvi(max = N)] on the Vec field",
                    self.room,
                    self.room * max
                ),
            ));
        }
        let room = self.room;
        self.room *= max;
        self.outer.extend(self.alias.take());
        self.used += 1;
        let id = self.used;
        let frame = self.frame_id();
        let by = by.map(|(item, _, list)| {
            Box::new(Alias {
                item,
                index: None,
                list,
                key: None,
                frame,
                id,
                by: None,
            })
        });
        self.alias = Some(Alias {
            item,
            index,
            list,
            key,
            frame,
            id,
            by,
        });
        let outer_for = self.for_node.replace(node);
        let around = self.in_virtual;
        self.in_virtual |= outer_for.is_some_and(|n| self.has(n, "virtual"));
        let r = (|| {
            let mut show = None;
            for key in ["v-if", "v-show"] {
                if self.has(node, key) {
                    let s = self.cond(node, key)?;
                    show = Some(match show {
                        Some(x) => and(x, s),
                        None => s,
                    });
                }
            }
            let before = self.overlays_so_far();
            let mut item = self.node(node, clip, flow)?;
            let aligned = self.aligned(&item);
            flow.fit(&mut item, aligned);
            if let Some(s) = show {
                self.show_overlays(before, &s);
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
        self.room = room;
        self.alias = self.outer.pop();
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
            // All as tall as each other, or each as tall as it turns out.
            let same = |a: &Node| a.height == item.height && a.margin == item.margin;
            let pitch = match item.height {
                Height::Px(h) if item.alts.iter().all(|(_, a)| same(a)) => {
                    h + item.margin.top + item.margin.bottom + flow.gap
                }
                _ if b1 == b0 => return Err(self.err(node, "a virtual list's rows need a fixed height, like class=\"h-14\", or to be a box, which can be as tall as what is in it")),
                _ => 0.0,
            };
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
        let (sb, st) = (b1 - b0, t1 - t0);
        // Every row's <scroll> scrolls on its own.
        let mut areas = self.scrolls.clone();
        areas.retain(|a| (b0..b1).contains(&a.index));
        let anchors = self.apart.iter().flat_map(|p| p.overlays[0].anchor);
        let scrolled = |b: usize| areas.iter().any(|a| (a.boxes.0..a.boxes.1).contains(&b));
        if anchors.into_iter().any(|b| b != b0 && scrolled(b)) {
            return Err(self.err(
                node,
                "an <overlay> at an anchor can't be in a <scroll> of a v-for row; put the <scroll> around the list",
            ));
        }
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
        let list = Node {
            free,
            kind: NodeKind::List(ListNode {
                list,
                row: flow.row,
                wrap: flow.wrap,
                grid: flow.grid,
                reverse: flow.reverse,
                gap: flow.gap,
                line_gap: flow.line_gap,
                align: flow.align,
                item: Box::new(item),
                slot_boxes: (b0, b1),
                slot_texts: (t0, t1),
                window,
            }),
            boxes: (b0, self.boxes.len()),
            texts: (t0, self.texts.len()),
            ..Node::EMPTY
        };
        self.attach();
        Ok(list)
    }
}

/// The most that `v-for="n in 10"` counts to: each is an element of its own.
const MAX_COUNT: usize = 200;

/// What a name in a `v-for` stands for.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum RowName {
    Item,
    Index,
}

/// The item or index `name` of the `v-for` with this id, for where the name
/// alone could mean another: in a component it is given to.
pub(super) fn row_mark(id: usize, name: &str) -> String {
    format!("{}{id}_{name}", expr::ROW)
}

/// The id and the name of a `row_mark`.
fn row_marked(src: &str) -> Option<(usize, &str)> {
    let (id, name) = src.strip_prefix(expr::ROW)?.split_once('_')?;
    Some((id.parse().ok()?, name))
}
