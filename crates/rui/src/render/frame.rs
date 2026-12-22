//! One frame to draw, and the order its boxes are painted in.

use super::{BoxInstance, TextLabel};
use crate::Layer;

/// Everything on screen, in window coordinates. `boxes` and `texts` keep the
/// indexes the generated code gave them; what the runtime adds is apart.
#[derive(Default)]
pub(crate) struct Frame {
    pub boxes: Vec<BoxInstance>,
    pub texts: Vec<TextLabel>,
    /// Ripples, focus ring and area scrollbars, sorted by `after`.
    pub extras: Vec<Extra>,
    /// The caret and selection.
    pub marks: Vec<BoxInstance>,
    /// `marks` belong to an overlay, not the page.
    pub marks_on_top: bool,
}

/// A box the runtime adds, painted right after box `after`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Extra {
    pub after: usize,
    pub instance: BoxInstance,
}

/// Takes the boxes in painting order, with their index; `None` for what the
/// runtime added.
type Put<'p> = &'p mut dyn FnMut(Option<usize>, &BoxInstance);

impl Frame {
    /// The page's boxes, bottom to top.
    pub fn paint_page(&self, layers: &[Layer], put: Put) {
        self.paint(0..self.boxes.len(), layers, put);
        if !self.marks_on_top {
            self.marks.iter().for_each(|m| put(None, m));
        }
    }

    /// The overlays' boxes, in order, above the page's boxes and labels.
    pub fn paint_overlays(&self, layers: &[Layer], put: Put) {
        for (k, l) in layers.iter().enumerate() {
            self.paint(l.boxes.0..l.boxes.1, &layers[k + 1..], put);
        }
        if self.marks_on_top {
            self.marks.iter().for_each(|m| put(None, m));
        }
    }

    /// The boxes in `range` that are not in an overlay `above`, each followed
    /// by its extras.
    fn paint(&self, range: std::ops::Range<usize>, above: &[Layer], put: Put) {
        let mut extras = &self.extras[self.extras.partition_point(|e| e.after < range.start)..];
        for i in range {
            let Some(b) = self.boxes.get(i) else { break };
            let (own, rest) = extras.split_at(extras.partition_point(|e| e.after == i));
            extras = rest;
            if above.iter().any(|l| l.has_box(i)) {
                continue;
            }
            put(Some(i), b);
            own.iter().for_each(|e| put(None, &e.instance));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(boxes: (usize, usize)) -> Layer {
        Layer {
            boxes,
            texts: (0, 0),
            fixed: true,
            anchored: false,
            hover: None,
            passive: false,
            auto_close: false,
            timeout: 0.0,
        }
    }

    /// Boxes and extras in painting order; an extra is its tag, negative.
    fn order(frame: &Frame, layers: &[Layer]) -> (Vec<i32>, Vec<i32>) {
        let paint = |f: &dyn Fn(Put)| {
            let mut out = Vec::new();
            f(&mut |i, b| out.push(i.map_or(-(b.rect[0] as i32), |i| i as i32)));
            out
        };
        (
            paint(&|put| frame.paint_page(layers, put)),
            paint(&|put| frame.paint_overlays(layers, put)),
        )
    }

    fn tagged(tag: f32) -> BoxInstance {
        BoxInstance {
            rect: [tag, 0.0, 1.0, 1.0],
            ..Default::default()
        }
    }

    #[test]
    fn overlays_and_extras_paint_in_order() {
        let extra = |after, tag| Extra {
            after,
            instance: tagged(tag),
        };
        let mut f = Frame {
            boxes: vec![BoxInstance::default(); 7],
            extras: vec![extra(0, 10.0), extra(3, 13.0), extra(6, 16.0)],
            marks: vec![tagged(99.0)],
            ..Default::default()
        };
        // Boxes 2..6 are a dialog, and 4..6 a menu inside it.
        let layers = [layer((2, 6)), layer((4, 6))];
        let (page, top) = order(&f, &layers);
        assert_eq!(page, [0, -10, 1, 6, -16, -99]);
        assert_eq!(top, [2, 3, -13, 4, 5], "the menu once, above the dialog");

        f.marks_on_top = true;
        let (page, top) = order(&f, &layers);
        assert!(!page.contains(&-99) && top.last() == Some(&-99));
    }
}
