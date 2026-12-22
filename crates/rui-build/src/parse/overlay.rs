//! `<overlay>`: dialogs, drawers, menus and tooltips drawn above the page.

use super::*;

impl<'a, 'input> Ctx<'a, 'input> {
    /// `<overlay v-if="ui.open" position="center" @close="ui.open = false">`:
    /// its one element is drawn above the page, placed against the window
    /// (or under its parent, for `position="anchor"`), over a backdrop that
    /// runs `@close` when clicked; Esc runs it too.
    pub(super) fn overlay(
        &mut self,
        node: XNode<'a, 'input>,
        clip: Option<usize>,
    ) -> Result<(), Error> {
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
                "key",
            ]
            .contains(&base);
            if !ok {
                return Err(self.err(node, format!("unknown attribute '{}' on <overlay>; it takes v-if, position, backdrop, @close, auto-close, passive and hover", a.name)));
            }
        }
        if self.alias.is_some() {
            return Err(self.err(
                node,
                "an <overlay> can't be inside v-for; put it beside the list",
            ));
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
            p if binding(p).is_some() => return Err(self.err(node, self.must_be_fixed("position", p))),
            p => return Err(self.err(node, format!("position '{p}' is not one of center, top, bottom, left, right, top-right, bottom-right, anchor, anchor-top"))),
        };
        let anchored = matches!(place, Place::Anchor | Place::AnchorTop);
        let hover = self.has(node, "hover");
        if hover && (!anchored || self.has(node, "@close") || self.has(node, "auto-close")) {
            return Err(self.err(node, "a hover overlay (a tooltip) is placed at its parent, position=\"anchor\" or \"anchor-top\", and has no @close or auto-close"));
        }
        // A toast: only what it shows takes clicks.
        let passive = self.has(node, "passive");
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
        let show = if self.has(node, "v-if") {
            Some(self.cond(node, "v-if")?)
        } else {
            None
        };
        let close = match self.raw(node, "@close") {
            Some(src) => Some(self.action(node, "@close", &src)?),
            None => None,
        };
        let backdrop_color = match self.raw(node, "backdrop") {
            Some(v) => self.color(node, &v)?,
            None if anchored
                || passive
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
        let (b0, t0) = (self.boxes.len(), self.texts.len());
        self.boxes.push(GenBox {
            id: None,
            bg: (backdrop_color, backdrop_color),
            radius: 0.0,
            shadow: Shadow::default(),
            border: (0.0, [0.0; 4]),
            transition: 0.0,
            bind_bg: None,
            bind_border: None,
            bind_radius: None,
            // Catches every click outside the content, so the page under it can't be used.
            interact: (!hover && !passive).then(|| Interact {
                hover_bg: None,
                press_bg: None,
                hover_shadow: None,
                hover_border: None,
                hover_scale: 1.0,
                press_scale: 1.0,
                hover_lift: 0.0,
                ripple: None,
                boxes: (b0, b0 + 1),
                texts: (t0, t0),
            }),
            action: close.clone().filter(|_| !passive),
            drag: None,
            image: None,
            input: None,
            in_list: false,
            copy: false,
        });
        let auto = self.has(node, "auto-close");
        if auto {
            let Some(c) = &close else {
                return Err(self.err(node, "auto-close needs @close, to know how to close it"));
            };
            self.auto_close.push(c.clone());
        }
        let flow = Flow {
            row: false,
            gap: 0.0,
            align: Align::Start,
        };
        // A menu in a joined group keeps its own corners.
        let joined = self.child_radius.take();
        let r = self.node(content, None, flow);
        self.child_radius = joined;
        if auto {
            self.auto_close.pop();
        }
        let content = r?;
        self.overlays.push(Overlay {
            node: content,
            backdrop: b0,
            boxes: (b0, self.boxes.len()),
            texts: (t0, self.texts.len()),
            show,
            close,
            place,
            anchor,
            hover,
            passive,
            auto_close: auto,
        });
        Ok(())
    }
}
