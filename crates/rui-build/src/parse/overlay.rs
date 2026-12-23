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
        let r = self.overlay_in(node, clip);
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
                "auto-close",
                "hover",
                "passive",
                "timeout",
                "no-ripple",
                "no-animation",
                "key",
            ]
            .contains(&base)
                || ARIA_ATTRS.contains(&base);
            if !ok {
                return Err(self.err(node, format!("unknown attribute '{}' on <overlay>; it takes v-if, position, backdrop, @close, auto-close, timeout, passive, hover, role and aria-label", a.name)));
            }
        }
        let place = match self.raw(node, "position").as_deref().unwrap_or("center") {
            "center" => Place::Center,
            "top" => Place::Top,
            "bottom" => Place::Bottom,
            "left" => Place::Left,
            "right" => Place::Right,
            "top-right" => Place::TopRight,
            "bottom-right" => Place::BottomRight,
            "anchor" => Place::Anchor,
            "anchor-top" => Place::AnchorTop,
            "pointer" => Place::Pointer,
            "caret" => Place::Caret,
            p if binding(p).is_some() => return Err(self.err(node, self.must_be_fixed("position", p))),
            p => return Err(self.err(node, format!("position '{p}' is not one of center, top, bottom, left, right, top-right, bottom-right, anchor, anchor-top, pointer, caret"))),
        };
        let anchored = matches!(place, Place::Anchor | Place::AnchorTop);
        let hover = self.has(node, "hover");
        if hover && (!anchored || self.has(node, "@close") || self.has(node, "auto-close")) {
            return Err(self.err(node, "a hover overlay (a tooltip) is placed at its parent, position=\"anchor\" or \"anchor-top\", and has no @close or auto-close"));
        }
        // A toast: only what it shows takes clicks.
        // So are suggestions: typing goes on under them.
        let passive = self.has(node, "passive") || place == Place::Caret;
        if passive && (hover || self.has(node, "auto-close")) {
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
        let show = if self.has(node, "v-if") {
            Some(self.cond(node, "v-if")?)
        } else {
            None
        };
        let close = match self.raw(node, "@close") {
            Some(src) => Some(self.action(node, "@close", &src)?),
            None => None,
        };
        let timeout = match self.attr_number(node, "timeout")? {
            Some(t) if t > 0.0 && close.is_none() => {
                return Err(self.err(node, "timeout needs @close, to know how to close it"));
            }
            Some(t) => t.max(0.0),
            None => 0.0,
        };
        let backdrop_color = match self.raw(node, "backdrop") {
            Some(v) => self.color(node, &v)?,
            None if anchored
                || passive
                || place == Place::Pointer
                || matches!(place, Place::TopRight | Place::BottomRight) =>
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
            action: close.clone().filter(|_| !passive),
            aria: self.aria(node)?,
            origin: self.origin,
            ..GenBox::default()
        });
        let auto = self.has(node, "auto-close");
        if auto {
            let Some(c) = &close else {
                return Err(self.err(node, "auto-close needs @close, to know how to close it"));
            };
            self.auto_close.push(c.clone());
        }
        let flow = Flow::PLAIN;
        // A menu in a joined group keeps its own corners.
        let joined = self.child_radius.take();
        let r = self.node(content, None, flow);
        self.child_radius = joined;
        if auto {
            self.auto_close.pop();
        }
        let content = r?;
        self.boxes[b0].subtree = ((b0, self.boxes.len()), (t0, self.texts.len()));
        self.overlays.push(Overlay {
            node: content,
            backdrop: b0,
            boxes: (b0, self.boxes.len()),
            texts: (t0, self.texts.len()),
            show,
            close,
            list: self.alias.as_ref().map(|a| a.list),
            place,
            anchor,
            hover,
            passive,
            auto_close: auto,
            timeout,
        });
        if let Some(around) = around {
            self.go_back(around);
        }
        Ok(())
    }
}
