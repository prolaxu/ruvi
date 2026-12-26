//! Popups in the rows of a `v-for`: their boxes and labels are not copied
//! with the row's. There is one of each, set apart while the row is parsed
//! and put after the list, that shows the row that has it open.

use super::*;

/// What is parsed apart: its own boxes and labels, numbered from 0.
pub(super) struct Apart {
    boxes: Vec<GenBox>,
    texts: Vec<GenText>,
    scrolls: Vec<ScrollArea>,
    clips: Vec<(usize, usize)>,
    pub(super) overlays: Vec<Overlay>,
    /// The text boxes in it.
    inputs: (usize, usize),
}

/// What is around something parsed apart, to go back to.
pub(super) struct Around {
    boxes: Vec<GenBox>,
    texts: Vec<GenText>,
    scrolls: Vec<ScrollArea>,
    clips: Vec<(usize, usize)>,
    overlays: Vec<Overlay>,
    apart: Vec<Apart>,
    base: usize,
    room: usize,
    row_box: usize,
    inputs: usize,
}

impl Ctx<'_, '_> {
    /// How many `v-for`s what is parsed now is in.
    fn depth(&self) -> usize {
        self.outer.len() + usize::from(self.alias.is_some())
    }

    /// Whether what is parsed now is copied for each row of a list.
    pub(super) fn is_copied(&self) -> bool {
        self.depth() > self.base
    }

    pub(super) fn set_apart(&mut self) -> Around {
        use std::mem::take;
        let depth = self.depth();
        Around {
            boxes: take(&mut self.boxes),
            texts: take(&mut self.texts),
            scrolls: take(&mut self.scrolls),
            clips: take(&mut self.clips),
            overlays: take(&mut self.overlays),
            apart: take(&mut self.apart),
            base: std::mem::replace(&mut self.base, depth),
            room: std::mem::replace(&mut self.room, 1),
            row_box: take(&mut self.row_box),
            inputs: self.inputs.len(),
        }
    }

    /// Goes back to `around`, keeping what was parsed since.
    pub(super) fn go_back(&mut self, around: Around) {
        let mut done = Apart {
            boxes: std::mem::replace(&mut self.boxes, around.boxes),
            texts: std::mem::replace(&mut self.texts, around.texts),
            scrolls: std::mem::replace(&mut self.scrolls, around.scrolls),
            clips: std::mem::replace(&mut self.clips, around.clips),
            overlays: std::mem::replace(&mut self.overlays, around.overlays),
            inputs: (around.inputs, self.inputs.len()),
        };
        // Its state is its row's: written with it, and without a name in Rust.
        done.boxes.iter_mut().for_each(|b| b.in_list = true);
        done.texts.iter_mut().for_each(|t| t.in_list = true);
        self.apart = around.apart;
        self.apart.push(done);
        self.base = around.base;
        self.room = around.room;
        self.row_box = around.row_box;
    }

    /// After a list: puts what was set apart in its rows here, unless this
    /// is itself in a row.
    pub(super) fn attach(&mut self) {
        if self.is_copied() {
            return;
        }
        for mut p in std::mem::take(&mut self.apart) {
            let by = (self.boxes.len(), self.texts.len());
            for b in &mut p.boxes {
                if let Stay::Sticky {
                    within: Some(w), ..
                } = &mut b.stay
                {
                    *w += by.0;
                }
                (b.subtree.0, b.subtree.1) = moved(b.subtree, by);
                if let Some(it) = &mut b.interact {
                    (it.boxes, it.texts) = moved((it.boxes, it.texts), by);
                }
            }
            for t in &mut p.texts {
                t.clip_box = t.clip_box.map(|c| c + by.0);
            }
            for a in &mut p.scrolls {
                a.index += by.0;
                (a.boxes, a.texts) = moved((a.boxes, a.texts), by);
            }
            for c in &mut p.clips {
                *c = (c.0 + by.0, c.1 + by.0);
            }
            for o in &mut p.overlays {
                // The first is placed against something in the row.
                if o.backdrop > 0 {
                    o.anchor = o.anchor.map(|a| a + by.0);
                }
                o.backdrop += by.0;
                o.focus = o.focus.map(|f| f + by.0);
                (o.boxes, o.texts) = moved((o.boxes, o.texts), by);
                move_node(&mut o.node, by);
            }
            for i in &mut self.inputs[p.inputs.0..p.inputs.1] {
                i.label = i.label.map(|l| l + by.1);
            }
            self.boxes.append(&mut p.boxes);
            self.texts.append(&mut p.texts);
            self.scrolls.append(&mut p.scrolls);
            self.clips.append(&mut p.clips);
            self.overlays.append(&mut p.overlays);
        }
    }
}

type Range = (usize, usize);

fn moved((boxes, texts): (Range, Range), by: Range) -> (Range, Range) {
    (
        (boxes.0 + by.0, boxes.1 + by.0),
        (texts.0 + by.1, texts.1 + by.1),
    )
}

fn move_node(n: &mut Node, by: Range) {
    (n.boxes, n.texts) = moved((n.boxes, n.texts), by);
    match &mut n.kind {
        NodeKind::Text(t) => *t += by.1,
        NodeKind::List(l) => {
            (l.slot_boxes, l.slot_texts) = moved((l.slot_boxes, l.slot_texts), by);
            move_node(&mut l.item, by);
        }
        NodeKind::Container(c) => {
            c.box_index = c.box_index.map(|b| b + by.0);
            c.children.iter_mut().for_each(|c| move_node(c, by));
        }
    }
    n.alts.iter_mut().for_each(|(_, a)| move_node(a, by));
}
