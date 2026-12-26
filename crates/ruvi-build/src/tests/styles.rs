//! Utility classes, bound classes and `md:` variants.

use super::*;

#[test]
fn utility_classes() {
    let ui = ui(r##"
        <style>
            <color name="surface" value="#102030" />
            <color name="line" value="#ffffff" />
            <shadow name="card" x="0" y="4" blur="8" color="#00000080" />
            <class name="card" padding="20" apply="rounded-xl bg-surface" radius="10" />
        </style>
        <template>
            <row class="gap-3 flex-wrap justify-between items-center p-4">
                <box class="card pt-1 w-1/2 border-2 border-line shadow-card hover:bg-line/50 press:scale-95 hover:lift-2" />
                <box class="w-[123] max-w-xl h-10 rounded-full bg-[#ff0000] transition-300" />
                <text class="text-sm font-semibold text-surface">x</text>
            </row>
        </template>"##);
    let NodeKind::Container(row) = &ui.root[0].kind else {
        panic!()
    };
    assert!(row.row && row.wrap);
    assert_eq!(
        (row.gap, row.justify, row.align),
        (12.0, Justify::Between, Align::Center)
    );
    assert_eq!(row.padding.top, 16.0);
    let k = &row.children;
    let NodeKind::Container(card) = &k[0].kind else {
        panic!()
    };
    assert_eq!(
        (card.padding.top, card.padding.left),
        (4.0, 20.0),
        "pt-1 changes only the top of the class's padding"
    );
    assert_eq!(k[0].width, Width::Percent(50.0));
    let b = &ui.boxes[0];
    assert_eq!(
        b.radius, 10.0,
        "a class's own attribute wins over its apply"
    );
    assert_eq!((b.border.0, plain(b.border.1)), (2.0, [1.0; 4]));
    assert_eq!(b.shadow.blur, 8.0);
    let it = b.interact.as_ref().unwrap();
    assert_eq!((it.press_scale, it.hover_lift), (0.95, 2.0));
    assert!((it.hover_bg.unwrap().0[3] - 0.5).abs() < 0.01, "line/50");
    assert_eq!(
        (k[1].width.clone(), k[1].max_width),
        (Width::Px(123.0), Some(576.0))
    );
    assert_eq!(ui.boxes[1].radius, 9999.0);
    assert_eq!(ui.boxes[1].transition, 0.3);
    let t = &ui.texts[0];
    assert_eq!((t.size, t.weight), (14.0, 600));
}

#[test]
fn dynamic_classes() {
    let ui = ui(&app(r##"
        <box class="bg-[#000000] p-2" :class="{ 'bg-[#ff0000]': sys.busy, 'bg-[#00ff00]': sys.load > 90 }">
            <text class="text-[#ffffff]" :class="{ 'text-[#000000]': sys.busy }">x</text>
        </box>
        <box v-model="sys.status" class="bg-[#111111] focus:bg-[#222222]" />"##));
    assert!(ui.boxes[0].bind_bg.is_some());
    assert!(ui.texts[0].bind_color.is_some());
    assert!(
        ui.boxes[1].bind_bg.is_some(),
        "focus: binds to the field's focus"
    );
    let code = code(&app(
        r##"<box class="bg-[#000000]" :class="{ 'bg-[#ff0000]': sys.busy }" />"##,
    ));
    assert!(
        code.contains(
            "if self.sys.busy() { [1.0_f32, 0.0, 0.0, 1.0] } else { [0.0_f32, 0.0, 0.0, 1.0] }"
        ),
        "{code}"
    );
}

#[test]
fn utility_errors() {
    let cases = [
        (
            r#"<template><box class="rounded-xxl" /></template>"#,
            "did you mean 'rounded-xl'?",
        ),
        (
            r#"<template><box class="p-2 bg-nope" /></template>"#,
            "'bg-nope': unknown value",
        ),
        (
            r#"<template><box class="rounded rounded-lg" /></template>"#,
            "'rounded' and 'rounded-lg' both set radius",
        ),
        (
            r#"<template><text class="md:text-lg">x</text></template>"#,
            "only hidden / block can",
        ),
        (
            r#"<style><class name="card" padding="2" /></style><template><box class="md:card" /></template>"#,
            "breakpoints work with utilities",
        ),
        (r#"<template><box class="md:p-x" /></template>"#, "'p-x'"),
        (
            r#"<template><box class="sticky" /></template>"#,
            "sticky needs top, bottom or left",
        ),
        (
            r#"<template><box class="sticky right-0" /></template>"#,
            "so right does nothing",
        ),
        (
            r#"<template><box class="sticky left-0 top-0" /></template>"#,
            "for both, put one inside the other",
        ),
        (
            r#"<template><box class="sticky" bottom="50%" /></template>"#,
            "is a number of pixels, and a fixed one for bottom",
        ),
        (
            r#"<template><box class="tablet:p-2" /></template>"#,
            "unknown variant 'tablet:'",
        ),
        (
            r#"<template><box class="text-sm" /></template>"#,
            "its utilities sets 'size', which <box> does not take",
        ),
        (
            r#"<template><box :class="on" /></template>"#,
            ":class takes an object",
        ),
        (
            r#"<style><class name="a" apply="p-1" /><class name="b" apply="a" /></style><template/>"#,
            "'a' is a class",
        ),
        (
            r#"<template><box class="focus:bg-[#fff]" /></template>"#,
            "inside a box with v-model",
        ),
    ];
    for (src, want) in cases {
        let (msg, _) = fail(src);
        assert!(msg.contains(want), "{src}\n  got:  {msg}\n  want: {want}");
    }
}

#[test]
fn responsive_variants() {
    let ui = ui(r#"
        <template>
            <col class="gap-2 p-2 md:flex-row md:gap-6 lg:p-8">
                <box class="w-full md:w-1/2" />
                <box class="hidden lg:block" />
                <text class="md:hidden">small</text>
            </col>
        </template>"#);
    let n = &ui.root[0];
    let NodeKind::Container(base) = &n.kind else {
        panic!()
    };
    assert!(!base.row);
    assert_eq!(n.alts.len(), 2);
    let (w, md) = &n.alts[0];
    let NodeKind::Container(c) = &md.kind else {
        panic!()
    };
    assert_eq!((*w, c.row, c.gap, c.padding.top), (768.0, true, 24.0, 8.0));
    let NodeKind::Container(c) = &n.alts[1].1.kind else {
        panic!()
    };
    assert_eq!(
        (c.row, c.gap, c.padding.top),
        (true, 24.0, 32.0),
        "lg keeps md's"
    );
    assert!(base.children[1].hidden && !base.children[1].alts[0].1.hidden);
    let code = code(r#"<template><col class="gap-2 md:gap-6 md:hidden"><box /></col></template>"#);
    for want in [
        "const STACK0_1: ::ruvi::layout::Stack = ::ruvi::layout::Stack { rigid: false, row: false, wrap: false, gap: 24.0,",
        "if cx.window >= 768.0 {",
        "if if cx.window >= 768.0 { true } else { false } {",
    ] {
        assert!(code.contains(want), "missing `{want}` in:\n{code}");
    }
}

#[test]
fn padding_gap_and_shadow_follow_state() {
    for ok in [
        r#"<box :padding="sys.busy ? '4 8' : '16'" />"#,
        r#"<box :padding-left="sys.load" class="p-2" />"#,
        r#"<row :gap="sys.load"><text>x</text></row>"#,
        r#"<box :shadow="sys.busy ? '$soft' : 'none'" />"#,
        r#"<row class="p-2" :class="{ 'px-4 gap-2 shadow-lg': sys.busy }"><text>x</text></row>"#,
    ] {
        let src = app(ok).replacen(
            "<template",
            "<style><shadow name=\"soft\" y=\"2\" blur=\"9\" color=\"#000\" /></style>\n<template",
            1,
        );
        code(&src);
    }
    for (bad, says) in [
        (
            r#"<box :padding="sys.status" />"#,
            "padding is a number, or a text to pick",
        ),
        (r#"<box :padding="sys.busy ? '4 x' : '2'" />"#, "'x'"),
        (r#"<box :padding="sys.busy ? '4 8' : 16" />"#, "padding: "),
        (
            r#"<box :padding="sys.busy ? '-4' : '2'" />"#,
            "cannot be negative",
        ),
        (r#"<row :gap="sys.status"><text>x</text></row>"#, "gap"),
        (
            r#"<box :shadow="sys.status" />"#,
            "picks between fixed ones",
        ),
        (r#"<box :margin="sys.load" />"#, "margin"),
        (
            r#"<box class="sticky" :top="sys.busy && 4" />"#,
            "whether top is given can't follow state",
        ),
        (
            r#"<col :gap="sys.load"><text v-for="p in sys.procs">{{ p.name }}</text></col>"#,
            "gap between the rows of a v-for can't follow state",
        ),
    ] {
        let (m, _) = fail(&app(bad));
        assert!(m.contains(says), "{bad}: {m}");
    }
}

#[test]
fn roles_and_aria_are_checked() {
    code(&app(
        r#"<box role="switch" aria-label="Dark" :aria-checked="sys.busy" @click="sys.reset" />"#,
    ));
    for (bad, says) in [
        (
            r#"<box role="swich" />"#,
            "there is no role 'swich'; the roles are button",
        ),
        (r#"<box :role="sys.status" />"#, "role"),
        (r#"<box :aria-checked="sys.status" />"#, "aria-checked"),
        (r#"<box :aria-valuenow="sys.busy" />"#, "aria-valuenow"),
        (r#"<box aria-valuenow="many" />"#, "many"),
        (r#"<box aria-lable="x" />"#, "aria-lable"),
        (r#"<box alt="x" />"#, "alt"),
    ] {
        let (m, _) = fail(&app(bad));
        assert!(m.contains(says), "{bad}: {m}");
    }
}
