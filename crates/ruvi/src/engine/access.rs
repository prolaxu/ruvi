//! What a screen reader is told: a tree of the controls, texts and lists on
//! screen, and what it can do with them.
//!
//! Most of it is worked out. A box with `@click` is a button named by the
//! text in it, a `v-model` box a text field, a `v-for` a list. `role` and
//! `aria-*` say what can't be seen from that.

use super::*;
use crate::aria::{Aria, AriaMeta, Role};
use crate::testing::visible;
use crate::{edit, Interactive, Layer, NamedKey};
use accesskit::{
    Action, ActionData, ActionRequest, Affine, Invalid, Live, Node, NodeId, Rect, Role as Kind,
    TextDirection, TextPosition, TextSelection, Toggled, TreeId, TreeInfo, TreeUpdate,
};
use winit::keyboard::Key;

const ROOT: NodeId = NodeId(0);
// What a node is about, in the top bits of its id.
const BOX: u64 = 1;
const TEXT: u64 = 2;
const LIST: u64 = 3;
const ROW: u64 = 4;
const RUN: u64 = 5;

fn id(what: u64, index: usize, sub: usize) -> NodeId {
    NodeId(what << 56 | (index as u64) << 20 | sub as u64)
}

/// The other way round.
fn parts(id: NodeId) -> (u64, usize, usize) {
    let (index, sub) = (id.0 >> 20 & 0xF_FFFF_FFFF, id.0 & 0xF_FFFF);
    (id.0 >> 56, index as usize, sub as usize)
}

/// Something that can have others in it: where its boxes and texts are.
struct Holder {
    id: NodeId,
    boxes: (usize, usize),
    texts: (usize, usize),
    /// A list is around its rows, a row around its box.
    order: u8,
    is: Is,
}

enum Is {
    /// The box `index`, by its `Meta::interactive` entry, its `Meta::aria`
    /// one, or both.
    Box {
        index: usize,
        control: Option<usize>,
        aria: Aria,
        layer: Option<&'static Layer>,
    },
    List,
    Row,
}

/// A holder while what is in it is gathered.
struct Open {
    holder: usize,
    children: Vec<NodeId>,
    /// The texts directly in it.
    texts: Vec<usize>,
}

/// It is named by the text in it, which is then not read by itself.
fn named_by_text(role: Role) -> bool {
    use Role::*;
    matches!(
        role,
        Button
            | Link
            | Checkbox
            | Switch
            | Radio
            | Tab
            | MenuItem
            | Option
            | TreeItem
            | Heading
            | ColumnHeader
            | Combobox
            | Slider
            | Progressbar
            | Img
    )
}

fn kind(role: Role) -> Kind {
    match role {
        Role::Button => Kind::Button,
        Role::Link => Kind::Link,
        Role::Checkbox => Kind::CheckBox,
        Role::Switch => Kind::Switch,
        Role::Radio => Kind::RadioButton,
        Role::RadioGroup => Kind::RadioGroup,
        Role::Tab => Kind::Tab,
        Role::TabList => Kind::TabList,
        Role::TabPanel => Kind::TabPanel,
        Role::Menu => Kind::Menu,
        Role::MenuItem => Kind::MenuItem,
        Role::Combobox => Kind::ComboBox,
        Role::Listbox => Kind::ListBox,
        Role::Option => Kind::ListBoxOption,
        Role::Slider => Kind::Slider,
        Role::Progressbar => Kind::ProgressIndicator,
        Role::Dialog => Kind::Dialog,
        Role::AlertDialog => Kind::AlertDialog,
        Role::Alert => Kind::Alert,
        Role::Status => Kind::Status,
        Role::Tooltip => Kind::Tooltip,
        Role::Heading => Kind::Heading,
        Role::Img => Kind::Image,
        Role::List => Kind::List,
        Role::ListItem => Kind::ListItem,
        Role::Tree => Kind::Tree,
        Role::TreeItem => Kind::TreeItem,
        Role::Table => Kind::Table,
        Role::Row => Kind::Row,
        Role::Cell => Kind::Cell,
        Role::ColumnHeader => Kind::ColumnHeader,
        Role::Group => Kind::Group,
        Role::Toolbar => Kind::Toolbar,
        Role::Navigation => Kind::Navigation,
        Role::Search => Kind::Search,
        Role::Form => Kind::Form,
    }
}

fn holds(range: (usize, usize), i: usize) -> bool {
    (range.0..range.1).contains(&i)
}

impl<V: View> Engine<V> {
    /// The whole tree, as of the last frame. `scale`: pixels per logical one.
    pub fn access_tree(&mut self, title: &str, scale: f32, fonts: &mut dyn Fonts) -> TreeUpdate {
        // Asked before the first frame: the window, and the rest with that.
        let drawn = self.frame.boxes.len() == self.view.boxes().len()
            && self.frame.texts.len() == self.view.texts().len();
        self.redraw |= !drawn;
        let holders = match drawn {
            true => self.holders(),
            false => Vec::new(),
        };
        let mut nodes: Vec<(NodeId, Node)> = Vec::new();
        let mut root = Node::new(Kind::Window);
        root.set_label(title);
        root.set_transform(Affine::scale(f64::from(scale)));

        // Texts and holders in the order they were written: a box comes
        // before the first text in it.
        let texts = (0..self.view.texts().len()).filter(|&t| drawn && self.said(t));
        let mut order: Vec<_> = texts.map(|t| (t, 1, 0, 0, t)).collect();
        let keys = holders.iter().enumerate();
        order.extend(keys.map(|(k, h)| (h.texts.0, 0, h.boxes.0, h.order, k)));
        order.sort_unstable();

        let mut open: Vec<Open> = Vec::new();
        let mut top: Vec<NodeId> = Vec::new();
        for (_, is_text, _, _, k) in order {
            while let Some(last) = open.last() {
                let around = &holders[last.holder];
                let inside = match is_text {
                    1 => holds(around.texts, k),
                    _ => {
                        let h = &holders[k];
                        holds(around.boxes, h.boxes.0) && h.boxes.1 <= around.boxes.1
                    }
                };
                if inside {
                    break;
                }
                self.close(&holders, &mut open, &mut top, &mut nodes, fonts);
            }
            if is_text == 0 {
                open.push(Open {
                    holder: k,
                    children: Vec::new(),
                    texts: Vec::new(),
                });
                continue;
            }
            let absorbed = open.last().is_some_and(|o| {
                matches!(&holders[o.holder].is, Is::Box { control, aria, .. }
                    if self.edits(*control) || aria.role.is_some_and(named_by_text))
            });
            let node_id = id(TEXT, k, 0);
            match open.last_mut() {
                Some(o) => {
                    o.texts.push(k);
                    if !absorbed {
                        o.children.push(node_id);
                    }
                }
                None => top.push(node_id),
            }
            if !absorbed {
                nodes.push((node_id, self.label_node(k, fonts)));
            }
        }
        while !open.is_empty() {
            self.close(&holders, &mut open, &mut top, &mut nodes, fonts);
        }

        root.set_children(top);
        nodes.push((ROOT, root));
        let focus = match self.view.editing().is_some() {
            true => self.typing_in(),
            false => self.motion.focus,
        };
        let focus = focus.map(|k| id(BOX, self.view.meta().interactive[k].index, 0));
        let focus = focus.filter(|f| nodes.iter().any(|n| n.0 == *f));
        let mut info = TreeInfo::new(ROOT);
        info.toolkit_name = Some("ruvi".into());
        info.toolkit_version = Some(env!("CARGO_PKG_VERSION").into());
        TreeUpdate {
            nodes,
            tree: Some(info),
            tree_id: TreeId::ROOT,
            focus: focus.unwrap_or(ROOT),
        }
    }

    fn edits(&self, control: Option<usize>) -> bool {
        control.is_some_and(|k| self.view.meta().interactive[k].edit)
    }

    /// Whether label `t` is read: words, not an icon, and not under a dialog
    /// or in a tooltip (which names what it is for).
    fn said(&self, t: usize) -> bool {
        let text = &self.view.texts()[t];
        let layers = self.view.meta().layers;
        let top = self.top_layer();
        text.weight != 0
            && visible(text)
            && !layers.iter().any(|l| l.hover.is_some() && l.has_text(t))
            && (top.is_none_or(|l| l.has_text(t)) || self.toasts().any(|l| l.has_text(t)))
    }

    fn holders(&self) -> Vec<Holder> {
        let meta = self.view.meta();
        let shown = |i: usize| {
            let b = self.view.boxes().get(i);
            b.is_some_and(|b| b.rect[2] > 0.0 && b.rect[3] > 0.0) && self.reachable(i)
        };
        let mut out: Vec<Holder> = Vec::new();
        let mut at = std::collections::HashMap::new();
        let mut add = |out: &mut Vec<Holder>, index, boxes, texts| -> usize {
            *at.entry(index).or_insert_with(|| {
                out.push(Holder {
                    id: id(BOX, index, 0),
                    boxes,
                    texts,
                    order: 2,
                    is: Is::Box {
                        index,
                        control: None,
                        aria: Aria::default(),
                        layer: None,
                    },
                });
                out.len() - 1
            })
        };
        for l in meta.layers {
            if l.hover.is_some() || !shown(l.boxes.0) {
                continue;
            }
            let n = add(&mut out, l.boxes.0, l.boxes, l.texts);
            if let Is::Box { layer, aria, .. } = &mut out[n].is {
                *layer = Some(l);
                aria.role = (!l.passive).then_some(Role::Dialog);
            }
        }
        for a in meta.aria {
            for (b, t) in meta.shifts(a.list) {
                if !shown(a.index + b) {
                    continue;
                }
                let AriaMeta { boxes, texts, .. } = a;
                let (boxes, texts) = ((boxes.0 + b, boxes.1 + b), (texts.0 + t, texts.1 + t));
                let n = add(&mut out, a.index + b, boxes, texts);
                if let Is::Box { aria, .. } = &mut out[n].is {
                    let before = aria.role;
                    *aria = self.view.aria(a.index + b).unwrap_or_default();
                    aria.role = aria.role.or(before);
                }
            }
        }
        for (k, it) in meta.interactive.iter().enumerate() {
            let off = self.is_off(it.index);
            let backdrop = meta.layers.iter().any(|l| l.boxes.0 == it.index);
            if it.listens() || (it.id.is_none() && !off) || backdrop || !shown(it.index) {
                continue;
            }
            let n = add(&mut out, it.index, it.boxes, it.texts);
            if let Is::Box { control, aria, .. } = &mut out[n].is {
                *control = Some(k);
                if !it.edit && !it.drag {
                    aria.role.get_or_insert(Role::Button);
                }
            }
        }
        let own_role = |boxes: (usize, usize)| {
            let same = out.iter().find(|h| h.boxes == boxes);
            same.and_then(|h| match &h.is {
                Is::Box { control, aria, .. } => aria.role.filter(|r| {
                    // Worked out, so the row is still one.
                    control.is_none() || *r != Role::Button
                }),
                _ => None,
            })
        };
        let mut lists = Vec::new();
        for (k, l) in meta.lists.iter().enumerate() {
            if l.stride == 0 {
                continue;
            }
            for (sub, (b, t)) in meta.shifts(l.parent).into_iter().enumerate() {
                let (first, text) = (l.first_box + b, l.first_text + t);
                let rows = (0..l.max).map(|r| {
                    let (b, t) = (first + r * l.stride, text + r * l.texts);
                    ((b, b + l.stride), (t, t + l.texts))
                });
                let rows: Vec<_> = rows.filter(|(b, _)| (b.0..b.1).any(shown)).collect();
                // Tabs, menu items and table rows say what they are.
                let Some(role) = rows.first().map(|r| own_role(r.0)) else {
                    continue;
                };
                let listed = out.iter().any(|h| {
                    let list =
                        matches!(&h.is, Is::Box { aria, .. } if aria.role == Some(Role::List));
                    list && holds(h.boxes, first)
                });
                if role.is_none() || role == Some(Role::ListItem) && !listed {
                    lists.push(Holder {
                        id: id(LIST, k, sub),
                        boxes: (first, first + l.max * l.stride),
                        texts: (text, text + l.max * l.texts),
                        order: 0,
                        is: Is::List,
                    });
                }
                if role.is_none() {
                    lists.extend(rows.into_iter().map(|(boxes, texts)| Holder {
                        id: id(ROW, boxes.0, k),
                        boxes,
                        texts,
                        order: 1,
                        is: Is::Row,
                    }));
                }
            }
        }
        out.append(&mut lists);
        out
    }

    /// The last open holder has all that is in it: makes its node.
    fn close(
        &mut self,
        holders: &[Holder],
        open: &mut Vec<Open>,
        top: &mut Vec<NodeId>,
        nodes: &mut Vec<(NodeId, Node)>,
        fonts: &mut dyn Fonts,
    ) {
        let Some(done) = open.pop() else { return };
        let h = &holders[done.holder];
        let (mut node, keep) = match &h.is {
            Is::List => (Node::new(Kind::List), !done.children.is_empty()),
            Is::Row => (Node::new(Kind::ListItem), !done.children.is_empty()),
            Is::Box { aria, .. } if aria.hidden == Some(true) => {
                // With everything in it.
                let mut gone = done.children;
                while let Some(id) = gone.pop() {
                    if let Some(at) = nodes.iter().position(|n| n.0 == id) {
                        gone.extend_from_slice(nodes.swap_remove(at).1.children());
                    }
                }
                return;
            }
            Is::Box {
                index,
                control,
                aria,
                layer,
            } => {
                let node = self.box_node(*index, *control, aria, *layer, &done, nodes, fonts);
                (node, true)
            }
        };
        if !keep {
            return;
        }
        let mut children = done.children;
        children.extend_from_slice(node.children());
        node.set_children(children);
        nodes.push((h.id, node));
        match open.last_mut() {
            Some(o) => {
                o.children.push(h.id);
                // What it says is part of what is around it.
                if matches!(h.is, Is::List | Is::Row) {
                    o.texts.extend(done.texts);
                }
            }
            None => top.push(h.id),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn box_node(
        &mut self,
        index: usize,
        control: Option<usize>,
        aria: &Aria,
        layer: Option<&Layer>,
        done: &Open,
        nodes: &mut Vec<(NodeId, Node)>,
        fonts: &mut dyn Fonts,
    ) -> Node {
        let meta = self.view.meta();
        let it = control.map(|k| &meta.interactive[k]);
        let edit = it.is_some_and(|it| it.edit);
        let mut node = Node::new(match (aria.role, edit) {
            (Some(Role::Search), true) => Kind::SearchInput,
            (Some(Role::Combobox), true) => Kind::EditableComboBox,
            (_, true) if it.is_some_and(|it| it.multiline) => Kind::MultilineTextInput,
            (_, true) => Kind::TextInput,
            (Some(role), _) => kind(role),
            (None, _) if aria.value.is_some() => Kind::Slider,
            (None, _) => Kind::Group,
        });
        let [x, y, w, h] = self.frame.boxes[index].rect.map(f64::from);
        node.set_bounds(Rect::new(x, y, x + w, y + h));

        // Its name: what it says it is, the text in it, or its tooltip.
        let value = it.and_then(|it| it.value);
        let words: Vec<&str> = done
            .texts
            .iter()
            .filter(|&&t| Some(t) != value)
            .map(|&t| self.view.texts()[t].text.trim())
            .collect();
        let mut words = words;
        let empty = value.is_none_or(|t| self.view.texts()[t].text.is_empty());
        if edit && empty && (words.len() > 1 || aria.label.is_some()) {
            // What an empty field shows after its label is a hint.
            if let Some(hint) = words.pop() {
                node.set_placeholder(hint);
            }
        }
        let given = aria.label.as_deref().map(str::trim);
        let given = given.filter(|l| !l.is_empty());
        let tip = it.and_then(|it| self.tooltip_of(it));
        let from_text = edit || aria.role.is_some_and(named_by_text);
        let named = match given {
            Some(l) => Some(l.to_string()),
            None if from_text && !words.is_empty() => Some(words.join(" ")),
            // A dialog is named by its first words: its title.
            None if layer.is_some_and(|l| !l.passive) => words.first().map(|w| w.to_string()),
            None => None,
        };
        if aria.role == Some(Role::Combobox) && !edit && given.is_some() {
            // Without its label, which is inside as well.
            let chosen = words.iter().filter(|w| Some(**w) != given);
            node.set_value(chosen.copied().collect::<Vec<_>>().join(" "));
        }
        match (named, tip) {
            (Some(n), tip) => {
                if let Some(tip) = tip.filter(|t| *t != n) {
                    node.set_description(tip);
                }
                node.set_label(n);
            }
            (None, Some(tip)) => node.set_label(tip),
            (None, None) => {}
        }

        if let Some(on) = aria.checked {
            node.set_toggled(Toggled::from(on));
        }
        if let Some(on) = aria.selected {
            node.set_selected(on);
        }
        if let Some(on) = aria.expanded {
            node.set_expanded(on);
        }
        // Less than the least: how far a progress bar is isn't known.
        let known = |v: &f32| {
            aria.role != Some(Role::Progressbar) || aria.min.is_none_or(|least| *v >= least)
        };
        if let Some(v) = aria.value.filter(known) {
            node.set_numeric_value(f64::from(v));
        }
        if let Some(v) = aria.min {
            node.set_min_numeric_value(f64::from(v));
        }
        if let Some(v) = aria.max {
            node.set_max_numeric_value(f64::from(v));
        }
        let more = aria.description.as_deref().map(str::trim);
        if let Some(d) = more.filter(|d| !d.is_empty()) {
            node.set_description(d);
        }
        if aria.invalid == Some(true) {
            node.set_invalid(Invalid::True);
        }
        let fixed = aria.readonly == Some(true);
        if fixed {
            node.set_read_only();
        }
        match aria.role {
            Some(Role::Alert) => node.set_live(Live::Assertive),
            Some(Role::Status) => node.set_live(Live::Polite),
            None if layer.is_some_and(|l| l.passive) => node.set_live(Live::Polite),
            _ => {}
        }
        if layer.is_some_and(|l| !l.passive) {
            node.set_modal();
        }
        node.add_action(Action::ScrollIntoView);
        let Some(it) = it else {
            return node;
        };
        if self.is_off(index) {
            // A row or a head without a click is no control that is off.
            let part = matches!(
                aria.role,
                Some(Role::Row | Role::Cell | Role::ColumnHeader | Role::ListItem)
            );
            if !part {
                node.set_disabled();
            }
            return node;
        }
        node.add_action(Action::Focus);
        if !edit && !it.drag {
            node.add_action(Action::Click);
        }
        if it.drag && aria.value.is_some() && !fixed {
            node.add_action(Action::SetValue);
        }
        if aria.value.is_some() && !fixed {
            node.add_action(Action::Increment);
            node.add_action(Action::Decrement);
        }
        if edit {
            if !fixed {
                node.add_action(Action::SetValue);
                node.add_action(Action::ReplaceSelectedText);
            }
            node.add_action(Action::SetTextSelection);
            self.add_lines(&mut node, index, it, nodes, fonts);
        }
        node
    }

    /// The lines of a text field, and where the caret is in them.
    fn add_lines(
        &mut self,
        node: &mut Node,
        index: usize,
        it: &Interactive,
        nodes: &mut Vec<(NodeId, Node)>,
        fonts: &mut dyn Fonts,
    ) {
        let field = self.frame.boxes[index].bounds();
        let texts = self.view.texts();
        let shown = it.value.filter(|&t| visible(&texts[t]));
        let chars: Vec<char> = shown.map_or(Vec::new(), |t| texts[t].text.chars().collect());
        node.set_value(chars.iter().collect::<String>());
        let (g, x, y) = match shown {
            Some(t) => {
                let at = &self.frame.texts[t];
                (fonts.geometry(&texts[t]), at.x, at.y)
            }
            None => {
                let empty = crate::edit::Line {
                    height: field.h,
                    xs: vec![0.0],
                    ..Default::default()
                };
                (edit::Geometry { lines: vec![empty] }, field.x, field.y)
            }
        };
        let run = |line| id(RUN, index, line);
        for (n, l) in g.lines.iter().enumerate() {
            let next = g.lines.get(n + 1).map(|l| l.start);
            // Up to the next line, so a line break is part of it.
            let end = next.unwrap_or(chars.len()).min(chars.len());
            let own = &chars[l.start.min(end)..end];
            let x_of = |k: usize| l.xs[k.min(l.xs.len() - 1)];
            let mut line = Node::new(Kind::TextRun);
            line.set_value(own.iter().collect::<String>());
            line.set_text_direction(TextDirection::LeftToRight);
            line.set_character_lengths(own.iter().map(|c| c.len_utf8() as u8).collect::<Vec<_>>());
            let from = x_of(0);
            line.set_character_positions(
                (0..own.len()).map(|k| x_of(k) - from).collect::<Vec<_>>(),
            );
            let wide = (0..own.len()).map(|k| (x_of(k + 1) - x_of(k)).max(0.0));
            line.set_character_widths(wide.collect::<Vec<_>>());
            let start =
                |&k: &usize| !own[k].is_whitespace() && (k == 0 || own[k - 1].is_whitespace());
            // Counted in a byte each.
            let words = (0..own.len().min(256)).filter(start);
            line.set_word_starts(words.map(|k| k as u8).collect::<Vec<_>>());
            let (left, top) = (f64::from(x + from), f64::from(y + l.top));
            let right = f64::from(x + x_of(own.len()));
            line.set_bounds(Rect::new(left, top, right, top + f64::from(l.height)));
            nodes.push((run(n), line));
            node.push_child(run(n));
        }
        let typing = self
            .typing_in()
            .is_some_and(|k| self.view.meta().interactive[k].index == index);
        let sel = self.view.editing().filter(|_| typing).map(|e| *e.sel);
        if let Some(sel) = sel {
            let at = |c: usize| {
                let n = g.lines.iter().rposition(|l| l.start <= c).unwrap_or(0);
                TextPosition {
                    node: run(n),
                    character_index: c.min(chars.len()) - g.lines[n].start.min(chars.len()),
                }
            };
            node.set_text_selection(TextSelection {
                anchor: at(sel.anchor),
                focus: at(sel.caret),
            });
        }
    }

    fn label_node(&self, t: usize, fonts: &mut dyn Fonts) -> Node {
        let text = &self.frame.texts[t];
        let said = &self.view.texts()[t].text;
        let [w, h] = fonts.measure(said, text.size, text.weight, text.wrap);
        let left = f64::from(text.x + text.look.indent(text.wrap, w));
        let top = f64::from(text.y);
        let mut node = Node::new(Kind::Label);
        node.set_value(said.trim());
        let (right, bottom) = (left + f64::from(w), top + f64::from(h));
        node.set_bounds(Rect::new(left, top, right, bottom));
        node.add_action(Action::ScrollIntoView);
        node
    }

    /// What the tooltip of a control says.
    fn tooltip_of(&self, it: &Interactive) -> Option<String> {
        let meta = self.view.meta();
        // One in a list's rows is there for one of them at a time.
        let l = meta.layers.iter().find(|l| {
            if l.rows {
                return false;
            }
            // On it or in it, or on the box around it and nothing else.
            let mut near = meta.interactive.iter().filter(|o| holds(l.host, o.index));
            l.hover.is_some_and(|host| holds(it.boxes, host))
                || l.hover.is_some()
                    && near.next().is_some_and(|o| o.index == it.index)
                    && near.all(|o| holds(it.boxes, o.index))
        })?;
        let texts = &self.view.texts()[l.texts.0..l.texts.1];
        let words = texts.iter().filter(|t| t.weight != 0 && visible(t));
        let words: Vec<&str> = words.map(|t| t.text.trim()).collect();
        (!words.is_empty()).then(|| words.join(" "))
    }

    /// Does what a screen reader asks for. Returns the click for the app, if
    /// it is one.
    pub fn access(&mut self, ask: &ActionRequest, fonts: &mut dyn Fonts) -> Option<Event<'static>> {
        let (what, index, _) = parts(ask.target_node);
        if ask.action == Action::ScrollIntoView {
            match what {
                TEXT => self.reveal_text(index),
                BOX | ROW => {
                    if let Some(rect) = self.view.boxes().get(index).map(|b| b.rect) {
                        self.reveal_box(index, rect);
                    }
                }
                _ => {}
            }
            self.redraw = true;
            return None;
        }
        if what != BOX && what != RUN {
            return None;
        }
        let mut all = self.view.meta().interactive.iter();
        let k = all.position(|it| it.index == index && !it.listens())?;
        // It may be gone, or disabled, since the reader looked.
        if !self.usable(k) {
            return None;
        }
        let it = &self.view.meta().interactive[k];
        match (ask.action, &ask.data) {
            (Action::Click, _) if !it.edit => return self.press(k),
            (Action::Click | Action::Focus, _) => self.give_focus(k),
            (Action::Increment | Action::Decrement, _) => {
                self.give_focus(k);
                let up = ask.action == Action::Increment;
                let key = if up {
                    NamedKey::ArrowRight
                } else {
                    NamedKey::ArrowLeft
                };
                let held = std::mem::take(&mut self.modifiers);
                self.keydown(&Key::Named(key), false);
                self.modifiers = held;
            }
            (Action::SetValue, Some(ActionData::NumericValue(v))) if it.drag => {
                let aria = self.view.aria(index).unwrap_or_default();
                let (min, max) = (aria.min.unwrap_or(0.0), aria.max.unwrap_or(1.0));
                let share = ((*v as f32 - min) / (max - min)).clamp(0.0, 1.0);
                let share = if share.is_finite() { share } else { 0.0 };
                // As if pressed there: it may go by either way, and one that
                // adds up its moves starts from here.
                let ev = crate::Drag {
                    x: share,
                    y: share,
                    start: true,
                    set: true,
                    ..Default::default()
                };
                if let Some(id) = it.id {
                    self.view.drag(id, ev, self.item_of(index));
                }
            }
            (Action::SetValue | Action::ReplaceSelectedText, Some(ActionData::Value(text)))
                if it.edit =>
            {
                self.give_focus(k);
                if let Some(e) = self
                    .view
                    .editing()
                    .filter(|_| ask.action == Action::SetValue)
                {
                    let len = e.shown().chars().count();
                    (e.sel.anchor, e.sel.caret) = (0, len);
                }
                self.ime_commit(text);
            }
            (Action::SetTextSelection, Some(ActionData::SetTextSelection(sel))) if it.edit => {
                self.give_focus(k);
                // Counted from the start of its line.
                let label = it.value.and_then(|t| self.view.texts().get(t));
                let g = label.map(|t| fonts.geometry(t)).unwrap_or_default();
                let at = |p: TextPosition| {
                    let line = g.lines.get(parts(p.node).2);
                    line.map_or(0, |l| l.start)
                        .saturating_add(p.character_index)
                };
                let (from, to) = (at(sel.anchor), at(sel.focus));
                if let Some(e) = self.view.editing() {
                    let len = e.shown().chars().count();
                    (e.sel.anchor, e.sel.caret) = (from.min(len), to.min(len));
                }
                self.follow = true;
            }
            _ => return None,
        }
        self.sync();
        self.redraw = true;
        None
    }
}
