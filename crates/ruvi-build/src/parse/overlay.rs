//! `<overlay>`: dialogs, drawers, menus and tooltips drawn above the page.

use super::*;

impl<'a, 'input> Ctx<'a, 'input> {
    /// How many overlays there are, for `show_overlays`.
    pub(super) fn overlays_so_far(&self) -> (usize, usize) {
        (self.overlays.len(), self.apart.len())
    }

    /// The overlays since `from` are in an element shown only while `show`
    /// holds. They aren't drawn in it, so they need to know.
    pub(super) fn show_overlays(&mut self, from: (usize, usize), show: &Expr) {
        for p in &mut self.apart[from.1..] {
            Self::show_these(&mut p.overlays, show);
        }
        Self::show_these(&mut self.overlays[from.0..], show);
    }

    fn show_these(new: &mut [Overlay], show: &Expr) {
        let spans: Vec<(usize, usize)> = new.iter().map(|o| o.boxes).collect();
        for o in new {
            // One in another goes with that one.
            let at = o.backdrop;
            if spans.iter().any(|&(start, end)| start < at && at < end) {
                continue;
            }
            o.show = Some(match o.show.take() {
                Some(own) => and(show.clone(), own),
                None => show.clone(),
            });
        }
    }

    /// `<overlay v-if="ui.open" position="center" @close="ui.open = false">`:
    /// its one element is drawn above the page, placed against the window
    /// (or under its parent, for `position="anchor"`), over a backdrop that
    /// runs `@close` when clicked; Esc runs it too.
    pub(super) fn overlay(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
    ) -> Result<(), Error> {
        let around = self.enter(node);
        let form = self.form;
        if let Some(f) = &mut self.form {
            f.popup = true;
        }
        let r = self.overlay_in(node, clip);
        self.form = form;
        self.origin = around;
        r
    }

    fn overlay_in(&mut self, node: XNode<'a, 'input>, clip: Option<usize>) -> Result<(), Error> {
        for a in self.attrs(node) {
            let base = a.name.strip_prefix(':').unwrap_or(&a.name);
            let ok = [
                "v-if",
                "position",
                "backdrop",
                "@close",
                "@open",
                "@closed",
                "auto-close",
                "submenu",
                "hover",
                "delay",
                "hide-delay",
                "pinned",
                "passive",
                "timeout",
                "restart",
                "swipe",
                "swipe-open",
                "align",
                "offset",
                "fit",
                "persistent",
                "no-esc-dismiss",
                "no-backdrop-dismiss",
                "backdrop-submits",
                "no-ripple",
                "no-animation",
                "key",
            ]
            .contains(&base)
                || ARIA_ATTRS.contains(&base);
            if !ok {
                return Err(self.err(node, format!("unknown attribute '{}' on <overlay>; it takes v-if, position, align, offset, fit, backdrop, @close, @open, @closed, persistent, no-esc-dismiss, backdrop-submits, no-backdrop-dismiss, auto-close, submenu, timeout, restart, swipe, swipe-open, passive, hover, delay, hide-delay, pinned, role and aria-label", a.name)));
            }
        }
        if self.has(node, "v-if") && self.cond(node, "v-if")? == Expr::Bool(false) {
            return Ok(()); // it never opens
        }
        let place = match self.raw(node, "position").as_deref().unwrap_or("center") {
            "center" => Place::Center,
            "top" => Place::Top,
            "bottom" => Place::Bottom,
            "left" => Place::Left,
            "right" => Place::Right,
            "top-left" => Place::TopLeft,
            "top-right" => Place::TopRight,
            "bottom-left" => Place::BottomLeft,
            "bottom-right" => Place::BottomRight,
            "anchor" => Place::Anchor,
            "anchor-top" => Place::AnchorTop,
            "anchor-left" => Place::AnchorLeft,
            "anchor-right" => Place::AnchorRight,
            "pointer" => Place::Pointer,
            "caret" => Place::Caret,
            p if binding(p).is_some() => return Err(self.err(node, self.must_be_fixed("position", p))),
            p => return Err(self.err(node, format!("position '{p}' is not one of center, top, bottom, left, right, top-left, top-right, bottom-left, bottom-right, anchor, anchor-top, anchor-left, anchor-right, pointer, caret"))),
        };
        let anchored = place.anchored();
        for key in ["align", "offset", "fit"] {
            if !anchored && self.has(node, key) {
                return Err(self.err(
                    node,
                    format!("{key} is for an overlay at its parent, like position=\"anchor\""),
                ));
            }
        }
        let align = match self.raw(node, "align").as_deref() {
            None | Some("start") => Align::Start,
            Some("center") => Align::Center,
            Some("end") => Align::End,
            Some(a) if binding(a).is_some() => Align::Start,
            Some(a) => {
                return Err(self.err(
                    node,
                    format!("align '{a}' is not one of start, center, end"),
                ))
            }
        };
        let (_, align_by) = self.place(node, "align", &["start", "center", "end"])?;
        let gap = match self.attr_number(node, "offset")? {
            Some(gap) => gap,
            None if place == Place::Pointer => 0.0,
            None => 6.0,
        };
        let fit = self.fixed_flag(node, "fit")?;
        let auto = self.fixed_flag(node, "auto-close")?;
        let hover = self.fixed_flag(node, "hover")?;
        if hover && (!anchored || self.has(node, "@close") || auto) {
            return Err(self.err(node, "a hover overlay (a tooltip) is placed at its parent, like position=\"anchor\" or \"anchor-top\", and has no @close or auto-close"));
        }
        let mut delay = [0; 2];
        for (ms, key) in delay.iter_mut().zip(["delay", "hide-delay"]) {
            if !hover && self.has(node, key) {
                return Err(self.err(node, format!("{key} is for a hover overlay (a tooltip)")));
            }
            *ms = self
                .attr_number(node, key)?
                .map_or(0, |n| n.max(0.0) as u32);
        }
        let pinned = self
            .holds(node, "pinned")?
            .filter(|e| *e != Expr::Bool(false));
        if pinned.is_some() && (!hover || self.is_copied()) {
            return Err(self.err(node, "pinned shows a hover overlay (a tooltip) without the pointer; it can't be in the rows of a v-for"));
        }
        // A toast: only what it shows takes clicks.
        // So are suggestions: typing goes on under them.
        let passive = self.fixed_flag(node, "passive")? || place == Place::Caret;
        if passive && (hover || auto) {
            return Err(self.err(
                node,
                "a passive overlay leaves the page usable; it can't be hover or auto-close",
            ));
        }
        let anchor = if anchored {
            Some(clip.ok_or_else(|| self.err(node, "position=\"anchor\" places it under its parent, which must draw: put it inside a <box>"))?)
        } else {
            None
        };
        let copied = self.is_copied();
        if anchor.is_some_and(|a| copied && a < self.row_box) {
            return Err(self.err(node, "position=\"anchor\" places it under its parent, which must draw: put it in a <box>, inside the same v-for row"));
        }
        let mut show = if self.has(node, "v-if") {
            Some(self.cond(node, "v-if")?)
        } else {
            None
        };
        let mut close = match self.raw(node, "@close") {
            Some(src) => Some(self.action(node, "@close", &src)?),
            None => None,
        };
        let submenu = self.raw(node, "submenu");
        if let Some(var) = &submenu {
            if !anchored || hover || passive || show.is_some() || close.is_some() {
                return Err(self.err(node, "submenu=\"open\" names the variable that says whether the menu of an item is open; it opens beside that item, position=\"anchor-right\", and has no v-if or @close of its own"));
            }
            let open = self.expr_src(node, "submenu", var, VarType::Bool)?;
            let opens = self.action(node, "submenu", &format!("{var} = true"))?;
            close = Some(self.action(node, "submenu", &format!("{var} = false"))?);
            self.opens_submenu(node, anchor.expect("anchored"), &open, opens)?;
            show = Some(open);
        }
        let (timeout, timeout_by) = self.timeout(node)?;
        if (timeout > 0.0 || timeout_by.is_some()) && close.is_none() {
            return Err(self.err(node, "timeout needs @close, to know how to close it"));
        }
        let swipe = self.holds(node, "swipe")?;
        let swipe = swipe.filter(|e| *e != Expr::Bool(false));
        if swipe.is_some() {
            let side = matches!(
                place,
                Place::Left | Place::Right | Place::Top | Place::Bottom
            );
            if !side || passive || close.is_none() {
                return Err(self.err(node, "swipe moves an overlay out of the window at its side: position=\"left\", \"right\", \"top\" or \"bottom\", with a @close"));
            }
        }
        let pull = self.pull(node, place, copied)?;
        let mut turned = [None, None];
        for (at, key) in turned.iter_mut().zip(["@open", "@closed"]) {
            if let Some(src) = self.raw(node, key) {
                *at = Some(self.action(node, key, &src)?).filter(|a| !a.steps.is_empty());
            }
        }
        let backdrop_color = match self.raw(node, "backdrop") {
            Some(v) => self.color(node, &v)?,
            None if anchored
                || passive
                || place == Place::Pointer
                || matches!(
                    place,
                    Place::TopLeft | Place::TopRight | Place::BottomLeft | Place::BottomRight
                ) =>
            {
                [0.0; 4]
            }
            None => [0.0, 0.0, 0.0, 0.55],
        };
        let mut kids = node.children().filter(XNode::is_element);
        let (Some(content), None) = (kids.next(), kids.next()) else {
            return Err(self.err(
                node,
                "an <overlay> holds exactly one element: what it shows",
            ));
        };
        let mut beside = match &close {
            Some(c) => Some(self.unless(node, c, &["persistent", "no-backdrop-dismiss"])?),
            None => None,
        };
        if let Some(beside) = beside.as_mut().filter(|_| submenu.is_some()) {
            // A click beside it is one beside the menus it is in, too.
            for c in self.closing.iter().rev() {
                beside.steps.extend(c.beside.steps.iter().cloned());
                if !c.submenu {
                    break;
                }
            }
            beside.row |= self.per_row(&beside.steps);
            beside.id = self.handler_id();
        }
        // One for all rows, not a copy in each.
        let around = copied.then(|| self.set_apart());
        let (b0, t0) = (self.boxes.len(), self.texts.len());
        self.boxes.push(GenBox {
            bg: (backdrop_color, backdrop_color),
            // Catches every click outside the content, so the page under it can't be used.
            interact: (!hover && !passive).then(|| Interact {
                hover_bg: None,
                press_bg: None,
                hover_shadow: None,
                hover_border: None,
                hover_text: None,
                hover_opacity: 1.0,
                hover_scale: 1.0,
                press_scale: 1.0,
                hover_lift: 0.0,
                ripple: None,
                boxes: (b0, b0 + 1),
                texts: (t0, t0),
            }),
            action: beside.clone().filter(|_| !passive),
            aria: self.aria(node)?,
            origin: self.origin,
            ..GenBox::default()
        });
        if auto && close.is_none() {
            return Err(self.err(node, "auto-close needs @close, to know how to close it"));
        }
        let closes = beside.is_some();
        if let Some(beside) = beside {
            self.closing.push(Closing {
                inside: close.clone().filter(|_| auto),
                beside,
                submenu: submenu.is_some(),
            });
        }
        let flow = Flow::PLAIN;
        // A menu in a joined group keeps its own corners.
        let joined = self.child_radius.take();
        // One text box in it can have `autofocus` too: its own.
        let page_focus = self.autofocus.take();
        let forms = self.forms.len();
        let r = self.node(content, None, flow);
        let field = std::mem::replace(&mut self.autofocus, page_focus);
        self.child_radius = joined;
        if closes {
            self.closing.pop();
        }
        let content = r?;
        if self.has(node, "backdrop-submits") {
            self.submit_outside(node, b0, forms)?;
        }
        self.boxes[b0].subtree = ((b0, self.boxes.len()), (t0, self.texts.len()));
        let mut inside = self.boxes[b0..].iter();
        let focus =
            field.and_then(|f| inside.position(|b| b.input.as_ref().is_some_and(|(k, _)| *k == f)));
        self.overlays.push(Overlay {
            node: content,
            backdrop: b0,
            boxes: (b0, self.boxes.len()),
            texts: (t0, self.texts.len()),
            show,
            turned,
            close: match &close {
                Some(c) => Some(self.unless(node, c, &["persistent", "no-esc-dismiss"])?),
                None => None,
            },
            list: self.alias.as_ref().map(|a| a.list),
            place,
            anchor,
            align,
            align_by,
            gap,
            fit,
            focus: focus.map(|i| b0 + i),
            hover,
            delay: delay.into(),
            pinned,
            passive,
            auto_close: auto,
            submenu: submenu.is_some(),
            timeout,
            timeout_by,
            swipe,
            pull,
        });
        if let Some(around) = around {
            self.go_back(around);
        }
        Ok(())
    }

    /// Whether `key` is given, or what it depends on.
    fn holds(&self, node: XNode, key: &str) -> Result<Option<Expr>, Error> {
        Ok(match self.raw(node, key).as_deref() {
            None => None,
            Some("" | "true") => Some(Expr::Bool(true)),
            Some(v) => {
                let src = binding(v).unwrap_or(v);
                Some(self.expr_src(node, key, src, VarType::Bool)?.simplify())
            }
        })
    }

    /// `swipe-open`: a finger that comes from the edge of the window pulls it
    /// in. That sets to true what `@close` sets to false.
    fn pull(&self, node: XNode, place: Place, copied: bool) -> Result<Option<Pull>, Error> {
        let key = "swipe-open";
        let Some(allowed) = self.holds(node, key)?.filter(|e| *e != Expr::Bool(false)) else {
            return Ok(None);
        };
        if !matches!(place, Place::Left | Place::Right) || copied {
            return Err(self.err(node, "swipe-open is for an overlay with position=\"left\" or \"right\", outside of a v-for: a finger from that edge pulls it in"));
        }
        let close = self.raw(node, "@close").unwrap_or_default();
        let steps = split_top(&close, ';');
        let mut steps = steps.iter().filter_map(|s| assignment(s.trim()));
        let Some((var, ..)) = steps.find(|(_, op, to)| op == "=" && to.trim() == "false") else {
            return Err(self.err(
                node,
                "swipe-open sets to true what @close sets to false: @close=\"ui.nav = false\"",
            ));
        };
        let read = self.writer(node, key, var)?.1;
        let open = self.expr_src(node, key, &read, VarType::Bool)?;
        let action = self.action(node, key, &format!("{var} = true"))?;
        Ok(Some(Pull {
            open,
            allowed,
            action,
        }))
    }

    /// `timeout`: a number, or what it is worked out from, with `restart`.
    fn timeout(&self, node: XNode) -> Result<(f32, Option<(Expr, Expr)>), Error> {
        let number = |key: &str| match self.raw(node, key) {
            None => Ok(None),
            Some(v) => {
                let src = binding(&v).unwrap_or(&v);
                let e = self.expr_src(node, key, src, VarType::F32)?.simplify();
                Ok(Some(e))
            }
        };
        let restart = number("restart")?.filter(|e| !matches!(e, Expr::Num(_)));
        match (number("timeout")?, restart) {
            (None, _) if self.has(node, "restart") => Err(self.err(
                node,
                "restart is for an overlay with a timeout: that starts again when it changes",
            )),
            (None, _) => Ok((0.0, None)),
            (Some(Expr::Num(n)), _) if n < 0.0 => Err(self.err(node, "timeout cannot be negative")),
            (Some(Expr::Num(n)), None) => Ok((n, None)),
            (Some(Expr::Num(0.0)), _) => Ok((0.0, None)),
            (Some(e), again) => Ok((0.0, Some((e, again.unwrap_or(Expr::Num(0.0)))))),
        }
    }

    /// Box `b` is an item that opens a menu of its own: with a click, and the
    /// engine does the same when the pointer rests on it. While that is
    /// `open`, it looks as if the pointer were on it.
    fn opens_submenu(
        &mut self,
        node: XNode,
        b: usize,
        open: &Expr,
        opens: Action,
    ) -> Result<(), Error> {
        let item = &mut self.boxes[b];
        if item.action.is_some() {
            return Err(self.err(node, "a click on an item with a submenu opens that, so the item has no @click; the items in the submenu do"));
        }
        let Some((hover, _)) = item
            .interact
            .as_ref()
            .map(|i| i.hover_bg.unwrap_or(item.bg))
        else {
            return Err(self.err(node, "submenu goes in an element that reacts to the pointer, like one with hover:bg-surface-2"));
        };
        item.action = Some(opens);
        let own = item.bind_bg.take().unwrap_or(Expr::Color(item.bg.0));
        item.bind_bg = Some(Expr::If(
            Box::new(open.clone()),
            Box::new(Expr::Color(hover)),
            Box::new(own),
        ));
        let aria = item.aria.get_or_insert_with(Default::default);
        if !aria.fields.iter().any(|(f, ..)| *f == "expanded") {
            aria.fields.push(("expanded", VarType::Bool, open.clone()));
        }
        Ok(())
    }

    /// `backdrop-submits`: while it holds, a click on the backdrop, box `b`,
    /// submits the form in the overlay, the first from `form` on, and doesn't
    /// close it.
    fn submit_outside(&mut self, node: XNode, b: usize, form: usize) -> Result<(), Error> {
        let key = "backdrop-submits";
        let on = match self.raw(node, key).as_deref() {
            None | Some("false") => return Ok(()),
            Some("" | "true") => Expr::Bool(true),
            Some(v) => {
                let src = binding(v).unwrap_or(v);
                self.expr_src(node, key, src, VarType::Bool)?.simplify()
            }
        };
        if on == Expr::Bool(false) {
            return Ok(());
        }
        if form == self.forms.len() {
            return Err(self.err(
                node,
                "backdrop-submits is for an <overlay> with a <form> in it",
            ));
        }
        let Some(own) = self.boxes[b].action.take() else {
            return Err(self.err(node, "backdrop-submits needs @close, for when it isn't one"));
        };
        let mut a = self.asks_form(None, form, "Submit");
        a.steps.insert(0, Step::When(on.clone(), 1));
        a.steps.push(Step::StopIf(on));
        a.steps.extend(own.steps);
        a.list = a.list.or(own.list);
        a.row |= own.row || self.per_row(&a.steps);
        self.boxes[b].action = Some(a);
        Ok(())
    }

    /// `close`, doing nothing while one of the attributes `keys` holds.
    fn unless(&self, node: XNode, close: &Action, keys: &[&str]) -> Result<Action, Error> {
        let mut a = close.clone();
        for key in keys {
            let held = match self.raw(node, key).as_deref() {
                None | Some("false") => continue,
                Some("" | "true") => Expr::Bool(true),
                Some(v) => {
                    let src = binding(v).unwrap_or(v);
                    self.expr_src(node, key, src, VarType::Bool)?.simplify()
                }
            };
            match held {
                Expr::Bool(false) => continue,
                Expr::Bool(true) => a.steps.clear(),
                held => a.steps.insert(0, Step::StopIf(held)),
            }
            a.row |= self.per_row(&a.steps);
            a.list = a.list.or(self.alias.as_ref().map(|a| a.list));
            // Its own handler: the same call elsewhere always runs.
            a.id = self.handler_id();
        }
        Ok(a)
    }

    /// Whether the overlay has the bare attribute `key`, or a fixed `true`.
    pub(super) fn fixed_flag(&self, node: XNode, key: &str) -> Result<bool, Error> {
        match self.raw(node, key).as_deref() {
            None | Some("false") => Ok(false),
            Some("" | "true") => Ok(true),
            Some(v) if binding(v).is_some() => Err(self.err(node, self.must_be_fixed(key, v))),
            Some(v) => Err(self.err(
                node,
                format!("{key} takes no value (or true/false), not '{v}'"),
            )),
        }
    }
}
