//! The box and label arrays the app starts with, list slots copied from the
//! first, and the `Meta` the runtime reads (ids, interaction, lists, layers).

use super::*;

impl Gen {
    /// After element `i` of a box (or label) array, the code that copies
    /// slot 0 of any list that ends there into the other slots.
    pub(super) fn copy_slots(&mut self, i: usize, texts: bool, vec: &str) {
        // Inner lists first: an outer row is copied with its inner rows.
        for sp in self.spans.clone().into_iter().rev() {
            let (a, b) = if texts { sp.texts } else { sp.boxes };
            if b == i + 1 && b > a && sp.max > 1 {
                self.line(format!(
                    "    for _ in 1..{} {{ {vec}.extend_from_within({a}..{b}); }}",
                    sp.max
                ));
            }
        }
    }

    pub(super) fn initial(&mut self, ui: &Ui) {
        self.line("#[allow(clippy::all, unused_parens, unused_mut)]");
        self.line("fn initial_boxes() -> ::std::vec::Vec<::ruvi::BoxInstance> {");
        self.line(format!(
            "    let mut b = ::std::vec::Vec::with_capacity({});",
            ui.boxes.len()
        ));
        // What state decides is written by `ruvi_apply`.
        let fixed = |e: &Option<Expr>, none: f32| match e {
            Some(Expr::Num(n)) => n.max(0.0001),
            _ => none,
        };
        for (i, bx) in ui.boxes.iter().enumerate() {
            if bx.copy {
                // Made by a copy loop; an outer list's last row may end here.
                self.copy_slots(i, false, "b");
                continue;
            }
            self.line(format!(
                "    b.push(::ruvi::BoxInstance {{ rect: [0.0; 4], bg_color_start: {}, bg_color_end: {}, shadow_color: {}, style: {}, border_color: {}, clip: [0.0; 4], extra: [{:?}, 0.0, {:?}, {:?}] }});",
                arr(bx.bg.0),
                arr(bx.bg.1),
                arr(bx.shadow.color),
                arr([bx.radius, bx.shadow.blur, bx.shadow.x, bx.shadow.y]),
                arr(bx.border.1),
                bx.border.0,
                1.0 - fixed(&bx.opacity, 1.0),
                match bx.line.is_none() && bx.arc.is_none() {
                    true => shape(bx),
                    false => fixed(if bx.line.is_some() { &bx.line } else { &bx.arc }, 0.0),
                },
            ));
            self.copy_slots(i, false, "b");
        }
        self.line("    b");
        self.line("}");
        self.line("");
        self.line("#[allow(clippy::all, unused_parens, unused_mut)]");
        self.line("fn initial_texts() -> ::std::vec::Vec<::ruvi::TextLabel> {");
        self.line(format!(
            "    let mut t = ::std::vec::Vec::with_capacity({});",
            ui.texts.len()
        ));
        for (i, tx) in ui.texts.iter().enumerate() {
            if tx.copy {
                self.copy_slots(i, true, "t");
                continue;
            }
            let content = if tx.is_bound() {
                String::new()
            } else {
                tx.literal()
            };
            self.line(format!(
                "    t.push(::ruvi::TextLabel {{ text: ::std::borrow::Cow::Borrowed({content:?}), x: 0.0, y: 0.0, size: {:?}, weight: {}, color: {}, clip: None, scale: 1.0, wrap: 0.0, look: ::ruvi::Look {{ align: {}, leading: {:?}, lines: {}, underline: {}, strike: {} }}, cut: {}, highlight: {} }});",
                tx.size,
                tx.weight,
                arr(tx.color),
                tx.look.align,
                tx.look.leading,
                tx.look.lines,
                tx.look.underline,
                tx.look.strike,
                tx.cut,
                match &tx.highlight {
                    Some(f) => format!("::std::option::Option::Some(::ruvi::Highlight({f}))"),
                    None => "::std::option::Option::None".into(),
                }
            ));
            self.copy_slots(i, true, "t");
        }
        self.line("    t");
        self.line("}");
        self.line("");
    }

    pub(super) fn meta(&mut self, ui: &Ui) {
        self.line("#[allow(clippy::all, unused_parens, unused_mut)]");
        self.line(
            "static META: ::std::sync::LazyLock<::ruvi::Meta> = ::std::sync::LazyLock::new(|| {",
        );
        self.line(format!(
            "    let mut ids: ::std::vec::Vec<::std::option::Option<&'static str>> = ::std::vec::Vec::with_capacity({});",
            ui.boxes.len()
        ));
        self.line(format!(
            "    let mut transitions: ::std::vec::Vec<f32> = ::std::vec::Vec::with_capacity({});",
            ui.boxes.len()
        ));
        self.line("    #[allow(unused_mut)]");
        self.line("    let mut interactive: ::std::vec::Vec<::ruvi::Interactive> = ::std::vec::Vec::new();");
        let effects = ui.boxes.iter().enumerate().filter(|(_, b)| b.has_effect());
        let effects: Vec<String> = effects
            .map(|(i, b)| {
                format!(
                    "::ruvi::Effect {{ index: {i}, boxes: {:?}, texts: {:?}, animate: {}, late: {:?}, arc_from: {:?}, arc_back: {:?} }}",
                    b.subtree.0,
                    b.subtree.1,
                    b.animate
                        .map_or("None".into(), |a| format!("Some(::ruvi::Animate::{a})")),
                    b.late,
                    b.arc_from,
                    b.arc_back,
                )
            })
            .collect();
        // Interactive entries of slot 0 of each list, to copy into the other slots.
        let mut started = std::collections::HashSet::new();
        for (i, b) in ui.boxes.iter().enumerate() {
            for (k, sp) in self.spans.clone().iter().enumerate() {
                let interactive_slot = sp.boxes.0 == i
                    && sp.max > 1
                    && ui.boxes[sp.boxes.0..sp.boxes.1]
                        .iter()
                        .any(|b| b.interact.is_some());
                if interactive_slot && !b.copy {
                    self.line(format!("    let slot0_{k} = interactive.len();"));
                    started.insert(k);
                }
            }
            if !b.copy {
                self.line(format!(
                    "    ids.push({:?}); transitions.push({:?});",
                    b.click_id().as_deref(),
                    b.transition
                ));
                if let Some(it) = &b.interact {
                    let opt_pair = |p: Option<([f32; 4], [f32; 4])>| match p {
                        Some((a, z)) => format!("Some(({}, {}))", arr(a), arr(z)),
                        None => "None".into(),
                    };
                    let opt = |c: Option<[f32; 4]>| {
                        c.map_or("None".into(), |c| format!("Some({})", arr(c)))
                    };
                    let shadow = it.hover_shadow.map_or("None".into(), |s| {
                        format!(
                            "Some(::ruvi::Shadow {{ x: {:?}, y: {:?}, blur: {:?}, color: {} }})",
                            s.x,
                            s.y,
                            s.blur,
                            arr(s.color)
                        )
                    });
                    self.line("    interactive.push(::ruvi::Interactive {");
                    self.line(format!("        id: {:?},", b.click_id().as_deref()));
                    self.line(format!("        index: {i},"));
                    self.line(format!("        boxes: {:?},", it.boxes));
                    self.line(format!("        texts: {:?},", it.texts));
                    self.line(format!("        hover_bg: {},", opt_pair(it.hover_bg)));
                    self.line(format!("        press_bg: {},", opt_pair(it.press_bg)));
                    self.line(format!("        hover_shadow: {shadow},"));
                    self.line(format!("        hover_border: {},", opt(it.hover_border)));
                    self.line(format!("        hover_text: {},", opt(it.hover_text)));
                    self.line(format!("        hover_opacity: {:?},", it.hover_opacity));
                    self.line(format!("        hover_scale: {:?},", it.hover_scale));
                    self.line(format!("        press_scale: {:?},", it.press_scale));
                    self.line(format!("        hover_lift: {:?},", it.hover_lift));
                    self.line(format!("        ripple: {},", opt(it.ripple)));
                    self.line(format!("        transition: {:?},", b.transition));
                    self.line(format!("        drag: {},", b.drag.is_some()));
                    self.line(format!("        drag_back: {},", b.drag_back));
                    self.line(format!("        edit: {},", b.input.is_some()));
                    let shows = b.input.as_ref().and_then(|i| ui.inputs[i.0].label);
                    self.line(format!("        value: {shows:?},"));
                    let lines = b.input.as_ref().is_some_and(|i| ui.inputs[i.0].multiline);
                    self.line(format!("        multiline: {lines},"));
                    let id = |id: Option<&String>| format!("{id:?}");
                    self.line(format!(
                        "        keys: {},",
                        id(b.keys.as_ref().map(|k| &k.0))
                    ));
                    self.line(format!(
                        "        context: {},",
                        id(b.context.as_ref().map(|c| &c.0))
                    ));
                    self.line("    });");
                }
            }
            for (k, sp) in self.spans.clone().into_iter().enumerate().rev() {
                if sp.boxes.1 == i + 1 && sp.max > 1 {
                    let (sb, st) = sp.stride();
                    self.line(format!("    for _ in 1..{} {{", sp.max));
                    self.line(format!(
                        "        ids.extend_from_within({}..{});",
                        sp.boxes.0, sp.boxes.1
                    ));
                    self.line(format!(
                        "        transitions.extend_from_within({}..{});",
                        sp.boxes.0, sp.boxes.1
                    ));
                    self.line("    }");
                    if started.remove(&k) {
                        self.line(format!("    let slot1_{k} = interactive.len();"));
                        self.line(format!("    for i in 1..{} {{", sp.max));
                        self.line(format!("        for j in slot0_{k}..slot1_{k} {{"));
                        self.line("            let mut it = interactive[j].clone();");
                        self.line(format!("            it.index += i * {sb};"));
                        self.line(format!("            it.boxes = (it.boxes.0 + i * {sb}, it.boxes.1 + i * {sb});"));
                        self.line(format!("            it.texts = (it.texts.0 + i * {st}, it.texts.1 + i * {st});"));
                        self.line(format!(
                            "            it.value = it.value.map(|t| t + i * {st});"
                        ));
                        self.line("            interactive.push(it);");
                        self.line("        }");
                        self.line("    }");
                    }
                }
            }
        }
        let lists: Vec<String> = self
            .spans
            .iter()
            .map(|sp| {
                format!(
                    "::ruvi::ListMeta {{ first_box: {}, stride: {}, first_text: {}, texts: {}, max: {}, pitch: {:?}, uneven: {}, parent: {:?} }}",
                    sp.boxes.0,
                    sp.stride().0,
                    sp.texts.0,
                    sp.stride().1,
                    sp.max,
                    sp.window.map_or(0.0, |w| w.1),
                    sp.window.is_some_and(|w| w.1 <= 0.0),
                    sp.parent
                )
            })
            .collect();
        self.line("    ::ruvi::Meta {");
        self.line("        box_ids: ids.leak(),");
        self.line("        transitions: transitions.leak(),");
        self.line("        interactive: interactive.leak(),");
        self.line(format!("        focus_color: {},", arr(ui.focus_color)));
        self.line("        theme: &THEME,");
        self.line(format!("        lists: &[{}],", lists.join(", ")));
        let layers: Vec<String> = ui
            .overlays
            .iter()
            .map(|o| {
                format!(
                    "::ruvi::Layer {{ boxes: {:?}, texts: {:?}, fixed: {}, anchored: {}, hover: {:?}, delay: {:?}, pins: {}, host: {:?}, rows: {}, list: {:?}, passive: {}, auto_close: {}, submenu: {}, timeout: {:?}, focus: {:?}, tells: {}, side: {} }}",
                    o.boxes,
                    o.texts,
                    ui.overlay_fixed(o),
                    o.place.anchored(),
                    o.anchor.filter(|_| o.hover),
                    o.delay,
                    o.pinned.is_some(),
                    o.anchor.map_or((0, 0), |a| ui.boxes[a].subtree.0),
                    o.list.is_some(),
                    o.anchor.filter(|_| o.list.is_some()).and_then(|a| self.innermost(a, false)),
                    o.passive,
                    o.auto_close,
                    o.submenu,
                    // Asks `View::timeout`.
                    if o.timeout_by.is_some() { -1.0 } else { o.timeout },
                    o.focus,
                    o.turned.iter().any(Option::is_some),
                    match o.swipe.is_some() || o.pull.is_some() {
                        true => format!("Some(::ruvi::Side::{:?})", o.place),
                        false => "None".into(),
                    }
                )
            })
            .collect();
        self.line(format!("        layers: &[{}],", layers.join(", ")));
        let raised: Vec<String> = ui
            .boxes
            .iter()
            .enumerate()
            .filter(|(_, b)| b.raised)
            .map(|(_, b)| {
                let (boxes, texts) = b.subtree;
                format!("::ruvi::Raised {{ boxes: {boxes:?}, texts: {texts:?} }}")
            })
            .collect();
        self.line(format!("        raised: &[{}],", raised.join(", ")));
        let clips: Vec<String> = ui
            .clips
            .iter()
            .map(|&(i, end)| {
                let list = self.innermost(i, false);
                // Those the layout can't clip: see `moves_between`.
                let moves = ui.moving().any(|(b, _)| i < b && b < end);
                let texts = if moves { ui.boxes[i].subtree.1 } else { (0, 0) };
                format!("::ruvi::ClipBox {{ index: {i}, end: {end}, texts: {texts:?}, list: {list:?} }}")
            })
            .collect();
        self.line(format!("        clips: &[{}],", clips.join(", ")));
        let images: Vec<String> = ui
            .boxes
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let img = b.image.as_ref()?;
                let list = self.innermost(i, false);
                Some(format!(
                    "::ruvi::ImageMeta {{ index: {i}, list: {list:?}, fit: {}, preload: {} }}",
                    img.fit, img.preload
                ))
            })
            .collect();
        self.line(format!("        images: &[{}],", images.join(", ")));
        let aria: Vec<String> = ui
            .boxes
            .iter()
            .enumerate()
            .filter(|(_, b)| b.aria.is_some() && !b.copy)
            .map(|(i, b)| {
                let ((boxes, texts), list) = (b.subtree, self.innermost(i, false));
                format!("::ruvi::AriaMeta {{ index: {i}, boxes: {boxes:?}, texts: {texts:?}, list: {list:?} }}")
            })
            .collect();
        self.line(format!("        aria: &[{}],", aria.join(", ")));
        let scrolls: Vec<String> = ui
            .scrolls
            .iter()
            .map(|a| {
                format!(
                    "::ruvi::ScrollArea {{ index: {}, boxes: {:?}, texts: {:?}, hugs: {}, sideways: {} }}",
                    a.index, a.boxes, a.texts, a.hugs, a.sideways
                )
            })
            .collect();
        self.line(format!("        scrolls: &[{}],", scrolls.join(", ")));
        self.line(format!("        effects: &[{}],", effects.join(", ")));
        let first = || ui.boxes.iter().enumerate().filter(|(_, b)| !b.copy);
        let list = |i: usize| self.innermost(i, false);
        let stays: Vec<String> = first()
            .filter(|(_, b)| b.stay != Stay::No || b.moves.is_some())
            .map(|(i, b)| {
                let how = match &b.stay {
                    Stay::No => "Moved".to_string(),
                    Stay::Fixed => "Fixed".to_string(),
                    Stay::Sticky { left, top, bottom, within, asks } => format!(
                        "Sticky {{ left: {left:?}, top: {top:?}, bottom: {bottom:?}, asks: {asks}, within: {:?} }}",
                        within.map(|w| (w, list(w)))
                    ),
                };
                let (boxes, texts) = b.subtree;
                format!(
                    "::ruvi::Stay {{ index: {i}, boxes: {boxes:?}, texts: {texts:?}, list: {:?}, moves: {}, how: ::ruvi::How::{how} }}",
                    list(i),
                    b.moves.is_some() && !matches!(b.stay, Stay::Sticky { asks: true, .. })
                )
            })
            .collect();
        let lifts: Vec<String> = first()
            .filter(|(_, b)| b.stay != Stay::No || b.z > 0)
            .map(|(i, b)| {
                let (boxes, texts) = b.subtree;
                format!(
                    "::ruvi::Lift {{ boxes: {boxes:?}, texts: {texts:?}, list: {:?}, z: {} }}",
                    list(i),
                    b.z
                )
            })
            .collect();
        let cursors: Vec<String> = first()
            .filter_map(|(i, b)| {
                Some(format!(
                    "::ruvi::Pointing {{ boxes: {:?}, list: {:?}, icon: ::ruvi::CursorIcon::{} }}",
                    b.subtree.0,
                    list(i),
                    b.cursor?
                ))
            })
            .collect();
        let watches: Vec<String> = first()
            .flat_map(|(i, b)| b.watches.iter().map(move |w| (i, b, w)))
            .map(|(i, b, (what, id, _))| {
                format!(
                    "::ruvi::Watch {{ index: {i}, end: {}, list: {:?}, id: {id:?}, what: ::ruvi::Watches::{what} }}",
                    b.subtree.0 .1,
                    list(i)
                )
            })
            .collect();
        self.line(format!("        stays: &[{}],", stays.join(", ")));
        self.line(format!("        lifts: &[{}],", lifts.join(", ")));
        self.line(format!("        cursors: &[{}],", cursors.join(", ")));
        self.line(format!("        watches: &[{}],", watches.join(", ")));
        self.line("    }");
        self.line("});");
        self.line("");
    }
}

/// What the renderer has to know of a box besides its colors, as
/// `BoxInstance::extra` keeps it: which way its gradient goes (6 to 8), or
/// from 9 on 8 and a bit for each round corner, with 16 times that way less 5
/// and 64 for a dashed border or 128 for a dotted one.
fn shape(b: &GenBox) -> f32 {
    if b.corners.is_none() && b.dash == 0 {
        return b.way;
    }
    let way = (b.way - 5.0).max(0.0);
    8.0 + b.corners.unwrap_or(15) as f32 + 16.0 * way + 64.0 * b.dash as f32
}
