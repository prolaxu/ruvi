//! The tables `ruvi-build` generates about a UI: what is clickable, animated,
//! repeated, scrolled or drawn on top. The runtime never changes them.

/// Build-time facts about a UI that the runtime needs for interaction.
#[derive(Debug)]
pub struct Meta {
    /// `id` of each box, by box index.
    pub box_ids: &'static [Option<&'static str>],
    /// Transition time of each box in seconds; 0 snaps.
    pub transitions: &'static [f32],
    /// Boxes with hover or press styles, in document order.
    pub interactive: &'static [Interactive],
    /// sRGB color of the keyboard focus ring.
    pub focus_color: [f32; 4],
    /// Where each `<list>`'s slots are among the boxes.
    pub lists: &'static [ListMeta],
    /// Overlays: drawn above the page and hit first, in order.
    pub layers: &'static [Layer],
    /// Boxes placed by `left` and `top`, which can cover what comes before
    /// them.
    pub raised: &'static [Raised],
    /// Elements drawn away from where the layout puts them.
    pub stays: &'static [Stay],
    /// Elements drawn over what comes after them.
    pub lifts: &'static [Lift],
    /// Where the pointer has a shape of its own.
    pub cursors: &'static [Pointing],
    /// Who is told when something scrolls, changes size or comes into view.
    pub watches: &'static [Watch],
    /// `<img>` boxes.
    pub images: &'static [crate::ImageMeta],
    /// `<scroll>` areas.
    pub scrolls: &'static [ScrollArea],
    /// `overflow-hidden` boxes.
    pub clips: &'static [ClipBox],
    /// Boxes with a `role` or `aria-*`.
    pub aria: &'static [crate::AriaMeta],
    /// Boxes with an opacity or an animation.
    pub effects: &'static [Effect],
    /// The color tokens, their modes, and the app's own fonts.
    pub theme: &'static crate::theme::Theme,
}

/// A box that fades or moves with everything in it.
#[derive(Clone, Debug)]
pub struct Effect {
    pub index: usize,
    /// Its subtree, itself included.
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
    pub animate: Option<Animate>,
    /// How many seconds it is behind the others.
    pub late: f32,
    /// Where its `arc` starts, in turns from the top, and whether it goes back
    /// from there.
    pub arc_from: f32,
    pub arc_back: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animate {
    /// Turns its `arc`.
    Spin,
    /// Fades out and in.
    Pulse,
    /// Gets small and faint, and back.
    Beat,
    /// Gets low and high again, from its middle.
    Stretch,
    /// Grows from nothing and fades on the way.
    Ping,
    /// As wide as there is time left until the overlay it is in closes.
    Timeout,
}

/// A box placed by `left` and `top`: its subtree, itself first.
#[derive(Debug)]
pub struct Raised {
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
}

/// An element that is not drawn where the layout puts it, with all in it.
#[derive(Debug)]
pub struct Stay {
    pub index: usize,
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
    /// The list it is in the first row of: every row has a copy.
    pub list: Option<usize>,
    /// `translate-x`, `translate-y` and `scale`: the layout leaves in its clip
    /// rect how far right and down, and how many hundredths bigger.
    pub moves: bool,
    pub how: How,
}

/// What an element does when what it is in scrolls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    /// It goes with it.
    Moved,
    /// `fixed`: it keeps its place in what the `<scroll>` around it, or the
    /// window, shows. The layout leaves that place in its clip rect.
    Fixed,
    /// `sticky`: it stops so far from the top or the bottom of that, or from
    /// the left of one that goes `sideways`, as long as the box `within` (and
    /// the list that one is in) is there. With `asks`, the layout leaves in
    /// its clip rect how much further from the left and the top.
    Sticky {
        left: Option<f32>,
        top: Option<f32>,
        bottom: Option<f32>,
        within: Option<(usize, Option<usize>)>,
        asks: bool,
    },
}

/// An element with a `z`, or one that stays when others scroll: it is drawn
/// after what is around it. One with more `z` comes later.
#[derive(Debug)]
pub struct Lift {
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
    pub list: Option<usize>,
    pub z: u16,
}

/// `cursor-grab`: the pointer's shape over an element and what is in it.
#[derive(Debug)]
pub struct Pointing {
    pub boxes: (usize, usize),
    pub list: Option<usize>,
    pub icon: winit::window::CursorIcon,
}

/// `@scroll`, `@resize`, `@drop-files` and the like on a box.
#[derive(Debug)]
pub struct Watch {
    pub index: usize,
    /// Behind the last box in it.
    pub end: usize,
    pub list: Option<usize>,
    /// What [`crate::View::notice`] knows it by.
    pub id: &'static str,
    pub what: Watches,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Watches {
    Scroll,
    Resize,
    Visible,
    /// The pointer comes onto it, and leaves it.
    Enter,
    Leave,
    /// Files are dropped on it, or chosen for it. [`crate::__dropped`] has them.
    DropFiles,
    /// Files are held over the window, where it could get them.
    DragFiles,
    /// The wheel turns over it.
    Wheel,
    /// The keyboard comes to it, or to something in it, and leaves it.
    Focus,
    Blur,
    /// [`crate::loading`] or [`crate::loading_bar`] was called.
    Loading,
    /// Some time went by while it can be seen. [`crate::__wait`] has how much
    /// it waits for.
    Timer,
    /// It is dragged, or swiped over, one of these ways: 1 is left, 2 right,
    /// 4 up and 8 down. A pan with 16 ([`Watches::EDGE`]) waits until what it
    /// is in is scrolled as far as it goes that way.
    Pan(u8),
    Swipe(u8),
    /// It is pressed for so many milliseconds.
    Hold(u32),
    /// Its `@click` runs again and again while it is pressed.
    Repeat,
    /// `@dblclick`.
    Double,
}

impl Watches {
    #[doc(hidden)]
    pub const EDGE: u8 = 16;
}

/// An `overflow-hidden` box: the boxes after it, up to `end`, are cut off at
/// its rounded edge.
#[derive(Debug)]
pub struct ClipBox {
    pub index: usize,
    pub end: usize,
    /// The labels in it, if some of them move in it: in a `<scroll>`, or in what
    /// is `sticky`. The layout clips the others.
    pub texts: (usize, usize),
    /// The list it is in the first row of: every row has a copy.
    pub list: Option<usize>,
}

/// A `<scroll>` box and the boxes and labels that scroll inside it.
#[derive(Debug)]
pub struct ScrollArea {
    pub index: usize,
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
    /// As tall as its content up to a limit (`max-h-…`): nothing to cut off
    /// until that is reached, so shadows at its edge show.
    pub hugs: bool,
    /// It scrolls left and right instead of up and down.
    pub sideways: bool,
}

/// An `<overlay>`'s boxes and labels. Its first box is the backdrop; while
/// that has a size the layer is open and, unless it is `passive` or a
/// tooltip, takes every click.
#[derive(Debug, PartialEq)]
pub struct Layer {
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
    /// Placed against the window, so page scrolling doesn't move it.
    pub fixed: bool,
    /// Placed against its parent (a menu or tooltip), which it moves with.
    pub anchored: bool,
    /// A tooltip: shown only while the pointer is over this box.
    pub hover: Option<usize>,
    /// How many milliseconds one waits before it shows, and before it goes.
    pub delay: (u32, u32),
    /// For one: it also shows while `View::pinned` says so.
    pub pins: bool,
    /// For one: that box and what is in it.
    pub host: (usize, usize),
    /// In the rows of a list: `View::open_row` is the one it shows. For one
    /// placed against something in the row, that is in this list
    /// (`Meta::lists` index), and `hover` and `host` are in its first row.
    pub rows: bool,
    pub list: Option<usize>,
    /// A toast: the page and overlays under it stay usable.
    pub passive: bool,
    /// A menu: a click anywhere inside it closes it, like one on the backdrop.
    pub auto_close: bool,
    /// The menu of an item, `host.0`, in the menu around it. That stays in
    /// use, and closing it is `View::close`.
    pub submenu: bool,
    /// Closes by itself after this many seconds; 0 stays open, and less asks
    /// `View::timeout`.
    pub timeout: f32,
    /// The text box in it with `autofocus`: gets the keyboard when it opens.
    pub focus: Option<usize>,
    /// It has an `@open` or `@closed`, for `View::turned`.
    pub tells: bool,
    /// A finger moves it in and out of the window at this side, as far as
    /// `View::slides` allows it.
    pub side: Option<Side>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Layer {
    /// Whether box `i` is part of this overlay.
    pub fn has_box(&self, i: usize) -> bool {
        (self.boxes.0..self.boxes.1).contains(&i)
    }

    /// Whether label `i` is part of this overlay.
    pub fn has_text(&self, i: usize) -> bool {
        (self.texts.0..self.texts.1).contains(&i)
    }
}

/// The boxes of a `<list>`: `max` slots of `stride` boxes from `first_box`.
#[derive(Debug)]
pub struct ListMeta {
    pub first_box: usize,
    pub stride: usize,
    /// The first slot's first label, and how many labels each has.
    pub first_text: usize,
    pub texts: usize,
    pub max: usize,
    /// A virtual list: the distance from one row to the next. 0 otherwise.
    pub pitch: f32,
    /// One whose rows differ in height: `View::rows` has them.
    pub uneven: bool,
    /// A list inside another list's rows (nested `v-for`): the outer list.
    /// `first_box` is then in the outer list's first row, and each outer
    /// row has its own copy of this list.
    pub parent: Option<usize>,
}

impl Meta {
    /// The same box as `index` in the first row of every list it is in, and
    /// the innermost of those lists with the number of the row that `index`
    /// is in: over all the rows around it, outer row `o`, inner row `j` is
    /// `o * max + j`.
    pub fn home(&self, index: usize) -> (usize, Option<(usize, usize)>) {
        let (mut at, mut found) = (index, None);
        // A list comes after the one it is in.
        for (k, l) in self.lists.iter().enumerate() {
            let end = l.first_box + l.stride * l.max;
            if l.parent != found.map(|(k, _)| k) || !(l.first_box..end).contains(&at) {
                continue;
            }
            let row = (at - l.first_box) / l.stride;
            at -= row * l.stride;
            let around = found.map_or(0, |(_, n)| n);
            found = Some((k, around * l.max + row));
        }
        (at, found)
    }

    /// The list (by `lists` index) and row number of box `index`, see `home`.
    pub fn slot_of(&self, index: usize) -> Option<(usize, usize)> {
        self.home(index).1
    }

    /// The number of the item in row `n` of `list`: further on when the
    /// outermost list around it is a virtual one that has been scrolled.
    pub fn row<V: crate::View + ?Sized>(&self, view: &V, list: usize, n: usize) -> usize {
        let (mut top, mut under) = (list, 1);
        while let Some(p) = self.lists[top].parent {
            under *= self.lists[top].max;
            top = p;
        }
        n + view.window(top) * under
    }

    /// How many rows `list` has in each row of the outermost list around it
    /// that is not in the same overlay, all in all.
    pub fn rows_in(&self, list: usize) -> usize {
        let l = &self.lists[list];
        l.max * l.parent.map_or(1, |p| self.rows_in(p))
    }

    /// How far from `list`'s first row each of its rows is, in boxes and in
    /// labels; no list is one row.
    pub fn shifts(&self, list: Option<usize>) -> Vec<(usize, usize)> {
        let Some(l) = list.and_then(|l| self.lists.get(l)) else {
            return vec![(0, 0)];
        };
        let around = self.shifts(l.parent);
        let rows = |(b, t)| (0..l.max).map(move |r| (b + r * l.stride, t + r * l.texts));
        around.into_iter().flat_map(rows).collect()
    }

    /// Box `index` (in the first row of `list`, if any) and its copies in
    /// every row.
    pub fn copies(&self, index: usize, list: Option<usize>) -> Vec<usize> {
        let shifts = self.shifts(list).into_iter();
        shifts.map(|(b, _)| index + b).collect()
    }
}

/// A drop shadow: offset, blur and sRGB color.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shadow {
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub color: [f32; 4],
}

/// How one box reacts to the pointer and keyboard.
#[derive(Clone, Debug)]
pub struct Interactive {
    /// Clicks report this; boxes with an id are also reachable with Tab.
    pub id: Option<&'static str>,
    /// Index of the box itself.
    pub index: usize,
    /// Box and label index ranges of its subtree (itself included), which
    /// scale and lift with it.
    pub boxes: (usize, usize),
    pub texts: (usize, usize),
    pub hover_bg: Option<([f32; 4], [f32; 4])>,
    pub press_bg: Option<([f32; 4], [f32; 4])>,
    pub hover_shadow: Option<Shadow>,
    pub hover_border: Option<[f32; 4]>,
    /// The color its labels take.
    pub hover_text: Option<[f32; 4]>,
    /// How much of it all still shows, from 0 to 1.
    pub hover_opacity: f32,
    pub hover_scale: f32,
    pub press_scale: f32,
    /// Pixels the subtree rises while hovered.
    pub hover_lift: f32,
    /// Ripple color, or `None` for no ripple.
    pub ripple: Option<[f32; 4]>,
    /// Seconds for hover changes.
    pub transition: f32,
    /// It has `@drag`: pressing it captures the pointer, and every move
    /// reports where the pointer is across it.
    pub drag: bool,
    /// How many boxes before it the one the drag is measured across is:
    /// 0 for itself, more for `@drag.parent`.
    pub drag_back: usize,
    /// A `v-model` text box: pressing it places the caret.
    pub edit: bool,
    /// For one: it takes several lines, and the label that shows its text.
    pub multiline: bool,
    pub value: Option<usize>,
    /// Id of its `@keydown` handlers: keys pressed on it or on what is in it.
    pub keys: Option<&'static str>,
    /// Id of its `@contextmenu` handler: a right click on it.
    pub context: Option<&'static str>,
}

impl Interactive {
    /// It only listens (`@keydown`, `@contextmenu`): it doesn't take the
    /// pointer from what is under it.
    pub(crate) fn listens(&self) -> bool {
        (self.keys.is_some() || self.context.is_some())
            && self.id.is_none()
            && self.hover_bg.is_none()
            && self.press_bg.is_none()
            && self.hover_shadow.is_none()
            && self.hover_border.is_none()
            && self.hover_text.is_none()
            && self.hover_opacity == 1.0
            && self.ripple.is_none()
            && (self.hover_scale, self.press_scale, self.hover_lift) == (1.0, 1.0, 0.0)
    }
}
