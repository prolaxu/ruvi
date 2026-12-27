//! The layout tree: `row`, `col`, `box`, `text`, `icon`, `img`, `scroll`, with
//! `v-if` chains, sizes and the interaction a box has.

use super::*;
use crate::expr::{BinOp, Func};

impl<'a, 'input> Ctx<'a, 'input> {
    /// An `<icon>`'s content: the character of `name`, or for `:name` an
    /// expression whose every name is turned into its character here.
    pub(super) fn icon_template(&self, node: XNode) -> Result<Vec<Segment>, Error> {
        let Some(src) = self.raw(node, "name") else {
            return Err(self.err(node, "<icon> needs name=\"...\", like name=\"search\""));
        };
        let Some(inner) = binding(&src) else {
            let c = self.icon_char(node, src.trim())?;
            return Ok(vec![Segment::Lit(c.to_string())]);
        };
        let (e, _) = self.parse_expr(node, ":name", inner)?;
        /// `None`: it doesn't pick between names.
        type Failed = Option<Error>;
        fn map(e: Expr, get: &dyn Fn(&str) -> Result<char, Error>) -> Result<Expr, Failed> {
            Ok(match e {
                Expr::Str(s) => Expr::Str(get(&s)?.to_string()),
                Expr::If(c, a, b) => Expr::If(c, Box::new(map(*a, get)?), Box::new(map(*b, get)?)),
                Expr::Match(x, arms, other) => Expr::Match(
                    x,
                    arms.into_iter()
                        .map(|(p, v)| Ok((p, map(v, get)?)))
                        .collect::<Result<_, Failed>>()?,
                    Box::new(map(*other, get)?),
                ),
                _ => return Err(None),
            })
        }
        let e = map(e, &|n| self.icon_char(node, n)).map_err(|e| {
            let m = match (e, self.bound_prop(inner)) {
                (Some(e), _) => return e,
                (_, Some((tag, prop))) => format!("<{tag}>'s '{prop}' picks between icon names written out, like :{prop}=\"on ? 'check' : 'close'\""),
                _ => "an icon's :name picks between names written out, like on ? 'check' : 'close'".into(),
            };
            self.err(node, m)
        })?;
        Ok(vec![Segment::Expr {
            expr: e,
            ty: VarType::String,
            precision: None,
        }])
    }

    /// The layout children of `node`, with components expanded, `<slot/>`
    /// replaced by the use site's children and `v-if` chains joined up.
    pub(super) fn children(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
    ) -> Result<Vec<Node>, Error> {
        let mut out = Vec::new();
        // In a v-if chain: that none of its conditions so far held.
        let mut chain: Option<Expr> = None;
        // The `<route>`s right before this one, and the condition of each.
        let mut routes: Vec<(String, Expr)> = Vec::new();
        // For `divide-y`: whether any so far shows.
        // What fills a slot goes by the element that the slot is in.
        let (lines, mut before_it) = match self.divide.take() {
            Some(d) => (Some(d.lines), d.after),
            None => (self.divides(node)?, Expr::Bool(false)),
        };
        let mut todo = Vec::new();
        for c in node.children().filter(XNode::is_element) {
            match self.counted(c)? {
                None => todo.push((c, None)),
                Some((names, n)) => {
                    todo.extend((1..=n).map(|k| (c, Some((names.clone(), k)))));
                }
            }
        }
        let outside = self.counting;
        let mut hidden = None;
        for (c, nth) in todo {
            self.counting = outside;
            if let Some(props) = hidden.take() {
                self.set_props(props);
            }
            let counted = nth.is_some();
            if let Some((names, n)) = nth {
                hidden = Some(self.name_counts(&names, n));
                self.counting = Some(c);
            }
            let tag = c.tag_name().name();
            if tag == "template" && slot_name(c).is_some() {
                if !self.components.contains_key(node.tag_name().name()) {
                    return Err(self.err(c, "<template #name> fills a named <slot> of a component; put it directly inside that component's tag"));
                }
                continue; // see `given_slots`
            }
            if DECL_TAGS.contains(&tag) {
                return Err(self.err(c, format!("<{tag}> is a section: it belongs at the top of the file, not inside the layout")));
            }
            if tag == "overlay" {
                self.overlay(c, clip)?;
                chain = None;
                continue;
            }
            if tag == "slot" {
                self.check_slot(c)?;
            }
            let route = self.is_route(c);
            let paged = match route {
                true => Some(self.route(c, &mut routes)?),
                false => None,
            };
            if !route {
                routes.clear();
            }
            let has = |k: &str| self.has(c, k) && !(counted && k == "v-for");
            if self.no_list(c) {
                chain = None;
                continue;
            }
            if counted && (has("v-else-if") || has("v-else")) {
                return Err(self.err(
                    c,
                    "v-else and v-else-if can't be on an element with v-for; wrap it",
                ));
            }
            let mut show = if let Some(mut cond) = paged {
                if has("v-if") {
                    cond = and(cond, self.cond(c, "v-if")?);
                }
                chain = None;
                Some(cond)
            } else if has("v-for") {
                if has("v-else-if") || has("v-else") {
                    return Err(self.err(
                        c,
                        "v-else and v-else-if can't be on an element with v-for; wrap it",
                    ));
                }
                chain = None;
                // A v-if here is per item (see `list_node`), unless it is
                // known without one: then there is no list.
                let cond = self.raw(c, "v-if");
                match cond.and_then(|c| self.const_cond(&c)) {
                    Some(false) => continue,
                    _ => None,
                }
            } else if has("v-if") {
                let cond = self.cond(c, "v-if")?;
                chain = Some(not(cond.clone()));
                Some(cond)
            } else if has("v-else-if") {
                let Some(prev) = chain.take() else {
                    return Err(self.err(
                        c,
                        "v-else-if must come right after an element with v-if or v-else-if",
                    ));
                };
                let cond = self.cond(c, "v-else-if")?;
                chain = Some(and(prev.clone(), not(cond.clone())));
                Some(and(prev, cond))
            } else if has("v-else") {
                let Some(prev) = chain.take() else {
                    return Err(self.err(
                        c,
                        "v-else must come right after an element with v-if or v-else-if",
                    ));
                };
                if self.raw(c, "v-else").is_some_and(|v| !v.trim().is_empty()) {
                    return Err(self.err(c, "v-else takes no value; use v-else-if=\"...\""));
                }
                Some(prev)
            } else {
                chain = None;
                None
            };
            if has("v-show") && !has("v-for") {
                let s = self.cond(c, "v-show")?;
                show = Some(match show {
                    Some(x) => and(x, s),
                    None => s,
                });
            }
            if counted {
                chain = None; // a v-else can't belong to one of several
            }
            // Known at build time: drop what never shows, keep what always does.
            match show.as_ref().and_then(Expr::fold) {
                Some(Expr::Bool(false)) => continue,
                Some(Expr::Bool(true)) => show = None,
                _ => {}
            }
            let before = self.overlays_so_far();
            if let Some(lines) = lines {
                let after = before_it.clone();
                before_it = match &show {
                    Some(s) => or(after.clone(), s.clone()),
                    None => Expr::Bool(true),
                };
                self.divide = Some(Divide { lines, after });
            }
            let mut nodes = if tag == "slot" {
                self.fill_slot(c, clip, flow)?
            } else if route {
                self.in_route(c, clip, flow)?
            } else {
                let mut n = self.node(c, clip, flow)?;
                let aligned = self.aligned(&n);
                flow.fit(&mut n, aligned);
                if let NodeKind::Container(Container {
                    box_index: Some(b), ..
                }) = &n.kind
                {
                    if n.grow && self.scrolls.iter().any(|s| s.index == *b) {
                        self.has_height(c, &n)?;
                    }
                }
                vec![n]
            };
            if let Some(s) = show {
                self.show_overlays(before, &s);
                for n in &mut nodes {
                    n.show = Some(match n.show.take() {
                        Some(inner) => and(s.clone(), inner),
                        None => s.clone(),
                    });
                }
            }
            out.append(&mut nodes);
        }
        self.counting = outside;
        if let Some(props) = hidden {
            self.set_props(props);
        }
        self.divide = None;
        Ok(out)
    }

    /// `divide-x` and `divide-y` of what holds the elements being parsed.
    #[allow(clippy::type_complexity)]
    fn divides(&self, node: XNode) -> Result<Option<[Option<(f32, [f32; 4])>; 2]>, Error> {
        if self.components.contains_key(node.tag_name().name()) {
            return Ok(None); // its own root has them
        }
        let mut lines = [None, None];
        for (line, key) in lines.iter_mut().zip(["divide-x", "divide-y"]) {
            if let Some(v) = self.attr(node, key) {
                *line = Some(self.border(node, &v)?).filter(|l| l.0 > 0.0);
            }
        }
        Ok(lines.iter().any(Option::is_some).then_some(lines))
    }

    /// A label with `text-center` or `text-right`.
    pub(super) fn aligned(&self, n: &Node) -> bool {
        matches!(n.kind, NodeKind::Text(t) if self.texts[t].look.align > 0)
    }

    /// `self-center` and the like.
    fn align_self(&self, node: XNode) -> Result<Option<Align>, Error> {
        Ok(match self.attr(node, "align-self").as_deref() {
            None => None,
            Some("start") => Some(Align::Start),
            Some("center") => Some(Align::Center),
            Some("end") => Some(Align::End),
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("align-self is start, center or end, not '{v}'"),
                ))
            }
        })
    }

    /// Its place among the others: `col-span-2`, `order-1`, `ml-auto`.
    fn cell(&self, node: XNode) -> Result<Cell, Error> {
        let few = |key: &str, least: usize| -> Result<Option<usize>, Error> {
            let n = self.count(node, key)?;
            match n.filter(|n| *n > MAX_COLS && key != "span") {
                Some(n) => Err(self.err(node, format!("{key} is at most {MAX_COLS}, not {n}"))),
                None => Ok(n.map(|n| n.max(least))),
            }
        };
        let order = self.signed_attr(node, "order")?.unwrap_or(0.0);
        if order.fract() != 0.0 || order.abs() > 999.0 {
            return Err(self.err(
                node,
                format!("order is a whole number from -999 to 999, not {order}"),
            ));
        }
        let mut auto = [false; 4];
        for side in self
            .attr(node, "margin-auto")
            .unwrap_or_default()
            .split_whitespace()
        {
            let sides = ["top", "right", "bottom", "left"];
            match sides.iter().position(|s| *s == side) {
                Some(i) => auto[i] = true,
                None => {
                    return Err(self.err(
                        node,
                        format!("margin-auto takes top, right, bottom and left, not '{side}'"),
                    ))
                }
            }
        }
        let shrink = self.attr(node, "shrink").is_some();
        Ok(Cell {
            span: few("span", 1)?.unwrap_or(1).min(99),
            start: few("col-start", 1)?.unwrap_or(0),
            offset: match self.attr(node, "col-offset").as_deref() {
                Some("0") => 0,
                _ => few("col-offset", 1)?.unwrap_or(0),
            },
            rows: few("row-span", 1)?.unwrap_or(1),
            order: order as i32,
            auto,
            shrink: match shrink {
                true => Some(self.flag(node, "shrink")?),
                false => None,
            },
        })
    }

    /// A grid's `cols`: how many, or how wide each is: `200 1fr auto`.
    fn tracks(&self, node: XNode) -> Result<Vec<Track>, Error> {
        let Some(v) = self.attr(node, "cols") else {
            return Ok(Vec::new());
        };
        let many = |n: usize| match n {
            1..=MAX_COLS => Ok(()),
            _ => Err(self.err(
                node,
                format!("a grid with columns of its own widths has 1 to {MAX_COLS}, not {n}"),
            )),
        };
        let words: Vec<&str> = v.split_whitespace().collect();
        if let [one] = words.as_slice() {
            if one.parse::<f32>().is_ok() {
                let n = self.count(node, "cols")?.unwrap_or(1);
                if n > MAX_ALIKE {
                    return Err(self.err(
                        node,
                        format!("a grid has 1 to {MAX_ALIKE} columns, not {n}"),
                    ));
                }
                return Ok(vec![Track::Share(1.0); n]);
            }
        }
        many(words.len())?;
        let size = |w: &str| self.number(node, "cols", w).map(|n| n.max(0.0));
        words
            .into_iter()
            .map(|w| {
                Ok(match (w.strip_suffix("fr"), w.strip_suffix('%')) {
                    _ if w == "auto" => Track::Auto,
                    (Some(n), _) => Track::Share(size(n)?),
                    (_, Some(n)) => Track::Percent(size(n)?),
                    _ => Track::Px(size(w.strip_suffix("px").unwrap_or(w))?),
                })
            })
            .collect()
    }

    /// A whole number from 1 on.
    fn count(&self, node: XNode, key: &str) -> Result<Option<usize>, Error> {
        let n = self.attr_number(node, key)?;
        match n {
            Some(n) if n < 1.0 || n.fract() != 0.0 => {
                Err(self.err(node, format!("{key} is a whole number from 1 on, not {n}")))
            }
            n => Ok(n.map(|n| n as usize)),
        }
    }

    /// An attribute that is on or off.
    fn flag(&self, node: XNode, key: &str) -> Result<bool, Error> {
        match self.attr(node, key).as_deref() {
            None | Some("false") => Ok(false),
            Some("" | "true") => Ok(true),
            Some(v) => Err(self.err(node, format!("{key} is true or false, not '{v}'"))),
        }
    }

    /// `border-b`: a line along one side of what the element is.
    fn edge(&mut self, side: usize, (w, color): (f32, [f32; 4])) -> Node {
        let (b, t) = (self.boxes.len(), self.texts.len());
        self.boxes.push(GenBox {
            bg: (color, color),
            subtree: ((b, b + 1), (t, t)),
            origin: self.origin,
            ..GenBox::default()
        });
        let all = |axis| Expr::Ref(Sym::Space(axis));
        let zero = || Spot::Start(Expr::Num(0.0));
        let end = || Spot::End(Expr::Num(0.0));
        let (free, width, height) = match side {
            0 => ((zero(), zero()), Width::Expr(all(0)), Height::Px(w)),
            1 => ((end(), zero()), Width::Px(w), Height::Expr(all(1))),
            2 => ((zero(), end()), Width::Expr(all(0)), Height::Px(w)),
            _ => ((zero(), zero()), Width::Px(w), Height::Expr(all(1))),
        };
        Node {
            free: Some(free),
            kind: NodeKind::Container(Container {
                box_index: Some(b),
                ..Node::EMPTY.stack()
            }),
            width,
            height,
            boxes: (b, b + 1),
            texts: (t, t),
            ..Node::EMPTY
        }
    }

    /// `ring-2`: a border around what the element is, `by` pixels out.
    fn ring(&mut self, (w, color): (f32, [f32; 4]), radius: f32, by: f32) -> Node {
        let mut n = self.edge(0, (0.0, [0.0; 4]));
        let out = by + w;
        if let Some(b) = self.boxes.last_mut() {
            b.border = (w, color);
            b.radius = if radius > 0.0 { radius + out } else { 0.0 };
        }
        let wide = |axis| {
            let all = Box::new(Expr::Ref(Sym::Space(axis)));
            Expr::Bin(BinOp::Add, all, Box::new(Expr::Num(2.0 * out)))
        };
        let at = || Spot::Start(Expr::Num(-out));
        n.free = Some((at(), at()));
        (n.width, n.height) = (Width::Expr(wide(0)), Height::Expr(wide(1)));
        n
    }

    /// A `v-if` / `v-show` / `v-else-if` condition.
    pub(super) fn cond(&self, node: XNode, key: &str) -> Result<Expr, Error> {
        let src = self.raw(node, key).unwrap_or_default();
        if src.trim().is_empty() {
            return Err(self.err(
                node,
                format!("{key} needs a condition, like {key}=\"notes.all.len > 0\""),
            ));
        }
        self.expr_src(node, key, &src, VarType::Bool)
    }

    pub(super) fn node(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
    ) -> Result<Node, Error> {
        if self.has(node, "v-for") && ![self.for_node, self.counting].contains(&Some(node)) {
            return self.list_node(node, clip, flow);
        }
        if self.has(node, "virtual") && !self.has(node, "v-for") {
            return Err(self.err(node, "virtual goes on an element with v-for"));
        }
        if self.has(node, "v-by") && !self.has(node, "v-for") {
            return Err(self.err(node, "v-by goes on an element with v-for"));
        }
        if self.has(node, "key") && !self.has(node, "v-for") {
            return Err(self.err(node, "key goes on an element with v-for"));
        }
        if self.nesting >= MAX_NESTING {
            return Err(self.err(node, nested_too_deep()));
        }
        if self.has(node, "v-watch") && !self.components.contains_key(node.tag_name().name()) {
            self.watch(node)?;
        }
        if self.origins.len() >= MAX_ELEMENTS {
            return Err(self.err(
                node,
                format!("this is more than {MAX_ELEMENTS} elements; do components use each other over and over?"),
            ));
        }
        let effects = self.effects;
        self.effects = self.effects_of(node)?;
        self.nesting += 1;
        let r = if node.has_tag_name("overlay") {
            self.node_in(node, clip, flow) // notes itself
        } else {
            let around = self.enter(node);
            let r = self.node_in(node, clip, flow);
            if let (Ok(n), Some(o)) = (&r, self.origin) {
                self.origins[o].layout = n.alone();
            }
            self.origin = around;
            r
        };
        self.effects = effects;
        self.nesting -= 1;
        r
    }

    /// The effects `node` and all in it may have: what is around it leaves,
    /// less its own `no-ripple` and `no-animation`.
    fn effects_of(&self, node: XNode) -> Result<Effects, Error> {
        let off = |key: &str, now: bool| match self.raw(node, key).as_deref() {
            None => Ok(now),
            Some("" | "true") => Ok(false),
            Some("false") => Ok(true),
            Some(v) if binding(v).is_some() => Err(self.err(
                node,
                format!(
                    "{key} can only follow state on the window's <template>; here it is on or off"
                ),
            )),
            Some(v) => Err(self.err(
                node,
                format!("{key} takes no value (or true/false), not '{v}'"),
            )),
        };
        Ok(Effects {
            ripple: off("no-ripple", self.effects.ripple)?,
            animation: off("no-animation", self.effects.animation)?,
        })
    }

    fn node_in(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
        flow: Flow,
    ) -> Result<Node, Error> {
        match node.tag_name().name() {
            "row" | "col" | "box" | "text" | "icon" | "img" | "scroll" => self.element(node, clip),
            "line" => self.line(node),
            "overlay" => {
                // A component whose root is an overlay: nothing in the page.
                self.overlay(node, clip)?;
                let (b, t) = (self.boxes.len(), self.texts.len());
                Ok(Node {
                    width: Width::Px(0.0),
                    height: Height::Px(0.0),
                    hidden: true,
                    boxes: (b, b),
                    texts: (t, t),
                    ..Node::EMPTY
                })
            }
            "list" if !self.components.contains_key("list") => Err(self.err(node, "<list> is gone: put v-for on the element to repeat, like <row v-for=\"p in table.procs\">")),
            _ => self.use_component(node, clip, flow),
        }
    }

    pub(super) fn element(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
    ) -> Result<Node, Error> {
        let tag = node.tag_name().name();
        let boxes_start = self.boxes.len();
        let texts_start = self.texts.len();
        let divide = self.divide.take();
        if tag == "text" || tag == "icon" {
            if divide.is_some() {
                return Err(self.err(node, format!("divide-x and divide-y draw their lines on elements that hold others; put this <{tag}> in a <row> or <box>")));
            }
            let index = self.text(node, clip)?;
            let mut n = Node {
                align_self: self.align_self(node)?,
                cell: self.cell(node)?,
                kind: NodeKind::Text(index),
                hidden: self.hidden(node),
                boxes: (boxes_start, boxes_start),
                texts: (index, index + 1),
                ..Node::EMPTY
            };
            // `md:hidden`, `md:block`: only visibility changes by window width.
            let base = self.class_attrs(node).map(|a| a.0).unwrap_or_default();
            for bp in self.breakpoints(node) {
                self.bp.set(bp);
                let here = self.class_attrs(node).map(|a| a.0).unwrap_or_default();
                let hidden = self.hidden(node);
                self.bp.set(0.0);
                if let Some(k) = differs(&here, &base, &PLACE_ATTRS) {
                    return Err(self.err(
                        node,
                        format!(
                            "<text> {k} can't change with window width; only hidden / block can, and its place"
                        ),
                    ));
                }
                let mut alt = n.clone();
                self.bp.set(bp);
                let place = self
                    .cell(node)
                    .and_then(|cell| Ok((cell, self.align_self(node)?)));
                self.bp.set(0.0);
                (alt.cell, alt.align_self) = place?;
                alt.hidden = hidden;
                alt.alts.clear();
                n.alts.push((bp, alt));
            }
            return Ok(n);
        }
        let mut allowed = ELEMENT_ATTRS.to_vec();
        allowed.extend_from_slice(STYLE_ATTRS);
        allowed.extend_from_slice(INPUT_ATTRS);
        allowed.extend_from_slice(ARIA_ATTRS);
        allowed.extend([
            "@click",
            "@drag",
            "@drag.parent",
            "@contextmenu",
            "disabled",
            "href",
            "to",
            "key",
            "type",
        ]);
        allowed.extend(FORM_ATTRS);
        allowed.extend(WATCH_ATTRS);
        allowed.extend(TIMER_ATTRS);
        if tag == "scroll" {
            allowed.push("sideways");
        }
        if tag == "img" {
            allowed.extend(["src", "fit", "alt", "preload"]);
        }
        self.check_attrs(node, &allowed)?;
        if tag == "img" {
            if let Some(c) = node.children().find(XNode::is_element) {
                return Err(self.err(c, "<img> holds nothing; put it next to other elements"));
            }
        }
        let mut style = STYLE_ATTRS.to_vec();
        style.extend(["hidden", "dir"]);
        self.check_class(node, &style)?;
        self.check_stray_text(node)?;
        let id = self.id(node)?;
        let base = self.layout(node)?;
        let (row, gap, align) = (base.row, base.gap, base.align);
        // Shown in a grid from some width on, its children are made for one.
        let mut grid = base.cols > 0;
        for bp in self.breakpoints(node) {
            self.bp.set(bp);
            let cols = self.layout(node).map(|l| l.cols);
            self.bp.set(0.0);
            grid |= cols? > 0;
        }
        let flow = Flow {
            row,
            gap,
            align,
            wrap: base.wrap,
            line_gap: base.line_gap,
            grid,
            stretch: base.stretch || grid && self.attr(node, "align").is_none(),
            reverse: base.reverse,
        };

        let bg = self.attr(node, "bg");
        let shadow = self.attr(node, "shadow");
        let action = match (self.raw(node, "@click"), self.raw(node, "@click.repeat")) {
            (Some(_), Some(_)) => {
                return Err(self.err(node, "use @click or @click.repeat, not both"));
            }
            (Some(a), None) => Some(self.event(node, "@click", &a)?),
            (None, Some(a)) => Some(self.event(node, "@click.repeat", &a)?),
            (None, None) => None,
        };
        let (drag, drag_back) = match (self.raw(node, "@drag"), self.raw(node, "@drag.parent")) {
            (Some(_), Some(_)) => {
                return Err(self.err(node, "use @drag or @drag.parent, not both"));
            }
            (Some(a), None) => (Some(self.event(node, "@drag", &a)?), 0),
            (None, Some(a)) => {
                let parent = clip.filter(|p| *p >= self.row_box);
                let Some(parent) = parent else {
                    return Err(self.err(node, "@drag.parent measures across the element's parent, which must draw: put it in a <box>, inside the same v-for row if there is one"));
                };
                let a = self.event(node, "@drag.parent", &a)?;
                (Some(a), self.boxes.len() - parent)
            }
            (None, None) => (None, 0),
        };
        let action = self.form_button(node, action)?;
        let action = self.follow(node, action)?;
        let action = self.unless_disabled(node, action)?;
        let drag = self.unless_disabled(node, drag)?;
        let off = match self.has(node, "disabled") {
            true => Some(self.disabled(node)?).filter(|e| *e != Expr::Bool(false)),
            false => None,
        };
        let keys = self.key_handlers(node)?;
        let context = match self.raw(node, "@contextmenu") {
            Some(a) => {
                let a = self.event(node, "@contextmenu", &a)?;
                self.unless_disabled(node, Some(a))?
                    .map(|a| (self.handler_id(), a))
            }
            None => None,
        };
        let listens = keys.is_some() || context.is_some();
        let watches = self.watches(node)?;
        let cursor = self.cursor(node)?;
        let z = self.attr_number(node, "z")?.unwrap_or(0.0);
        if z.fract() != 0.0 || z > 999.0 {
            return Err(self.err(node, format!("z is a whole number from 0 to 999, not {z}")));
        }
        let mut stay = base.stay.clone();
        if let Stay::Sticky { within, .. } = &mut stay {
            *within = clip;
        }
        // What is sticky stays in what it is directly in.
        let holds = node
            .children()
            .any(|c| c.is_element() && self.attr(c, "position").as_deref() == Some("sticky"));
        let opacity = self
            .share(node, "opacity")?
            .filter(|e| *e != Expr::Num(1.0));
        let arc = self.share(node, "arc")?;
        let arc_from = self.signed_attr(node, "arc-from")?;
        let arc_back = match self.attr(node, "arc-back").as_deref() {
            None | Some("false") => false,
            Some("" | "true") => true,
            Some(_) => return Err(self.err(node, "arc-back takes no value")),
        };
        if arc.is_none() && (arc_from.is_some() || arc_back) {
            let what = if arc_back { "arc-back" } else { "arc-from" };
            return Err(self.err(
                node,
                format!(
                    "{what} is about an arc: the box needs one, like arc=\"0.25\" and a border"
                ),
            ));
        }
        let animate =
            match self.attr(node, "animate").as_deref() {
                None | Some("none") => None,
                Some("spin") if arc.is_some() => Some("Spin"),
                Some("spin") => return Err(self.err(
                    node,
                    "animate-spin turns an arc: the box needs one, like arc=\"0.25\" and a border",
                )),
                Some("pulse") => Some("Pulse"),
                Some("beat") => Some("Beat"),
                Some("stretch") => Some("Stretch"),
                Some("ping") => Some("Ping"),
                Some("timeout") => Some("Timeout"),
                Some(v) => {
                    return Err(self.err(
                        node,
                        format!(
                        "animate is spin, pulse, beat, stretch, ping, timeout or none, not '{v}'"
                    ),
                    ))
                }
            };
        let late = self.attr_number(node, "animate-delay")?.unwrap_or(0.0) / 1000.0;
        if late != 0.0 && animate.is_none() {
            return Err(self.err(
                node,
                "animate-delay is about an animation: the box needs one, like animate-pulse",
            ));
        }
        let input = self.input(node, id.as_deref(), action.is_some())?;
        let first_input = self.inputs.len();
        let form = self.form(node, id.as_deref())?;
        let (image, natural) = if tag == "img" {
            let (i, n) = self.img(node)?;
            (Some(i), n)
        } else {
            (None, None)
        };
        let aria = self.aria(node)?;
        let outer_input = self.cur_input;
        if input.is_some() {
            self.cur_input = input;
        }
        // Once `focused` means this box: the border can depend on it.
        let border = self.attr(node, "border");
        let interactive = input.is_some()
            || INTERACTION_ATTRS
                .iter()
                .any(|a| self.attr(node, a).is_some());
        let sideways = match self.attr(node, "sideways").as_deref() {
            None | Some("false") => false,
            Some("" | "true") if tag == "scroll" => true,
            Some(_) => return Err(self.err(node, "sideways goes on a <scroll>, without a value")),
        };
        let scroll = if tag == "scroll" {
            if self.in_virtual || self.for_virtual() {
                return Err(self.err(node, "a <scroll> can't be in a virtual list's rows, which show different items as you scroll"));
            }
            Some(self.scrolls.len())
        } else {
            None
        };
        let clips = match self.attr(node, "overflow").as_deref() {
            None | Some("visible") => false,
            Some("hidden") => true,
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("overflow is hidden or visible, not '{v}'; to scroll, use <scroll>"),
                ))
            }
        };
        let draws = tag == "box"
            || clips
            || scroll.is_some()
            || image.is_some()
            || bg.is_some()
            || shadow.is_some()
            || border.is_some()
            || id.is_some()
            || opacity.is_some()
            || animate.is_some()
            || arc.is_some()
            || listens
            || aria.is_some()
            || base.free.is_some()
            || base.moves.is_some()
            || stay != Stay::No
            || z > 0.0
            || cursor.is_some()
            || !watches.is_empty()
            || holds
            // Where the rows of a virtual list are is read from their boxes.
            || self.has(node, "virtual")
            || interactive;

        let mut box_index = None;
        if draws {
            let (fill, bind_bg) = match &bg {
                Some(v) => match binding(v) {
                    Some(_) => match self.expr_of(node, "bg", v, VarType::Color)? {
                        Expr::Color(c) => (Fill::Solid(c), None),
                        e => (Fill::Solid([0.0; 4]), Some(e)),
                    },
                    None => (self.fill(node, v)?, None),
                },
                None => (Fill::Solid([0.0; 4]), None),
            };
            let (border, bind_border) = match &border {
                Some(v) if binding(v).is_some() => {
                    let e = self.expr_of(node, "border", v, VarType::String)?;
                    match self.border_expr(node, e, v)? {
                        (Expr::Num(w), Expr::Color(c)) => ((w, c), None),
                        e => ((0.0, [0.0; 4]), Some(e)),
                    }
                }
                Some(v) => (self.border(node, v)?, None),
                None => ((0.0, [0.0; 4]), None),
            };
            let mut corners = None;
            let (radius, bind_radius) = match self.attr(node, "radius") {
                _ if self.child_radius.is_some() => (self.child_radius.unwrap_or(0.0), None),
                Some(v) if v.split_whitespace().count() == 4 => {
                    let (r, which) = self.corners(node, &v)?;
                    corners = which;
                    (r, None)
                }
                Some(v) if binding(&v).is_some() => {
                    match self.expr_of(node, "radius", &v, VarType::F32)? {
                        Expr::Num(r) => (r, None),
                        e => (0.0, Some(e)),
                    }
                }
                _ => (self.attr_number(node, "radius")?.unwrap_or(0.0), None),
            };
            let transition = match self.attr_number(node, "transition")? {
                Some(ms) if self.effects.animation => ms / 1000.0,
                _ => 0.0,
            };
            let interact = if interactive || listens {
                Some(self.interact(node)?)
            } else {
                None
            };
            let (shadow, bind_shadow) = match &shadow {
                Some(v) if binding(v).is_some() => {
                    let e = self.expr_of(node, "shadow", v, VarType::String)?;
                    (Shadow::default(), Some(self.shadow_expr(node, e, v)?))
                }
                Some(v) => (self.shadow(node, v)?, None),
                None => (Shadow::default(), None),
            };
            box_index = Some(self.boxes.len());
            self.boxes.push(GenBox {
                id,
                bg: fill_pair(fill),
                way: match bg.as_deref().map(str::trim) {
                    Some(v) if v.starts_with("linear(") => gradient_way(v).0,
                    _ => 0.0,
                },
                radius,
                shadow,
                border,
                transition,
                bind_bg,
                bind_border,
                bind_radius,
                bind_shadow,
                interact,
                action,
                drag,
                drag_back,
                image,
                input: input.map(|k| (k, self.inputs[k].id.clone())),
                in_list: false,
                copy: false,
                opacity,
                // How much time is left is no decoration.
                animate: animate.filter(|a| *a == "Timeout" || self.effects.animation),
                late,
                subtree: Default::default(),
                arc,
                arc_from: arc_from.unwrap_or(0.0).rem_euclid(1.0),
                arc_back,
                line: None,
                raised: base.free.is_some(),
                corners,
                dash: match self.attr(node, "border-style").as_deref() {
                    None | Some("solid") => 0,
                    Some("dashed") => 1,
                    Some("dotted") => 2,
                    Some(v) => {
                        return Err(self.err(
                            node,
                            format!("border-style is solid, dashed or dotted, not '{v}'"),
                        ))
                    }
                },
                stay,
                z: z as u16,
                moves: base.moves.clone(),
                cursor,
                watches,
                off,
                keys,
                context,
                aria,
                check: None,
                origin: self.origin,
            });
        } else if let Some(attr) = ["radius", "transition"]
            .into_iter()
            .find(|a| self.attr(node, a).is_some())
        {
            return Err(self.err(node, format!("{attr} only applies to elements that draw: a <box>, or one with bg, shadow, border or id")));
        }

        // What a <scroll> shows is cut off at run time, where it has scrolled to.
        let child_clip = match scroll {
            Some(_) => None,
            None => box_index.or(clip),
        };
        if scroll.is_some() {
            // Reserved now so areas are numbered in document order.
            self.scrolls.push(ScrollArea {
                index: box_index.unwrap_or(0),
                boxes: (0, 0),
                texts: (0, 0),
                hugs: base.height == Height::Auto && !sideways,
                sideways,
            });
        }
        // `*:rounded-none`: what this element's children get, whatever tag
        // or component they are.
        let own = self.attr_number(node, "child-radius")?;
        let given = std::mem::replace(&mut self.child_radius, own);
        let children = self.children(node, child_clip, flow);
        self.child_radius = given;
        let mut children = children?;
        self.form_done(node, form, first_input)?;
        for (i, side) in utility::EDGES.iter().enumerate() {
            let Some(v) = self.attr(node, side) else {
                continue;
            };
            if tag == "scroll" {
                return Err(self.err(node, "a border on one side can't go on a <scroll>, it would scroll away; put the <scroll> in a <box> that has it"));
            }
            let line = self.border(node, &v)?;
            children.push(self.edge(i, line));
        }
        if let Some(d) = divide {
            for (line, side) in d.lines.into_iter().zip([3, 0]) {
                let Some(line) = line else { continue };
                if tag == "scroll" {
                    return Err(self.err(node, "divide-x and divide-y can't draw on a <scroll>, it would scroll away; put the <scroll> in a <box>"));
                }
                let mut after = d.after.clone();
                if let Some(a) = self.alias.as_ref().filter(|_| self.for_node == Some(node)) {
                    let first = Box::new(Expr::Num(0.0));
                    let row = Expr::Ref(Sym::Index(a.list));
                    after = or(after, Expr::Bin(BinOp::Gt, Box::new(row), first));
                }
                match after.fold() {
                    Some(Expr::Bool(false)) => continue,
                    Some(Expr::Bool(true)) => children.push(self.edge(side, line)),
                    _ => {
                        let mut n = self.edge(side, line);
                        n.show = Some(after);
                        children.push(n);
                    }
                }
            }
        }
        if let (Some(k), Some(b)) = (scroll, box_index) {
            self.scrolls[k].boxes = (b + 1, self.boxes.len());
            self.scrolls[k].texts = (texts_start, self.texts.len());
        }
        if let (true, Some(b)) = (clips, box_index) {
            self.clips.push((b, self.boxes.len()));
        }
        if let Some(v) = self.attr(node, "ring") {
            if tag == "scroll" {
                return Err(self.err(node, "a ring can't go on a <scroll>, it would scroll away; put the <scroll> in a <box> that has it"));
            }
            let line = self.border(node, &v)?;
            let by = self.attr_number(node, "ring-offset")?.unwrap_or(0.0);
            let radius = box_index.map_or(0.0, |b| self.boxes[b].radius);
            if line.0 > 0.0 {
                children.push(self.ring(line, radius, by));
            }
        }
        self.cur_input = outer_input;
        if let Some(k) = input {
            // The caret goes on the first label inside that shows the value.
            let value = &self.inputs[k].value;
            let shows = |e: &Expr| {
                let mut any = false;
                value.each_sym(&mut |s| any |= mentions(e, s));
                any
            };
            let label = (texts_start..self.texts.len()).find(|&t| {
                self.texts[t].template.iter().any(|s| match s {
                    Segment::Expr { expr, .. } => shows(expr),
                    _ => false,
                })
            });
            if let (Some(t), Some(mask)) = (label, &self.inputs[k].mask) {
                // It shows the text as the caret goes through it.
                for s in &mut self.texts[t].template {
                    if let Segment::Expr { expr, .. } = s {
                        expr.show_as(value, &|text| mask.show(text));
                    }
                }
            }
            self.inputs[k].label = label;
        }

        let boxes = (boxes_start, self.boxes.len());
        let texts = (texts_start, self.texts.len());
        if let Some(i) = box_index {
            self.boxes[i].subtree = (boxes, texts);
            if let Some(it) = &mut self.boxes[i].interact {
                it.boxes = boxes;
                it.texts = texts;
            }
        }

        let has_list = children.iter().any(|c| matches!(c.kind, NodeKind::List(_)));
        if has_list && base.bind_gap.is_some() {
            return Err(self.err(node, "the gap between the rows of a v-for can't follow state; give the rows a padding that does"));
        }
        let mut n = base.node(box_index, children, boxes, texts);
        if n.free.is_some() && n.width == Width::Auto {
            n.width = Width::Fit; // as in CSS
        }
        // `flex-1` in a column is a height; that is seen where it is put in.
        if scroll.is_some() && !n.grow {
            self.has_height(node, &n)?;
        }
        if tag == "img" {
            size_image(&mut n, natural);
            if matches!(n.width, Width::Auto) || matches!(n.height, Height::Auto) {
                return Err(self.err(
                    node,
                    "an <img> with :src needs a size, like class=\"w-16 h-16\" (its picture's size is only known when it loads)",
                ));
            }
        }
        // `md:` variants: the same element laid out again at each breakpoint.
        let fixed = self.class_attrs(node).map(|a| a.0).unwrap_or_default();
        for bp in self.breakpoints(node) {
            self.bp.set(bp);
            let alt = self.layout(node);
            let here = self.class_attrs(node).map(|a| a.0).unwrap_or_default();
            self.bp.set(0.0);
            let alt = alt?;
            if let Some(k) = differs(&here, &fixed, &LAYOUT_ATTRS) {
                return Err(self.err(node, format!("{k} can't change with the window's width, only size, place and what is shown can; write two elements, one with md:hidden and one with hidden md:block")));
            }
            if has_list
                && alt.cols == 0
                && (alt.row, alt.gap, alt.align, alt.reverse) != (row, gap, align, flow.reverse)
            {
                return Err(self.err(node, "a v-for list here lays out like this element's base direction, gap and align, which md: can't change; wrap the v-for in its own <row> or <col>"));
            }
            let mut alt = alt.node(box_index, Vec::new(), boxes, texts);
            if alt.free.is_some() != n.free.is_some() {
                return Err(self.err(node, "whether left, top, right or bottom place it can't change with the window's width, only how far; write absolute without md:"));
            }
            if alt.free.is_some() && alt.width == Width::Auto {
                alt.width = Width::Fit;
            }
            if tag == "img" {
                size_image(&mut alt, natural);
            }
            n.alts.push((bp, alt));
        }
        Ok(n)
    }

    /// An `<img>`'s `src` (a file next to the .rui, embedded; or `:src`, a
    /// path read when shown) and `fit`, and for a file its pixel size.
    pub(super) fn img(&mut self, node: XNode) -> Result<(Img, Option<(f32, f32)>), Error> {
        let fit = match self.attr(node, "fit").as_deref() {
            None | Some("cover") => 0,
            Some("contain") => 1,
            Some("fill") => 2,
            Some(v) => {
                return Err(self.err(node, format!("fit is cover, contain or fill, not '{v}'")))
            }
        };
        let preload = self.fixed_flag(node, "preload")?;
        let Some(src) = self.raw(node, "src") else {
            return Err(self.err(
                node,
                "<img> needs src=\"file.png\" (or :src for a path in state)",
            ));
        };
        if binding(&src).is_some() {
            let e = self.expr_of(node, "src", &src, VarType::String)?;
            return Ok((
                Img {
                    src: ImgSrc::Expr(e),
                    fit,
                    preload,
                },
                None,
            ));
        }
        let (path, size) = self.picture(node, &src)?;
        Ok((
            Img {
                src: ImgSrc::File(path),
                fit,
                preload,
            },
            Some(size),
        ))
    }

    /// A picture next to the .rui file, to embed: its absolute path and its
    /// size in pixels.
    pub(super) fn picture(
        &mut self,
        node: XNode,
        src: &str,
    ) -> Result<(PathBuf, (f32, f32)), Error> {
        let (path, bytes) = self.embedded(node, src)?;
        let Some(size) = picture_size(&bytes) else {
            return Err(self.err(
                node,
                format!(
                    "'{}' is not a PNG, JPEG, WebP or GIF picture",
                    path.display()
                ),
            ));
        };
        self.linked.push(path.clone());
        Ok((path, size))
    }

    /// The file `src` next to the one `node` is in, for the binary.
    pub(super) fn embedded(&self, node: XNode, src: &str) -> Result<(PathBuf, Vec<u8>), Error> {
        let kit = |d: &usize| self.names[*d].starts_with("ruvi:");
        // A file given to a built-in component is next to where it is used.
        let uses = self.frames.iter().rev().map(|f| self.doc_of(f.site));
        let d = std::iter::once(self.doc_of(node))
            .chain(uses)
            .find(|d| !kit(d));
        let Some(d) = d else {
            return Err(self.err(node, "a built-in component can't embed a file; pass :src"));
        };
        let dir = self.paths[d]
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let path = normalize(&dir.join(src.trim()));
        let path = std::path::absolute(&path).unwrap_or(path);
        let bytes = std::fs::read(&path)
            .map_err(|e| self.err(node, format!("cannot read '{}': {e}", path.display())))?;
        Ok((path, bytes))
    }

    pub(super) fn hidden(&self, node: XNode) -> bool {
        self.attr(node, "hidden").as_deref() == Some("true")
    }

    /// How a row, col or box is laid out (at the breakpoint in `self.bp`).
    pub(super) fn layout(&self, node: XNode) -> Result<Layout, Error> {
        let dir = self.attr(node, "dir");
        let (dir, reverse) = match dir.as_deref() {
            None => (None, false),
            Some(d) => match d.strip_suffix("-reverse") {
                Some(d) => (Some(d), true),
                None => (Some(d), false),
            },
        };
        let least = self.attr_number(node, "min-col")?.unwrap_or(0.0);
        let tracks = self.tracks(node)?;
        let cols = match dir {
            Some("row" | "col") => 0,
            _ if least > 0.0 => MAX_ALIKE,
            Some(_) => tracks.len().max(1),
            None => tracks.len(),
        };
        let row = match dir {
            _ if cols > 0 => false,
            Some("row") => true,
            Some("col") => false,
            _ => node.tag_name().name() == "row",
        };
        // Columns that are all alike need no list of them.
        let alike = tracks.iter().all(|t| *t == Track::Share(1.0));
        let tracks = if alike || cols == 0 || least > 0.0 {
            Vec::new()
        } else {
            tracks
        };
        let wrap = match self.attr(node, "wrap").as_deref() {
            None | Some("false") => false,
            Some("true") if row => true,
            Some("true") if cols > 0 => false,
            Some("true") => return Err(self.err(node, "wrap only applies to <row>")),
            Some(v) => return Err(self.err(node, format!("wrap must be true or false, not '{v}'"))),
        };
        let (justify, justify_by) = self.place(node, "justify", JUSTIFY)?;
        let (align, align_by) = self.place(node, "align", ALIGN)?;
        let bind_places = match justify_by.is_some() || align_by.is_some() {
            true => Some(Box::new([
                justify_by.unwrap_or(Expr::Num(justify as f32)),
                align_by.unwrap_or(Expr::Num(align as f32)),
            ])),
            false => None,
        };
        let justify = match self.attr(node, "justify").as_deref() {
            _ if bind_places.is_some() => Justify::Start,
            None | Some("start") => Justify::Start,
            Some("center") => Justify::Center,
            Some("end") => Justify::End,
            Some("between") => Justify::Between,
            Some("around") => Justify::Around,
            Some("evenly") => Justify::Evenly,
            Some(v) => {
                return Err(self.err(
                    node,
                    format!(
                        "justify must be start, center, end, between, around or evenly, not '{v}'"
                    ),
                ))
            }
        };
        let max_width = self.attr_number(node, "max-width")?;
        let min_width = self.attr_number(node, "min-width")?.unwrap_or(0.0);
        if max_width.is_some_and(|m| m < min_width) {
            return Err(self.err(node, "max-width is smaller than min-width"));
        }
        let gap = self.space(node, "gap")?;
        let across = self.space(node, "gap-x")?.or(gap.clone());
        let down = self.space(node, "gap-y")?.or(gap);
        let none = || Expr::Num(0.0);
        let (across, down) = (across.unwrap_or_else(none), down.unwrap_or_else(none));
        let lines = row || cols > 0;
        // Placed by itself: from which sides, and how far.
        let place = |key: &str| self.length(node, key);
        let [left, right] = [place("left")?, place("right")?];
        let [top, bottom] = [place("top")?, place("bottom")?];
        let (absolute, mut stay) = match self.attr(node, "position").as_deref() {
            None => (false, Stay::No),
            Some("absolute") => (true, Stay::No),
            Some("fixed") => (true, Stay::Fixed),
            Some("sticky") => (
                false,
                Stay::Sticky {
                    left: None,
                    top: None,
                    bottom: None,
                    within: None,
                    asks: false,
                },
            ),
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("position is absolute, fixed or sticky, or left out, not '{v}'"),
                ))
            }
        };
        let mut moves = self.moves(node)?;
        if let Stay::Sticky {
            left: l,
            top: t,
            bottom: b,
            asks,
            ..
        } = &mut stay
        {
            if right.is_some() {
                return Err(self.err(node, "sticky stops at the top, the bottom or the left, so right does nothing; write sticky top-0 or sticky left-0"));
            }
            if left.is_some() && (top.is_some() || bottom.is_some()) {
                return Err(self.err(node, "an element is sticky at the left, or at the top and the bottom; for both, put one inside the other"));
            }
            // What follows state the layout works out.
            let mut more = [Expr::Num(0.0), Expr::Num(0.0), Expr::Num(1.0)];
            let mut far = |p: &Option<(Expr, bool)>, bound: Option<usize>| {
                match (p, bound) {
                (None, _) => Ok(None),
                (Some((Expr::Num(n), false)), _) => Ok(Some(*n)),
                (Some((e, false)), Some(k)) => {
                    more[k] = e.clone();
                    Ok(Some(0.0))
                }
                _ => Err(self.err(
                    node,
                    "how far from the edge something sticky stops is a number of pixels, and a fixed one for bottom, like top-0",
                )),
            }
            };
            (*l, *t, *b) = (
                far(&left, Some(0))?,
                far(&top, Some(1))?,
                far(&bottom, None)?,
            );
            if l.is_none() && t.is_none() && b.is_none() {
                return Err(self.err(
                    node,
                    "sticky needs top, bottom or left: where it stops, like sticky top-0",
                ));
            }
            *asks = more[..2] != [Expr::Num(0.0), Expr::Num(0.0)];
            if *asks {
                if moves.is_some() {
                    return Err(self.err(node, "translate and scale can't go on an element whose sticky place follows state; put them on one inside it"));
                }
                moves = Some(Box::new(more));
            }
        }
        if moves.is_some() && stay == Stay::Fixed {
            return Err(self.err(node, "translate and scale can't go on the element that is fixed; put them on one inside it"));
        }
        let (mut width, mut height) = (self.width(node)?, self.height(node)?);
        let aspect = match self.attr(node, "aspect") {
            None => None,
            Some(_) => self.attr_number(node, "aspect")?.filter(|a| *a > 0.0),
        };
        if let (Some(a), Height::Auto) = (aspect, &height) {
            height = Height::Aspect(a);
        }
        let any = [&left, &right, &top, &bottom].iter().any(|p| p.is_some());
        let any = any && !matches!(stay, Stay::Sticky { .. });
        let free = (any || absolute).then(|| {
            // Between two sides, unless it has a size: all that is left.
            let between = |a: Expr, b: Expr, axis: u8| {
                let take =
                    |x: Expr, y: Expr| Expr::Bin(BinOp::Sub, Box::new(x), Box::new(y)).simplify();
                take(take(Expr::Ref(Sym::Space(axis)), a), b)
            };
            let px = |p, axis| Self::pixels(p, axis);
            let x = match (left, right) {
                (Some(l), Some(r)) => {
                    let (l, r) = (px(l, 0), px(r, 0));
                    if width == Width::Auto {
                        width = Width::Expr(between(l.clone(), r, 0));
                    }
                    Spot::Start(l)
                }
                (None, Some(r)) => Spot::End(px(r, 0)),
                (l, None) => Spot::Start(l.map_or(Expr::Num(0.0), |l| px(l, 0))),
            };
            let y = match (top, bottom) {
                (Some(t), Some(b)) => {
                    let (t, b) = (px(t, 1), px(b, 1));
                    if height == Height::Auto {
                        height = Height::Expr(between(t.clone(), b, 1));
                    }
                    Spot::Start(t)
                }
                (None, Some(b)) => Spot::End(px(b, 1)),
                (t, None) => Spot::Start(t.map_or(Expr::Num(0.0), |t| px(t, 1))),
            };
            (x, y)
        });
        let main = if lines { across } else { down.clone() };
        let (gap, line_gap, bind_gap) = match (main, down) {
            (Expr::Num(a), Expr::Num(b)) => (a, b, None),
            (a, b) => (0.0, 0.0, Some(Box::new([a, b]))),
        };
        let (padding, bind_padding) = self.padding(node)?;
        let bind_padding = bind_padding.map(Box::new);
        Ok(Layout {
            row,
            wrap,
            cols,
            tracks,
            least,
            reverse,
            stretch: self.attr(node, "align").as_deref() == Some("stretch"),
            grow: self.flag(node, "grow")?,
            align_self: self.align_self(node)?,
            cell: self.cell(node)?,
            gap,
            line_gap,
            bind_gap,
            justify,
            align: match bind_places {
                Some(_) => Align::Start,
                None => self.align(node)?,
            },
            padding,
            bind_padding,
            bind_places,
            margin: self.edges(node, "margin")?,
            width,
            height,
            min_width,
            max_width,
            min_height: self.attr_number(node, "min-height")?.unwrap_or(0.0),
            max_height: match self.attr(node, "max-height").as_deref() {
                None => None,
                Some(_) if !node.has_tag_name("scroll") => {
                    return Err(self.err(
                        node,
                        "max-height is for a <scroll>, whose content scrolls past it",
                    ))
                }
                Some("screen") => Some(MaxHeight::Screen),
                Some(_) => self.attr_number(node, "max-height")?.map(MaxHeight::Px),
            },
            hidden: self.hidden(node),
            free,
            stay,
            moves,
        })
    }

    /// `translate-x`, `translate-y` and `scale`, which can follow state.
    fn moves(&self, node: XNode) -> Result<Option<Box<[Expr; 3]>>, Error> {
        let mut out = [Expr::Num(0.0), Expr::Num(0.0), Expr::Num(1.0)];
        for (e, key) in out.iter_mut().zip(["translate-x", "translate-y", "scale"]) {
            match self.length(node, key)? {
                None => {}
                Some((_, true)) => {
                    return Err(self.err(node, format!("{key} is a number, not a percentage")))
                }
                Some((v, _)) => *e = v,
            }
        }
        let still = [Expr::Num(0.0), Expr::Num(0.0), Expr::Num(1.0)];
        Ok((out != still).then(|| Box::new(out)))
    }

    /// `radius="8 8 0 0"`: the radius, and which corners have it.
    fn corners(&self, node: XNode, v: &str) -> Result<(f32, Option<u8>), Error> {
        let mut all = [0.0; 4];
        for (r, v) in all.iter_mut().zip(v.split_whitespace()) {
            *r = self.number(node, "radius", v)?.max(0.0);
        }
        let most = all.iter().copied().fold(0.0, f32::max);
        if all.iter().any(|r| *r != 0.0 && *r != most) {
            return Err(self.err(
                node,
                "the corners of an element are as round as each other, or not at all; use one size for all of them",
            ));
        }
        let which: u8 = all
            .iter()
            .enumerate()
            .map(|(i, r)| u8::from(*r > 0.0) << i)
            .sum();
        Ok((most, (which != 0 && which != 15).then_some(which)))
    }

    /// `cursor-grab`.
    fn cursor(&self, node: XNode) -> Result<Option<&'static str>, Error> {
        let Some(v) = self.attr(node, "cursor") else {
            return Ok(None);
        };
        if v == "auto" {
            return Ok(None);
        }
        match CURSORS.iter().find(|(n, _)| *n == v) {
            Some((_, name)) => Ok(Some(name)),
            None => {
                let hint = utility::hint(&v, CURSORS.iter().map(|(n, _)| *n));
                Err(self.err(node, format!("there is no cursor '{v}'{hint}")))
            }
        }
    }

    /// `@scroll`, `@resize`, `@drop-files` and the others in `WATCH_ATTRS`.
    /// and the gestures.
    fn watches(&self, node: XNode) -> Result<Vec<Watch>, Error> {
        let mut out = Vec::new();
        let names = [
            "Scroll",
            "Resize",
            "Visible",
            "Enter",
            "Leave",
            "DropFiles",
            "DragFiles",
            "Wheel",
            "Focus",
            "Blur",
            "Timer",
            "Loading",
        ];
        if let Some(key) = TIMER_ATTRS.iter().find(|k| self.has(node, k)) {
            if !self.has(node, "@timer") {
                return Err(self.err(
                    node,
                    format!("{key} is for @timer=\"...\", what to do after that time"),
                ));
            }
        }
        // A field has a @focus and a @blur of its own.
        let field = self.has(node, "v-model");
        for (key, name) in WATCH_ATTRS.iter().zip(names) {
            if field && ["Focus", "Blur"].contains(&name) {
                continue;
            }
            if let Some(src) = self.raw(node, key) {
                let mut a = self.event(node, key, &src)?;
                if a.steps.is_empty() {
                    continue; // under a condition that never holds
                }
                if name == "Timer" {
                    let wait = Step::Wait(self.timer(node)?);
                    a.row |= self.per_row(std::slice::from_ref(&wait));
                    a.steps.insert(0, wait);
                }
                out.push((name.to_string(), self.handler_id(), a));
            }
        }
        let mut seen: Vec<String> = Vec::new();
        for a in self.attrs(node).into_iter().rev() {
            let Some(what) = gesture(&a.name).filter(|_| !seen.contains(&a.name)) else {
                continue;
            };
            let what = what.map_err(|m| self.err(node, m))?;
            let src = self.raw(node, &a.name).unwrap_or_default();
            let action = self.event(node, &a.name, &src)?;
            let action = self.unless_disabled(node, Some(action))?;
            // Without one under a condition that never holds, a finger that
            // moves this way still scrolls.
            if let Some(action) = action.filter(|a| !a.steps.is_empty()) {
                out.push((what, self.handler_id(), action));
            }
            seen.push(a.name);
        }
        Ok(out)
    }

    /// `timer="5"` and `:timer-key="page.name"`, as one text: the seconds,
    /// and what makes them start over.
    fn timer(&self, node: XNode) -> Result<Expr, Error> {
        let seconds = match self.length(node, "timer")? {
            Some((e, false)) => e,
            Some(_) => return Err(self.err(node, "timer is a number of seconds, not a percentage")),
            None => {
                return Err(self.err(
                    node,
                    "@timer needs the seconds until it runs: timer=\"5\", or :timer=\"...\"",
                ))
            }
        };
        let key = match self.raw(node, "timer-key") {
            None => Expr::Str(String::new()),
            Some(v) if binding(&v).is_some() => {
                self.expr_of(node, "timer-key", &v, VarType::String)?
            }
            Some(v) => Expr::Str(v),
        };
        let join = |a, b| Expr::Bin(BinOp::Concat, Box::new(a), Box::new(b));
        Ok(join(join(seconds, Expr::Str(" ".into())), key).simplify())
    }

    /// `<line x1 y1 x2 y2 stroke="2 $accent" curve>`: a line between two
    /// points of what it is in. It is a box around the line, placed freely,
    /// that the renderer draws across.
    fn line(&mut self, node: XNode<'a, 'input>) -> Result<Node, Error> {
        let mut allowed = ELEMENT_ATTRS.to_vec();
        allowed.extend(["x1", "y1", "x2", "y2", "stroke", "curve", "key"]);
        self.check_attrs(node, &allowed)?;
        if let Some(c) = node.children().find(XNode::is_element) {
            return Err(self.err(c, "<line> holds nothing"));
        }
        let mut at = Vec::new();
        for key in ["x1", "y1", "x2", "y2"] {
            let v = self.length(node, key)?;
            at.push(v.ok_or_else(|| self.err(node, "<line> needs x1, y1, x2 and y2"))?);
        }
        let src = self.attr(node, "stroke");
        let src =
            src.ok_or_else(|| self.err(node, "<line> needs a stroke, like stroke=\"2 $accent\""))?;
        let (border, bind_border) = if binding(&src).is_some() {
            let e = self.expr_of(node, "stroke", &src, VarType::String)?;
            match self.border_expr(node, e, &src)? {
                (Expr::Num(w), Expr::Color(c)) => ((w, c), None),
                e => ((0.0, [0.0; 4]), Some(e)),
            }
        } else {
            (self.border(node, &src)?, None)
        };
        let curve = match self.raw(node, "curve").as_deref() {
            None | Some("false") => 0.0,
            Some("" | "true") => 2.0,
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("curve takes no value (or true/false), not '{v}'"),
                ))
            }
        };
        let bin = |op, a: &Expr, b: &Expr| {
            Expr::Bin(op, Box::new(a.clone()), Box::new(b.clone())).simplify()
        };
        let call = |f, args: Vec<Expr>| Expr::Call(f, args).simplify();
        // Room for the stroke around the ends.
        let pad = bind_border
            .as_ref()
            .map_or(Expr::Num(border.0), |b| b.0.clone());
        let twice = bin(BinOp::Mul, &pad, &Expr::Num(2.0));
        let start = |a: &Expr, b: &Expr| {
            bin(
                BinOp::Sub,
                &call(Func::Min, vec![a.clone(), b.clone()]),
                &pad,
            )
        };
        let long = |a: &Expr, b: &Expr| {
            bin(
                BinOp::Add,
                &call(Func::Abs, vec![bin(BinOp::Sub, b, a)]),
                &twice,
            )
        };
        if at[0].1 != at[2].1 || at[1].1 != at[3].1 {
            return Err(self.err(
                node,
                "<line> needs both ends in the same unit: x1 and x2, and y1 and y2, all with % or all without",
            ));
        }
        // Which way it goes is the same in either unit.
        let slope = bin(
            BinOp::Mul,
            &bin(BinOp::Sub, &at[2].0, &at[0].0),
            &bin(BinOp::Sub, &at[3].0, &at[1].0),
        );
        let at: Vec<Expr> = at
            .into_iter()
            .enumerate()
            .map(|(i, p)| Self::pixels(p, (i % 2) as u8))
            .collect();
        let line = Expr::If(
            Box::new(bin(BinOp::Ge, &slope, &Expr::Num(0.0))),
            Box::new(Expr::Num(2.0 + curve)),
            Box::new(Expr::Num(3.0 + curve)),
        );
        let b = self.boxes.len();
        let t = self.texts.len();
        let id = self.id(node)?;
        self.boxes.push(GenBox {
            id,
            border,
            bind_border,
            subtree: ((b, b + 1), (t, t)),
            line: Some(line.simplify()),
            origin: self.origin,
            ..GenBox::default()
        });
        let mut n = self
            .layout(node)?
            .node(Some(b), Vec::new(), (b, b + 1), (t, t));
        n.free = Some((
            Spot::Start(start(&at[0], &at[2])),
            Spot::Start(start(&at[1], &at[3])),
        ));
        n.width = Width::Expr(long(&at[0], &at[2]));
        n.height = Height::Expr(long(&at[1], &at[3]));
        (n.fixed, n.moves) = (false, None);
        Ok(n)
    }

    /// Says so if a `<scroll>` would never scroll.
    fn has_height(&self, node: XNode, n: &Node) -> Result<(), Error> {
        // One that scrolls sideways is as high as what is in it.
        let sideways = || self.attr(node, "sideways").is_some_and(|v| v != "false");
        if n.height != Height::Auto || n.max_height.is_some() || sideways() {
            return Ok(());
        }
        Err(self.err(
            node,
            "a <scroll> needs a height, like class=\"h-80\", h-full or max-h-80; its content scrolls inside it",
        ))
    }

    /// The place of a `justify` or `align` in `all`, or what says which one if
    /// it follows state.
    pub(super) fn place(
        &self,
        node: XNode,
        key: &str,
        all: &[&str],
    ) -> Result<(usize, Option<Expr>), Error> {
        let v = self.attr(node, key);
        let Some(src) = v.as_deref().and_then(binding) else {
            let at = v.and_then(|v| all.iter().position(|a| *a == v));
            return Ok((at.unwrap_or(0), None));
        };
        let (e, _) = self.parse_expr(node, key, src)?;
        fn number(e: Expr, all: &[&str]) -> Option<Expr> {
            Some(match e {
                Expr::Str(s) => Expr::Num(all.iter().position(|a| *a == s)? as f32),
                Expr::If(c, a, b) => {
                    let (a, b) = (number(*a, all)?, number(*b, all)?);
                    Expr::If(c, Box::new(a), Box::new(b))
                }
                _ => return None,
            })
        }
        let e = number(e, all).ok_or_else(|| {
            let all = all.join(", ");
            self.err(
                node,
                format!("{key} picks between {all}, like \"on ? 'end' : 'start'\", not '{src}'"),
            )
        })?;
        Ok((0, Some(e)))
    }

    pub(super) fn align(&self, node: XNode) -> Result<Align, Error> {
        Ok(match self.attr(node, "align").as_deref() {
            None | Some("start" | "stretch") => Align::Start,
            Some("center") => Align::Center,
            Some("end") => Align::End,
            Some("baseline") => Align::Baseline,
            Some(v) => {
                return Err(self.err(
                    node,
                    format!("align must be start, center, end, baseline or stretch, not '{v}'"),
                ))
            }
        })
    }

    /// `opacity` or `arc`: a number from 0 to 1, or one that follows state.
    fn share(&self, node: XNode, key: &str) -> Result<Option<Expr>, Error> {
        let Some(v) = self.attr(node, key) else {
            return Ok(None);
        };
        let e = match binding(&v) {
            Some(_) => self.expr_of(node, key, &v, VarType::F32)?,
            None => Expr::Num(self.attr_number(node, key)?.unwrap_or(1.0)),
        };
        match e {
            Expr::Num(n) if !(0.0..=1.0).contains(&n) => {
                Err(self.err(node, format!("{key} is from 0 to 1, not {n}")))
            }
            e => Ok(Some(e)),
        }
    }

    /// What the element's `href` opens; none if it has none, or it is empty.
    pub(super) fn href(&self, node: XNode) -> Result<Option<Expr>, Error> {
        let to = match self.raw(node, "href") {
            None => return Ok(None),
            Some(v) if binding(&v).is_some() => self.expr_of(node, "href", &v, VarType::String)?,
            Some(v) => Expr::Str(v),
        };
        if let Expr::Str(url) = &to {
            let url = url.trim().to_ascii_lowercase();
            if url.is_empty() {
                return Ok(None);
            }
            let ok = |l: &&str| url.starts_with(*l) && url.len() > l.len();
            if !LINKS.iter().any(ok) {
                return Err(self.err(
                    node,
                    format!("href opens links that begin with https://, http://, mailto: or tel:, not '{url}'; a page of the app opens with to=\"/orders\""),
                ));
            }
        }
        Ok(Some(to))
    }

    /// `action`, and then the link of an `href`.
    fn follow(&self, node: XNode, action: Option<Action>) -> Result<Option<Action>, Error> {
        let action = self.go(node, action)?;
        let Some(to) = self.href(node)? else {
            return Ok(action);
        };
        if self.has(node, "@click.repeat") {
            return Err(self.err(node, "href opens once for each click: use @click with it"));
        }
        let mut a = action.unwrap_or(Action {
            id: String::new(),
            steps: Vec::new(),
            list: None,
            row: false,
        });
        a.steps.push(Step::Follow(to));
        a.id = self.handler_id();
        a.list = a.list.or(self.alias.as_ref().map(|a| a.list));
        a.row = self.per_row(&a.steps);
        Ok(Some(a))
    }

    /// `role`, `aria-*`, and an image's `alt`.
    pub(super) fn aria(&self, node: XNode) -> Result<Option<Aria>, Error> {
        let mut out = Aria::default();
        if let Some(role) = self.raw(node, "role") {
            if binding(&role).is_some() {
                return Err(self.err(node, self.must_be_fixed("role", &role)));
            }
            let found = ROLES.iter().find(|r| r.0 == role.trim());
            let Some((_, name)) = found else {
                let all: Vec<&str> = ROLES.iter().map(|r| r.0).collect();
                let what = format!(
                    "there is no role '{role}'; the roles are {}",
                    all.join(", ")
                );
                return Err(self.err(node, what));
            };
            out.role = Some(name);
        }
        // What it does counts more than how it looks.
        if matches!(out.role, None | Some("Button" | "ListItem"))
            && (self.href(node)?.is_some() || self.to(node)?.is_some())
        {
            out.role = Some("Link");
        }
        let img = node.tag_name().name() == "img";
        const FIELDS: &[(&str, &str, VarType)] = &[
            ("alt", "label", VarType::String),
            ("aria-label", "label", VarType::String),
            ("aria-checked", "checked", VarType::Bool),
            ("aria-selected", "selected", VarType::Bool),
            ("aria-expanded", "expanded", VarType::Bool),
            ("aria-hidden", "hidden", VarType::Bool),
            ("aria-valuenow", "value", VarType::F32),
            ("aria-valuemin", "min", VarType::F32),
            ("aria-valuemax", "max", VarType::F32),
            ("aria-description", "description", VarType::String),
            ("aria-invalid", "invalid", VarType::Bool),
            ("aria-readonly", "readonly", VarType::Bool),
            ("readonly", "readonly", VarType::Bool),
        ];
        for &(attr, field, ty) in FIELDS {
            if attr == "alt" && !img {
                continue;
            }
            let Some(v) = self.raw(node, attr) else {
                continue;
            };
            let value = match (binding(&v), ty) {
                (Some(_), _) => self.expr_of(node, attr, &v, ty)?,
                (None, VarType::String) if attr == "alt" && v.trim().is_empty() => {
                    // Only there for its looks.
                    out.fields.push(("hidden", VarType::Bool, Expr::Bool(true)));
                    continue;
                }
                (None, VarType::String) => Expr::Str(v),
                (None, VarType::Bool) => Expr::Bool(self.flag(node, attr)?),
                (None, _) => Expr::Num(self.signed_attr(node, attr)?.unwrap_or_default()),
            };
            out.fields.retain(|f| f.0 != field);
            // What can never open or be picked has no such state to tell.
            const STATES: [&str; 4] = ["expanded", "selected", "invalid", "readonly"];
            if STATES.contains(&field) && value == Expr::Bool(false) {
                continue;
            }
            if field == "description" && value == Expr::Str(String::new()) {
                continue;
            }
            out.fields.push((field, ty, value));
        }
        if img && !out.fields.is_empty() {
            out.role.get_or_insert("Img");
        }
        Ok((out != Aria::default()).then_some(out))
    }

    /// The element's `@keydown.<key>` handlers.
    #[allow(clippy::type_complexity)]
    fn key_handlers(&self, node: XNode) -> Result<Option<(String, Vec<(String, Action)>)>, Error> {
        let mut out: Vec<(String, Action)> = Vec::new();
        // The use site's come last and win over the component's own.
        for a in self.attrs(node).into_iter().rev() {
            let Some(key) = a.name.strip_prefix("@keydown.") else {
                continue;
            };
            // `.capture`: before a text box in it gets the key.
            let (key, early) = match key.strip_suffix(".capture") {
                Some(key) => (key, CAPTURE),
                None => (key, ""),
            };
            let key = key_name(key).map_err(|m| self.err(node, format!("{}: {m}", a.name)))?;
            let key = format!("{early}{key}");
            if out.iter().any(|(k, _)| *k == key) {
                continue;
            }
            let src = self.raw(node, &a.name).unwrap_or_default();
            let action = self.event(node, &a.name, &src)?;
            if let Some(action) = self.unless_disabled(node, Some(action))? {
                out.push((key, action));
            }
        }
        Ok((!out.is_empty()).then(|| (self.handler_id(), out)))
    }

    pub(super) fn interact(&self, node: XNode) -> Result<Interact, Error> {
        type Pair = Option<([f32; 4], [f32; 4])>;
        let pair = |key: &str| -> Result<Pair, Error> {
            self.attr(node, key)
                .map(|v| self.fill(node, &v).map(fill_pair))
                .transpose()
        };
        let ripple = match self.attr(node, "ripple").as_deref() {
            Some("none" | "false") => None,
            Some("true") => Some(DEFAULT_RIPPLE),
            Some(v) => Some(self.color(node, v)?),
            None => None,
        };
        let Effects {
            ripple: may,
            animation,
        } = self.effects;
        let moves = |to: Option<f32>, still| to.filter(|_| animation).unwrap_or(still);
        Ok(Interact {
            hover_bg: pair("hover-bg")?,
            press_bg: pair("press-bg")?,
            hover_shadow: self
                .attr(node, "hover-shadow")
                .map(|v| self.shadow(node, &v))
                .transpose()?,
            hover_border: self
                .attr(node, "hover-border")
                .map(|v| self.color(node, &v))
                .transpose()?,
            hover_text: self
                .attr(node, "hover-text")
                .map(|v| self.color(node, &v))
                .transpose()?,
            hover_opacity: match self.attr_number(node, "hover-opacity")? {
                Some(n) if n > 1.0 => {
                    return Err(self.err(node, "hover-opacity is from 0 to 1"));
                }
                n => n.unwrap_or(1.0),
            },
            hover_scale: moves(self.attr_number(node, "hover-scale")?, 1.0),
            press_scale: moves(self.attr_number(node, "press-scale")?, 1.0),
            hover_lift: moves(self.signed_attr(node, "hover-lift")?, 0.0),
            ripple: ripple.filter(|_| may && animation),
            boxes: (0, 0),
            texts: (0, 0),
        })
    }

    pub(super) fn text(&mut self, node: XNode, clip: Option<usize>) -> Result<usize, Error> {
        let icon = node.has_tag_name("icon");
        let mut allowed = ELEMENT_ATTRS.to_vec();
        allowed.extend_from_slice(TEXT_STYLE_ATTRS);
        allowed.push("key");
        allowed.push(if icon { "name" } else { "highlight" });
        self.check_attrs(node, &allowed)?;
        let mut style = TEXT_STYLE_ATTRS.to_vec();
        style.push("hidden");
        self.check_class(node, &style)?;
        if let Some(c) = node.children().find(XNode::is_element) {
            return Err(self.err(c, "<text> can only hold text"));
        }
        if icon
            && node
                .children()
                .any(|c| c.is_text() && !c.text().unwrap_or("").trim().is_empty())
        {
            return Err(self.err(
                node,
                "<icon> takes its icon from name=\"...\", not from text",
            ));
        }
        let id = self.id(node)?;
        let size = self.attr_number(node, "size")?.unwrap_or(DEFAULT_TEXT_SIZE);
        if size <= 0.0 {
            return Err(self.err(node, "size must be greater than 0"));
        }
        let weight = match self.attr(node, "weight").as_deref() {
            None | Some("normal") => 400,
            Some("medium") => 500,
            Some("semibold") => 600,
            Some("bold") => 700,
            Some(v) => match v.parse::<u32>() {
                Ok(w) if (100..=900).contains(&w) => w,
                _ => {
                    return Err(self.err(
                        node,
                        format!(
                            "weight must be normal, medium, semibold, bold or 100-900, not '{v}'"
                        ),
                    ))
                }
            },
        };
        let weight = match self.attr(node, "font").as_deref() {
            None => weight,
            Some(_) if icon => weight,
            Some(name) => weight + self.font_adds(node, name)?,
        };
        let weight = match self.flag(node, "italic")? {
            true => weight + ITALIC,
            false => weight,
        };
        let weight = match self.attr(node, "tracking") {
            None => weight,
            Some(v) => match TRACKING.iter().position(|t| *t == v) {
                Some(2) => weight,
                // `normal` is left out of the runtime's.
                Some(k) => weight + SPACED * (if k < 2 { k + 1 } else { k }) as u32,
                None => {
                    return Err(self.err(
                        node,
                        format!("tracking is {}, not '{v}'", TRACKING.join(", ")),
                    ))
                }
            },
        };
        let look = Look {
            align: match self.attr(node, "text-align").as_deref() {
                None | Some("left") => 0,
                Some("center") => 1,
                Some("right") => 2,
                Some("justify") => 3,
                Some(v) => {
                    return Err(self.err(
                        node,
                        format!("text-align is left, center, right or justify, not '{v}'"),
                    ))
                }
            },
            leading: match self.attr(node, "leading") {
                None => 1.3,
                Some(v) => match v.trim().strip_suffix("px") {
                    Some(px) => self.number(node, "leading", px)? / size,
                    None => self.number(node, "leading", &v)?,
                },
            },
            lines: self.count(node, "lines")?.unwrap_or(0).min(255) as u8,
            underline: self.flag(node, "underline")?,
            strike: self.flag(node, "strike")?,
        };
        if look.leading <= 0.0 {
            return Err(self.err(node, "leading must be greater than 0"));
        }
        let highlight = self.raw(node, "highlight");
        if let Some(f) = &highlight {
            if syn::parse_str::<syn::Path>(f).is_err() {
                return Err(self.err(
                    node,
                    format!("highlight is the path of a Rust function, like crate::sql::colors, not '{f}'"),
                ));
            }
        }
        let (color, bind_color) = match self.attr(node, "color") {
            Some(v) => match binding(&v) {
                Some(_) => match self.expr_of(node, "color", &v, VarType::Color)? {
                    Expr::Color(c) => (c, None),
                    e => ([0.0; 4], Some(e)),
                },
                None => match self.fill(node, &v)? {
                    Fill::Solid(c) => (c, None),
                    Fill::Gradient(..) => {
                        return Err(self.err(node, "text color cannot be a gradient"))
                    }
                },
            },
            None => {
                let c = (self.palette).pair(DEFAULT_TEXT_LIGHT, DEFAULT_TEXT_COLOR);
                (c, None)
            }
        };
        let wrap = self.attr(node, "wrap");
        let cut = !icon && wrap.as_deref() == Some("cut");
        let wrap = !icon && wrap.as_deref() != Some("false");
        let (template, weight) = if icon {
            (self.icon_template(node)?, 0)
        } else {
            let t = self.template(node)?;
            let t = match self.attr(node, "case").as_deref() {
                None | Some("none") => t,
                Some("uppercase") => in_case(t, Func::Upper),
                Some("lowercase") => in_case(t, Func::Lower),
                Some("capitalize") => in_case(t, Func::Capitalize),
                Some(v) => {
                    return Err(self.err(
                        node,
                        format!("case is uppercase, lowercase or capitalize, not '{v}'"),
                    ))
                }
            };
            (t, weight)
        };
        self.texts.push(GenText {
            id,
            size,
            weight,
            color,
            clip_box: clip,
            wrap,
            look,
            highlight,
            cut,
            template,
            bind_color,
            in_list: false,
            copy: false,
            origin: self.origin,
        });
        Ok(self.texts.len() - 1)
    }

    /// Splits text into literals and `{{ expr }}` interpolations.
    pub(super) fn template(&self, node: XNode) -> Result<Vec<Segment>, Error> {
        let raw: String = node.children().filter_map(|c| c.text()).collect();
        let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut out = Vec::new();
        let mut lit = String::new();
        let mut rest = text.as_str();
        let push_lit = |out: &mut Vec<Segment>, lit: &mut String| {
            if !lit.is_empty() {
                match out.last_mut() {
                    Some(Segment::Lit(l)) => l.push_str(lit),
                    _ => out.push(Segment::Lit(lit.clone())),
                }
                lit.clear();
            }
        };
        while let Some(start) = rest.find("{{") {
            lit.push_str(&rest[..start]);
            let after = &rest[start + 2..];
            let Some(end) = close_of(after) else {
                return Err(self.err(node, "unclosed '{{' in text: end it with '}}'"));
            };
            let src = self.sub(&after[..end]);
            rest = &after[end + 2..];
            let (e, ty) = self.parse_expr(node, "text", &src)?;
            if ty == VarType::Color {
                return Err(self.err(
                    node,
                    format!("'{}' is a color and cannot be shown as text", src.trim()),
                ));
            }
            if let Some(t) = e.fold().and_then(|v| v.text()) {
                lit.push_str(&t);
                continue;
            }
            push_lit(&mut out, &mut lit);
            out.push(match e {
                // A number with fixed decimals: format it in place.
                Expr::Call(expr::Func::Fixed(p), mut args) => Segment::Expr {
                    expr: args.remove(0),
                    ty: VarType::F32,
                    precision: Some(p),
                },
                expr => Segment::Expr {
                    expr,
                    ty,
                    precision: None,
                },
            });
        }
        lit.push_str(rest);
        if let Some(i) = lit.find('{') {
            let after = &lit[i + 1..];
            if after
                .trim_start()
                .starts_with(|c: char| c.is_ascii_alphabetic() || c == '@')
                && after.contains('}')
            {
                return Err(self.err(node, "to show a value write {{ expr }} (two braces)"));
            }
        }
        push_lit(&mut out, &mut lit);
        Ok(out)
    }
}

/// A text all in upper case, say: what is fixed now, the rest when shown.
fn in_case(template: Vec<Segment>, case: Func) -> Vec<Segment> {
    let change = |s: &str| match case {
        Func::Upper => s.to_uppercase(),
        Func::Lower => s.to_lowercase(),
        _ => expr::capitalize(s),
    };
    let each = template.into_iter().map(|s| match s {
        Segment::Lit(s) => Segment::Lit(change(&s)),
        Segment::Expr {
            expr,
            ty: VarType::String,
            precision,
        } => Segment::Expr {
            expr: Expr::Call(case, vec![expr]),
            ty: VarType::String,
            precision,
        },
        s => s,
    });
    each.collect()
}

/// Width and height of a PNG, JPEG, WebP or GIF, from its header.
fn picture_size(b: &[u8]) -> Option<(f32, f32)> {
    let be16 = |i: usize| Some(u16::from_be_bytes([*b.get(i)?, *b.get(i + 1)?]) as f32);
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        let be32 = |i: usize| Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?) as f32);
        return Some((be32(16)?, be32(20)?));
    }
    let le16 = |i: usize| Some(u32::from(u16::from_le_bytes([*b.get(i)?, *b.get(i + 1)?])));
    if b.starts_with(b"GIF8") {
        return Some((le16(6)? as f32, le16(8)? as f32));
    }
    if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") {
        let (w, h) = match b.get(12..16)? {
            b"VP8X" => {
                let side = |i| Some(le16(i)? + (u32::from(*b.get(i + 2)?) << 16) + 1);
                (side(24)?, side(27)?)
            }
            b"VP8L" => {
                let bits = le16(21)? + (le16(23)? << 16);
                ((bits & 0x3FFF) + 1, (bits >> 14 & 0x3FFF) + 1)
            }
            _ => (le16(26)? & 0x3FFF, le16(28)? & 0x3FFF),
        };
        return Some((w as f32, h as f32));
    }
    if !b.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    while i + 9 < b.len() {
        if b[i] != 0xFF {
            return None;
        }
        let marker = b[i + 1];
        if matches!(marker, 0xC0..=0xCF) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
            return Some((be16(i + 7)?, be16(i + 5)?));
        }
        i += 2 + be16(i + 2)? as usize;
    }
    None
}

/// An `<img>` with a file and no size takes the picture's; given one side,
/// the other keeps its shape.
fn size_image(n: &mut Node, natural: Option<(f32, f32)>) {
    let Some((w, h)) = natural else { return };
    match (&n.width, &n.height) {
        (Width::Auto, Height::Auto) => {
            n.width = Width::Px(w);
            n.height = Height::Px(h);
        }
        (Width::Px(pw), Height::Auto) => n.height = Height::Px(pw * h / w.max(1.0)),
        (Width::Auto, Height::Px(ph)) => n.width = Width::Px(ph * w / h.max(1.0)),
        (_, Height::Auto) => n.height = Height::Px(h),
        _ => {}
    }
}

/// Whether `e` reads state variable `var`.
fn mentions(e: &Expr, name: &Sym) -> bool {
    let mut any = false;
    e.each_sym(&mut |s| any |= s == name);
    any
}

/// The first of the attributes that differ between two window widths and may
/// not: only `may` can.
fn differs<'k>(
    a: &'k HashMap<String, String>,
    b: &'k HashMap<String, String>,
    may: &[&str],
) -> Option<&'k str> {
    let keys = a.keys().chain(b.keys()).map(String::as_str);
    keys.filter(|k| !may.contains(k) && a.get(*k) != b.get(*k))
        .min()
}
