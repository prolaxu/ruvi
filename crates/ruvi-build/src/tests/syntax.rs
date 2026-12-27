//! Reading files: values, the Vue template syntax, line numbers and errors.

use super::*;

#[test]
fn parses_hex_forms() {
    use parse::parse_hex;
    assert_eq!(parse_hex("#fff"), Some([1.0; 4]));
    assert_eq!(parse_hex("#0000"), Some([0.0; 4]));
    assert_eq!(parse_hex(" #00ff00 "), Some([0.0, 1.0, 0.0, 1.0]));
    assert_eq!(
        parse_hex("#ff000080").map(|c| (c[3] * 255.0).round()),
        Some(128.0)
    );
    for bad in ["00ff00", "#12345", "#gggggg", "#é0000", "#"] {
        assert_eq!(parse_hex(bad), None, "{bad}");
    }
}

#[test]
fn resolves_tokens_and_classes() {
    let ui = ui(r##"
        <style>
            <color name="surface" value="#102030" />
            <gradient name="brand" from="#000000" to="$surface" />
            <shadow name="lg" x="1" y="2" blur="3" color="#00000080" />
            <class name="card" padding="10 20" radius="8" bg="$brand" shadow="$lg" border="1 $surface" />
        </style>
        <template>
            <box class="card" radius="4" />
        </template>"##);
    let b = &ui.boxes[0];
    assert_eq!(b.radius, 4.0, "own attribute wins over the class");
    let surface = plain(parse::parse_hex("#102030").unwrap());
    assert_eq!(
        (plain(b.bg.0), plain(b.bg.1)),
        ([0.0, 0.0, 0.0, 1.0], surface)
    );
    assert_eq!((b.shadow.x, b.shadow.y, b.shadow.blur), (1.0, 2.0, 3.0));
    assert_eq!((b.border.0, plain(b.border.1)), (1.0, surface));
    let NodeKind::Container(c) = &ui.root[0].kind else {
        panic!()
    };
    assert_eq!((c.padding.top, c.padding.left), (10.0, 20.0));
}

#[test]
fn parses_sizes_and_alignment() {
    let ui = ui(&app(r#"
            <row wrap="true" justify="between" align="center" gap="8">
                <box width="50%" height="fill" min-width="200" max-width="400" />
                <box :width="sys.load + '%'" :height="sys.load" />
                <box :width="sys.load" />
            </row>"#));
    let NodeKind::Container(row) = &ui.root[0].kind else {
        panic!()
    };
    assert!(row.row && row.wrap);
    assert_eq!((row.justify, row.align), (Justify::Between, Align::Center));
    let k = &row.children;
    assert_eq!(
        (k[0].width.clone(), k[0].height.clone()),
        (Width::Percent(50.0), Height::Fill)
    );
    assert_eq!((k[0].min_width, k[0].max_width), (200.0, Some(400.0)));
    let p = Expr::Ref(Sym::Var(0));
    assert_eq!(k[1].width, Width::ExprPercent(p.clone()));
    assert_eq!(k[1].height, Height::Expr(p.clone()));
    assert_eq!(k[2].width, Width::Expr(p));
}

#[test]
fn effects_are_only_what_is_asked_for() {
    let ui = ui(r##"
        <template>
            <box id="go" hover-bg="#ffffff"><text>Go</text></box>
            <box class="ripple press:scale-95 hover:lift-2 transition" />
        </template>"##);
    let go = ui.boxes[0].interact.as_ref().unwrap();
    assert_eq!((go.press_scale, go.ripple), (1.0, None));
    assert_eq!((go.boxes, go.texts), ((0, 1), (0, 1)));
    assert_eq!(ui.boxes[0].transition, 0.0);
    let card = ui.boxes[1].interact.as_ref().unwrap();
    assert_eq!((card.press_scale, card.hover_lift), (0.95, 2.0));
    assert!(card.ripple.is_some());
    assert_eq!(ui.boxes[1].transition, 0.15);
}

#[test]
fn effects_are_turned_off_for_a_part_or_a_component() {
    let ui = ui(r##"
        <component name="tap"><box class="ripple press:scale-95 transition"><slot /></box></component>
        <template>
            <tap />
            <tap no-ripple />
            <tap no-animation />
            <col no-ripple>
                <tap><tap no-ripple="false" /></tap>
            </col>
            <tap />
        </template>"##);
    let has: Vec<_> = ui
        .boxes
        .iter()
        .map(|b| {
            let i = b.interact.as_ref().unwrap();
            (i.ripple.is_some(), i.press_scale, b.transition)
        })
        .collect();
    let (all, still, none) = ((true, 0.95, 0.15), (false, 0.95, 0.15), (false, 1.0, 0.0));
    assert_eq!(has, [all, still, none, still, all, all]);
}

#[test]
fn only_the_window_turns_effects_off_by_state() {
    let (e, _) = fail(&app(r##"<box :no-ripple="sys.busy" id="a" />"##));
    assert!(e.contains("only follow state on the window"), "{e}");
    let window = app("<box />").replacen(
        "<template",
        r#"<template no-ripple :no-animation="sys.busy""#,
        1,
    );
    let code = code(&window);
    let line = code.lines().find(|l| l.contains("::ruvi::Effects { "));
    assert_eq!(
        line.map(str::trim),
        Some("::ruvi::Effects { ripple: !(true), animation: !(self.sys.busy()) }")
    );
}

#[test]
fn vue_template_syntax() {
    let ui = ui(&app(r##"
        <col>
            <text :color="sys.busy ? $bad : #00ff00">{{ sys.label }}: {{ fixed(sys.load, 1) }} done</text>
            <box v-if="sys.load > 90" id="hot" />
            <box v-else-if="sys.load > 50" id="warm" />
            <box v-else id="cool" @click="sys.reset" />
            <row v-for="(p, i) in sys.procs" @click="sys.pick(i)" :bg="p.tint">
                <text>{{ i + 1 }}. {{ p.name }}</text>
            </row>
        </col>"##).replace("$bad", "#ff0000"));
    let t = &ui.texts[0];
    assert!(t.is_bound() && t.bind_color.is_some());
    assert!(matches!(t.template.last(), Some(Segment::Lit(s)) if s == " done"));
    let NodeKind::Container(col) = &ui.root[0].kind else {
        panic!()
    };
    let shows: Vec<bool> = col.children[1..4]
        .iter()
        .map(|n| n.show.is_some())
        .collect();
    assert_eq!(
        shows,
        [true, true, true],
        "every branch of the chain has a condition"
    );
    let cool = ui
        .boxes
        .iter()
        .find(|b| b.id.as_deref() == Some("cool"))
        .unwrap();
    assert_eq!(cool.action.as_ref().unwrap().path(), "sys.reset");
    let pick = ui
        .boxes
        .iter()
        .find_map(|b| b.action.as_ref().filter(|a| a.id == "sys.pick"))
        .unwrap();
    let Step::Call(c) = &pick.steps[0] else {
        panic!()
    };
    assert_eq!(c.index.len(), 1);
    assert_eq!(ui.lists[c.index[0]].name, "procs");
}

#[test]
fn keeps_line_numbers() {
    // Rust above the template doesn't shift the lines reported below it.
    let src = format!("{SYS}<template>\n<col>\n<box bg=\"$nope\" />\n</col>\n</template>");
    let want = SYS.lines().count() as u32 + 3;
    let (msg, line) = fail(&src);
    assert_eq!(
        (msg.as_str(), line),
        ("undefined color or gradient token '$nope'", want)
    );
    // Columns on the first line are the file's, not the wrapped text's.
    match compile_str("<template><box bg=\"$x\" /></template>", "t.rui") {
        Err(Error::Schema { col, .. }) => assert_eq!(col, 11),
        r => panic!("{r:?}"),
    }
    // Inline Rust keeps its lines too, for rustc.
    let ui = ui(&app("<box />"));
    let Script::Inline { code, .. } = &ui.scripts[0] else {
        panic!()
    };
    assert!(code.lines().nth(1).unwrap().contains("derive(ruvi::Store)"));
    // Rust syntax errors point into the .rui.
    let (msg, line) = fail("<rscript>\npub struct A {\n  x: ,\n}\n</rscript><template/>");
    assert!(msg.starts_with("Rust syntax"), "{msg}");
    assert_eq!(line, 3);
}

#[test]
fn reports_errors() {
    let cases = [
        // Old syntax: say what to write now.
        ("<ui></ui>", "<ui> is gone"),
        ("<module></module>", "<module> is gone"),
        ("<tokens></tokens><template/>", "one <style> section"),
        ("<script></script><template/>", "<rscript>"),
        ("<store name=\"a\"/><template/>", "#[derive(ruvi::Store)]"),
        ("<template><box on-click=\"a.b\" /></template>", "@click"),
        ("<template><box show=\"a\" /></template>", "v-if"),
        ("<template><list for=\"a\" /></template>", "v-for"),
        ("<template><box width=\"{w}\" /></template>", ":width"),
        ("<template><text>{x}</text></template>", "{{ expr }}"),
        // Structure.
        ("<box/>", "can't be at the top of a file"),
        ("<style/>", "needs a <template>"),
        ("<template/><template/>", "one <template>"),
        ("<template><style/></template>", "at the top of the file"),
        // Template.
        (
            r##"<template><box bg="#12" /></template>"##,
            "invalid color '#12'",
        ),
        (
            r##"<template><box colour="#123" /></template>"##,
            "unknown attribute 'colour' on <box>",
        ),
        (
            r##"<template><box id="a" /><box id="a" /></template>"##,
            "id 'a' is used twice",
        ),
        (
            r##"<template><box class="x" /></template>"##,
            "unknown class 'x': not a <class> or a utility",
        ),
        (
            r##"<template><box padding="1 2 3 4 5" /></template>"##,
            "padding takes 1 to 4 numbers",
        ),
        (r##"<template><div /></template>"##, "unknown element <div>"),
        (
            r##"<template><box>hello</box></template>"##,
            "wrap it in <text>",
        ),
        (r##"<template><text>{{ oops</text></template>"##, "'}}'"),
        (
            r##"<template><col wrap="true" /></template>"##,
            "wrap only applies to <row>",
        ),
        (
            r##"<template><box v-else /></template>"##,
            "v-else must come right after",
        ),
        (
            r##"<template><box :bg="nope.x" /></template>"##,
            "there are no stores",
        ),
    ];
    for (src, want) in cases {
        let (msg, _) = fail(src);
        assert!(msg.contains(want), "{src}\n  got:  {msg}\n  want: {want}");
    }
    let store_cases = [
        (
            r#"<box :width="sys.secret" />"#,
            "has no pub field or getter 'secret'",
        ),
        (r#"<box :width="sys.reset" />"#, "is an action"),
        (r#"<box :width="sys.procs" />"#, "is a list"),
        (
            r#"<box :width="sys.status" />"#,
            "is a string but this needs a f32",
        ),
        (r#"<box @click="sys.hidden" />"#, "is private"),
        (r#"<box @click="sys.busy" />"#, "must take &mut self"),
        (
            r#"<box @click="sys.nope" />"#,
            "its actions are: pick, reset, save",
        ),
        (r#"<box @click="reset" />"#, "write @click=\"sys.reset\""),
        (
            r#"<box @click="sys.pick" />"#,
            "takes a value: write sys.pick(...)",
        ),
        (
            r#"<box v-for="p in sys.procs" :width="p.size" />"#,
            "they have: name, cpu, tint",
        ),
        (r#"<box v-model="sys.load" />"#, "String"),
    ];
    for (t, want) in store_cases {
        let (msg, _) = fail(&app(t));
        assert!(msg.contains(want), "{t}\n  got:  {msg}\n  want: {want}");
    }
}

#[test]
fn rejects_malformed_xml() {
    assert!(matches!(
        compile_str("<template>", "t.rui"),
        Err(Error::Xml { .. })
    ));
}

#[test]
fn keys_effects_and_timeouts_are_checked() {
    let cases = [
        (r#"<box @keydown="sys.reset" />"#, "say which key"),
        (r#"<box @keydown.foo="sys.reset" />"#, "'foo' is not a key"),
        (
            r#"<box @keydown.meta.s="sys.reset" />"#,
            "'meta' is not one of ctrl, alt and shift",
        ),
        (
            r#"<text @keydown.a="sys.reset">x</text>"#,
            "unknown attribute",
        ),
        (r#"<box opacity="2" />"#, "opacity is from 0 to 1"),
        (r#"<box class="animate-spin" />"#, "the box needs one"),
        (
            r#"<box animate="bounce" />"#,
            "spin, pulse, beat, stretch, ping, timeout or none",
        ),
        (
            r#"<overlay timeout="3"><box /></overlay>"#,
            "timeout needs @close",
        ),
        (
            r#"<overlay swipe v-if="sys.busy" @close="sys.count = 0"><box /></overlay>"#,
            "swipe moves an overlay out of the window at its side",
        ),
        (
            r#"<overlay swipe swipe-open position="left"><box /></overlay>"#,
            "with a @close",
        ),
        (
            r#"<overlay position="bottom" swipe-open @close="sys.count = 0"><box /></overlay>"#,
            "swipe-open is for an overlay with position=\"left\"",
        ),
        (
            r#"<overlay position="left" swipe-open @close="sys.reset"><box /></overlay>"#,
            "swipe-open sets to true what @close sets to false",
        ),
        (
            r#"<overlay position="left" pinned><box /></overlay>"#,
            "pinned shows a hover overlay",
        ),
        (
            r#"<overlay restart="3"><box /></overlay>"#,
            "restart is for an overlay with a timeout",
        ),
        (
            r#"<overlay timeout="-3"><box /></overlay>"#,
            "timeout cannot be negative",
        ),
        (r#"<text class="opacity-50">x</text>"#, "opacity"),
    ];
    for (t, want) in cases {
        let (msg, _) = fail(&app(&format!("<col>{t}</col>")));
        assert!(msg.contains(want), "{t}\n  got:  {msg}\n  want: {want}");
    }
}

#[test]
fn what_is_not_used_costs_nothing() {
    let src =
        r#"<box class="opacity-100" :disabled="false" @click="sys.reset"><text>x</text></box>"#;
    let out = code(&app(src));
    for name in [
        "fn keydown",
        "fn context",
        "fn close",
        "ruvi_off",
        "::ruvi::Effect",
    ] {
        assert!(!out.contains(name), "{name}");
    }
}

/// As in Vue: the component's own handler, then the one it is given.
#[test]
fn handlers_add_up() {
    let src = format!(
        r#"{SYS}<component name="tick" props="model"><box @click="model = !model" /></component>
        <rscript>
        #[derive(ruvi::Store)]
        pub struct Page {{ pub on: bool }}
        </rscript>
        <template><tick v-model="page.on" @click="sys.reset" /></template>"#
    );
    let ui = ui(&src);
    let steps = &ui.boxes[0].action.as_ref().expect("clickable").steps;
    assert!(
        matches!(steps[..], [Step::Set { .. }, Step::Call(_)]),
        "{steps:?}"
    );
}

#[test]
fn lines_and_free_places() {
    let cases = [
        (
            r##"<line x1="0" y1="0" x2="9" stroke="1 #fff" />"##,
            "needs x1, y1, x2 and y2",
        ),
        (
            r##"<line x1="0%" y1="0" x2="9" y2="9" stroke="1 #fff" />"##,
            "the same unit",
        ),
        (r#"<line x1="0" y1="0" x2="9" y2="9" />"#, "needs a stroke"),
        (
            r##"<line x1="0" y1="0" x2="9" y2="9" stroke="1 #fff"><box /></line>"##,
            "holds nothing",
        ),
        (
            r#"<box v-for="p in sys.procs" virtual height="20" left="4" />"#,
            "can't have left or top",
        ),
    ];
    for (t, want) in cases {
        let (msg, _) = fail(&app(&format!("<scroll height=\"99\">{t}</scroll>")));
        assert!(msg.contains(want), "{t}\n  got:  {msg}\n  want: {want}");
    }
    // What is written out is worked out at build time.
    let c = code(&app(
        r##"<box left="10" top="50%"><line x1="0" y1="0" x2="30" y2="40" stroke="2 #fff" /></box>"##,
    ));
    assert!(
        c.contains("((10.0_f32) + 0.0, (0.5_f32 * ah.unwrap_or(0.0)) + 0.0)"),
        "{c}"
    );
    assert!(!c.contains(".extra[3] ="));
}

/// An action takes any values, checked against the Rust method.
#[test]
fn actions_take_values() {
    let with = |action: &str| {
        let part =
            format!(r#"<box v-for="(p, i) in sys.procs" @click="{action}"><text>x</text></box>"#);
        app(&part).replace(
            "pub fn reset(&mut self) {}",
            "pub fn reset(&mut self) {} pub fn put(&mut self, i: usize, name: &str, on: bool) {} pub fn go(&mut self, n: f32) {}",
        )
    };
    let c = code(&with("sys.put(i, 'a, b', p.cpu > 1)"));
    assert!(c.contains("if i < self.sys.procs.len() { self.sys.put(i, ::std::convert::Into::into("));
    code(&with("sys.go(p.cpu * 2)"));
    let wrong = |action: &str| fail(&with(action)).0;
    assert!(wrong("sys.go('fast')").contains("is a string but this needs a f32"));
    assert!(wrong("sys.put(i, 'a')").contains("write what Sys::put takes"));
    // Outside a list, too.
    let src = app(r#"<box @click="sys.pick(2)" />"#);
    assert!(code(&src).contains("self.sys.pick("));
}

/// A long list shown only by one virtual list costs what its window does.
#[test]
fn virtual_lists_compare_their_window() {
    let rows = r#"<scroll height="99"><box v-for="p in sys.procs" virtual height="20"><text>{{ p.name }}</text></box></scroll>"#;
    let plain = |s: &str| {
        app(s).replace(
            "pub fn label(&self) -> String { format!(\"{}\", self.secret) }",
            "",
        )
    };
    assert!(code(&plain(rows)).contains("::ruvi::__rows_changed(&self.sys.procs"));
    // Shown in another way as well, every row counts.
    let both = format!(r#"<col>{rows}<text v-for="p in sys.procs">{{{{ p.name }}}}</text></col>"#);
    assert!(!code(&plain(&both)).contains("__rows_changed"));
}

#[test]
fn a_window_without_a_frame() {
    let with = |attr: &str| app("<box />").replacen("<template", &format!("<template {attr}"), 1);
    assert!(code(&with("")).contains("frameless: false,"));
    assert!(code(&with("frameless")).contains("frameless: true,"));
    assert!(code(&with("frameless=\"false\"")).contains("frameless: false,"));
    let (m, line) = fail(&with("frameless=\"maybe\""));
    assert!(
        m.contains("frameless must be true or false, not 'maybe'"),
        "{m}"
    );
    assert!(line > 0);
}

#[test]
fn dates_in_expressions() {
    let show = |e: &str| app(&format!("<text>{{{{ {e} }}}}</text>"));
    let out = code(&show("format_date('2026-03-09', 'D MMM')"));
    assert!(out.contains("::ruvi::date::format("), "{out}");
    let (m, line) = fail(&show("format_date('2026-03-09')"));
    assert!(m.contains("format_date") && line > 0, "{m}");
    let (m, _) = fail(&show("format_date(3, 'D')"));
    assert!(m.contains("format_date") && m.contains("string"), "{m}");
}
