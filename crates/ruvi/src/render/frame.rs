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
    /// The overlay `marks` belong to, or the page.
    pub marks_in: Option<usize>,
    /// What the dev tools outline, above everything.
    pub outlines: Vec<BoxInstance>,
}

/// A box the runtime adds, painted right after box `after`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Extra {
    pub after: usize,
    pub instance: BoxInstance,
}

/// A step of painting a frame.
pub(crate) enum Paint<'a> {
    /// A box, with its index; `None` for what the runtime added.
    Box(Option<usize>, &'a BoxInstance),
    /// The labels of the page, or of an overlay.
    Labels(Option<usize>),
}

impl Frame {
    /// Everything, bottom to top: the page and its labels, then each overlay
    /// and its labels.
    pub fn paint<'a>(&'a self, layers: &[Layer], put: &mut dyn FnMut(Paint<'a>)) {
        let page = (None, 0..self.boxes.len(), layers);
        let over = layers.iter().enumerate();
        let over = over.map(|(k, l)| (Some(k), l.boxes.0..l.boxes.1, &layers[k + 1..]));
        for (layer, range, above) in std::iter::once(page).chain(over) {
            self.paint_range(range, above, put);
            if self.marks_in == layer {
                self.marks.iter().for_each(|m| put(Paint::Box(None, m)));
            }
            put(Paint::Labels(layer));
        }
        self.outlines.iter().for_each(|m| put(Paint::Box(None, m)));
    }

    /// The boxes in `range` that are not in an overlay `above`, each followed
    /// by its extras.
    fn paint_range<'a>(
        &'a self,
        range: std::ops::Range<usize>,
        above: &[Layer],
        put: &mut dyn FnMut(Paint<'a>),
    ) {
        let mut extras = &self.extras[self.extras.partition_point(|e| e.after < range.start)..];
        for i in range {
            let Some(b) = self.boxes.get(i) else { break };
            let (own, rest) = extras.split_at(extras.partition_point(|e| e.after == i));
            extras = rest;
            if above.iter().any(|l| l.has_box(i)) {
                continue;
            }
            put(Paint::Box(Some(i), b));
            own.iter().for_each(|e| put(Paint::Box(None, &e.instance)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(boxes: (usize, usize)) -> Layer {
        Layer {
            host: (0, 0),
            boxes,
            texts: (0, 0),
            fixed: true,
            anchored: false,
            hover: None,
            rows: false,
            list: None,
            passive: false,
            auto_close: false,
            timeout: 0.0,
            focus: None,
        }
    }

    /// Boxes, extras and labels in painting order: an extra is its tag,
    /// negative; labels are 1000, and 1001 on for the overlays'.
    fn order(frame: &Frame, layers: &[Layer]) -> Vec<i32> {
        let mut out = Vec::new();
        frame.paint(layers, &mut |p| {
            out.push(match p {
                Paint::Box(Some(i), _) => i as i32,
                Paint::Box(None, b) => -(b.rect[0] as i32),
                Paint::Labels(l) => 1000 + l.map_or(0, |l| l as i32 + 1),
            })
        });
        out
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
        assert_eq!(
            order(&f, &layers),
            [0, -10, 1, 6, -16, -99, 1000, 2, 3, -13, 1001, 4, 5, 1002],
            "the menu once, above the dialog and its labels"
        );

        f.marks_in = Some(1);
        assert_eq!(order(&f, &layers)[11..], [5, -99, 1002]);
    }
}
