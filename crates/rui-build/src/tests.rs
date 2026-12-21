//! Validation and codegen tests. Layout results are tested by running the
//! generated code, in the examples.

use crate::model::*;
use crate::{compile_str, parse, Error};

fn ui(src: &str) -> Ui {
    parse::parse(src, "test.rui").unwrap_or_else(|e| panic!("{e}"))
}

fn code(src: &str) -> String {
    compile_str(src, "test.rui").unwrap_or_else(|e| panic!("{e}"))
}

/// The message and line of a schema error.
fn fail(src: &str) -> (String, u32) {
    match compile_str(src, "test.rui") {
        Err(Error::Schema { message, line, .. }) => (message, line),
        Err(e) => panic!("expected a schema error, got {e}"),
        Ok(_) => panic!("expected an error for {src}"),
    }
}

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

/// A store used by most tests, as a `.rui` `<rscript>`.
const SYS: &str = r##"<rscript>
#[derive(rui::Store)]
pub struct Sys {
    pub load: f32,
    pub accent: rui::Color,
    pub status: String,
    pub count: u32,
    #[rui(max = 3)]
    pub procs: Vec<Proc>,
    secret: u8,
}

#[derive(rui::Item)]
pub struct Proc {
    pub name: String,
    pub cpu: f32,
    pub tint: [f32; 4],
}

impl Sys {
    pub fn busy(&self) -> bool { self.load > 50.0 }
    pub fn label(&self) -> String { format!("{}", self.secret) }
    pub fn twice(&self) -> f32 { self.inner() * 2.0 }
    fn inner(&self) -> f32 { self.load }
    pub fn reset(&mut self) {}
    pub fn pick(&mut self, index: usize) { let _ = index; }
    pub fn save(&mut self) -> Result<(), String> { Ok(()) }
    fn hidden(&mut self) {}
}
</rscript>
"##;

/// `SYS` and a template.
fn app(template: &str) -> String {
    format!("{SYS}<template>{template}</template>")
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
    assert_eq!(
        b.bg,
        ([0.0, 0.0, 0.0, 1.0], parse::parse_hex("#102030").unwrap())
    );
    assert_eq!((b.shadow.x, b.shadow.y, b.shadow.blur), (1.0, 2.0, 3.0));
    assert_eq!(b.border, (1.0, parse::parse_hex("#102030").unwrap()));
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
fn clickable_boxes_get_interaction_defaults() {
    let ui = ui(r##"
        <template>
            <box id="go" hover-bg="#ffffff">
                <text>Go</text>
            </box>
            <box hover-lift="2" hover-scale="1.02" ripple="none" transition="300" />
        </template>"##);
    let go = ui.boxes[0].interact.as_ref().unwrap();
    assert_eq!(go.press_scale, 0.97);
    assert!(go.ripple.is_some());
    assert_eq!((go.boxes, go.texts), ((0, 1), (0, 1)));
    assert_eq!(ui.boxes[0].transition, 0.16);
    let card = ui.boxes[1].interact.as_ref().unwrap();
    assert_eq!(
        (card.press_scale, card.ripple, card.hover_lift),
        (1.0, None, 2.0)
    );
    assert_eq!(ui.boxes[1].transition, 0.3);
}

#[test]
fn stores_come_from_rust() {
    let ui = ui(&app("<box />"));
    assert_eq!(ui.stores.len(), 1);
    let s = &ui.stores[0];
    assert_eq!((s.name.as_str(), s.ty.as_str()), ("sys", "Sys"));
    assert!(s.whole, "label() reads a private field");
    let vars: Vec<(&str, VarType, Access)> = ui
        .vars
        .iter()
        .map(|v| (v.name.as_str(), v.ty, v.access))
        .collect();
    assert_eq!(
        vars,
        [
            ("load", VarType::F32, Access::Plain),
            ("accent", VarType::Color, Access::Plain),
            ("status", VarType::String, Access::Text),
            ("count", VarType::F32, Access::Num),
        ]
    );
    assert!(ui.vars[2].editable && !ui.vars[0].editable);
    let l = &ui.lists[0];
    assert_eq!((l.name.as_str(), l.max), ("procs", 3));
    let members: Vec<&str> = l.members.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(members, ["name", "cpu", "tint"]);
    // Slots: 4 vars, 1 list, then the whole store.
    let deps = |n: &str| {
        ui.getters
            .iter()
            .find(|g| g.name == n)
            .unwrap()
            .deps
            .iter()
            .map(|d| ui.dep_slot(*d))
            .collect::<Vec<_>>()
    };
    assert_eq!(deps("busy"), [0]);
    assert_eq!(deps("twice"), [0], "through a private helper");
    assert_eq!(deps("label"), [5]);
    assert_eq!(ui.slot_count(), 6);
    assert!(
        !ui.getters.iter().any(|g| g.name == "inner"),
        "private methods are not getters"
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
    assert_eq!(c.index.as_deref(), Some("procs"));
}

#[test]
fn generated_code() {
    let code = code(&app(r##"
        <col>
            <text>{{ sys.status }} {{ sys.count }}</text>
            <box @click="sys.save" />
            <row v-for="(p, i) in sys.procs" @click="sys.pick(i)"><text>{{ p.name }}</text></row>
        </col>"##));
    for want in [
        "mod rui_script_0",
        "pub use rui_script_0::*;",
        "::rui::__text(&self.sys.status)",
        "(self.sys.count as f32)",
        "::rui::report(\"sys.save\", &e)",
        "if i < self.sys.procs.len() { self.sys.pick(i); }",
    ] {
        assert!(code.contains(want), "missing `{want}` in:\n{code}");
    }
}

#[test]
fn fallible_actions_and_on_error() {
    let src = SYS.replace(
        "fn hidden(&mut self) {}",
        "pub fn on_error(&mut self, error: String) { self.status = error; }\n    pub fn init(&mut self) -> Result<(), String> { Ok(()) }",
    ) + r#"<template><box @click="sys.save" /></template>"#;
    let code = code(&src);
    for want in [
        "if let ::std::result::Result::Err(e) = self.sys.save() { self.sys.on_error(::std::string::ToString::to_string(&e)); }",
        "if let ::std::result::Result::Err(e) = s.sys.init() { s.sys.on_error(",
    ] {
        assert!(code.contains(want), "missing `{want}` in:\n{code}");
    }
}

#[test]
fn inputs_focus_and_keys() {
    let ui = ui(&app(r#"
        <box v-model="sys.status" @submit="sys.reset" maxlength="20" autofocus :bg="focused ? #111 : #222">
            <text>{{ sys.status }}</text>
        </box>"#));
    let i = &ui.inputs[0];
    assert_eq!((i.path.as_str(), i.max), ("sys.status", 20));
    assert_eq!(i.submit.as_ref().unwrap().path(), "sys.reset");
    assert_eq!(ui.autofocus, Some(0));
    assert_eq!(ui.slot_count(), 7, "plus the focus slot");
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
    assert!(code.lines().nth(1).unwrap().contains("derive(rui::Store)"));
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
        ("<store name=\"a\"/><template/>", "#[derive(rui::Store)]"),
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
        (r#"<box @click="sys.pick" />"#, "only be used inside v-for"),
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
fn lists_reserve_every_slot() {
    let ui = ui(&app(r##"
        <box id="table">
            <row v-for="p in sys.procs" id="proc" :bg="p.tint" hover-bg="#ffffff10">
                <text>{{ p.name }}</text>
                <box :width="p.cpu + '%'" height="4" />
                <text>{{ fixed(p.cpu, 1) }}%</text>
            </row>
        </box>"##));
    // table + 3 slots of (row, bar); 3 slots of 2 labels.
    assert_eq!(ui.boxes.len(), 1 + 3 * 2);
    assert_eq!(ui.texts.len(), 3 * 2);
    assert!(!ui.boxes[1].copy && ui.boxes[3].copy);
    let it = ui.boxes[5].interact.as_ref().unwrap();
    assert_eq!((it.boxes, it.texts), ((5, 7), (4, 6)), "slot 2's ranges");
    assert_eq!(
        ui.texts[5].clip_box,
        Some(5),
        "clipped to its own slot's row"
    );
}

fn with_files(main: &str, files: &[(&str, &str)]) -> Result<Ui, Error> {
    let files: Vec<(std::path::PathBuf, String)> = files
        .iter()
        .map(|(p, s)| (std::path::PathBuf::from(p), s.to_string()))
        .collect();
    let load = move |p: &std::path::Path| {
        files
            .iter()
            .find(|(f, _)| f == p)
            .map(|(_, s)| s.clone())
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no such file"))
    };
    parse::parse_with(main, "app/main.rui", &load, false)
}

#[test]
fn file_components_and_fallthrough() {
    let card = r#"<!-- A card. -->
        <template props="title tone=#222222">
            <box :bg="tone"><text>{{ title }}</text><slot /></box>
        </template>"#;
    let lib =
        r#"<component name="pill" props="label"><box><text>{{ label }}</text></box></component>"#;
    let main = format!(
        r#"{SYS}<import src="parts/card.rui" /><import src="parts/lib.rui" />
        <template>
            <card :title="sys.status" id="c" @click="sys.reset" v-if="sys.busy">
                <pill label="hi" />
            </card>
        </template>"#
    );
    let ui = with_files(
        &main,
        &[("app/parts/card.rui", card), ("app/parts/lib.rui", lib)],
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let b = &ui.boxes[0];
    assert_eq!(b.id.as_deref(), Some("c"), "id falls through to the root");
    assert_eq!(b.action.as_ref().unwrap().path(), "sys.reset");
    assert!(ui.root[0].show.is_some(), "so does v-if");
    assert_eq!(ui.texts.len(), 2);

    let bad = |files: &[(&str, &str)], main: &str, want: &str| {
        let e = with_files(main, files).expect_err("an error").to_string();
        assert!(e.contains(want), "got: {e}\nwant: {want}");
    };
    bad(&[], r#"<import src="x.rui" /><template/>"#, "cannot read");
    bad(
        &[("app/Big.rui", "<template><box/></template>")],
        r#"<import src="Big.rui" /><template/>"#,
        "it is the file's name",
    );
    bad(
        &[("app/a.rui", r#"<import src="main.rui" />"#)],
        r#"<import src="a.rui" /><template/>"#,
        "cycle",
    );
    bad(
        &[("app/parts/card.rui", card)],
        r#"<import src="parts/card.rui" /><template><card /></template>"#,
        "needs title=\"...\" or :title=",
    );
}

#[test]
fn builtin_kit_and_overrides() {
    let ui = ui(&app(r##"
        <page>
            <heading title="Hi" />
            <btn label="Go" @click="sys.reset" />
            <input v-model="sys.status" placeholder="Type" />
        </page>"##)
    .replace("<template>", r##"<import src="rui:kit" /><style><color name="accent" value="#ff00ff" /></style><template>"##));
    assert_eq!(ui.inputs.len(), 1);
    let accent = ui.colors.iter().find(|(n, _)| n == "accent").unwrap().1;
    assert_eq!(accent, [1.0, 0.0, 1.0, 1.0], "the app's own token wins");
    let (msg, _) = fail(
        &app("<page><btn label=\"Go\" @click=\"sys.nope\" /></page>")
            .replace("<template>", "<import src=\"rui:kit\" /><template>"),
    );
    // Reported where it was written, not inside the kit.
    assert!(
        msg.contains("has no method 'nope'") && !msg.contains("rui:kit"),
        "{msg}"
    );
}

#[test]
fn every_builtin_module_parses() {
    for name in crate::kit::NAMES {
        let src = format!("<import src=\"{name}\" /><template/>");
        ui(&src);
    }
}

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
    assert_eq!(b.border, (2.0, [1.0; 4]));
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
        "const STACK0_1: ::rui::layout::Stack = ::rui::layout::Stack { row: false, wrap: false, gap: 24.0,",
        "if cx.window >= 768.0 {",
        "if if cx.window >= 768.0 { true } else { false } {",
    ] {
        assert!(code.contains(want), "missing `{want}` in:\n{code}");
    }
}

#[test]
fn components_like_vue() {
    // Named slots with fallback, $emit, inline handlers, flags, color names
    // and fixed :class entries overriding the base utilities.
    let src = app(r##"
        <col>
            <sheet title="T" dense color="primary" @close="sys.count += 1">
                <text>body</text>
                <template #footer><text>custom</text></template>
            </sheet>
            <toggle id="a" />
            <toggle id="b" />
        </col>"##)
    .replace(
        "<template>",
        r##"<style><color name="primary" value="#ff0000" /></style>
        <component name="sheet" props="title dense=false color=$text" emits="close">
            <col class="p-4 h-10" :class="{ 'p-1 h-8': dense }">
                <slot name="header"><text :color="color">{{ title }}</text></slot>
                <box id="x" @click="$emit('close')" />
                <slot />
                <slot name="footer"><text>fallback</text></slot>
            </col>
        </component>
        <component name="toggle">
            <rscript>
            #[derive(rui::Store)]
            pub struct Toggle { pub on: bool, pub n: i32 }
            </rscript>
            <box @click="on = !on; n += 2" />
        </component>
        <template>"##,
    );
    let ui = ui(&src);
    let texts: Vec<String> = ui.texts.iter().map(|t| t.literal()).collect();
    assert_eq!(
        texts,
        ["T", "body", "custom"],
        "header fallback, default slot, footer given"
    );
    assert_eq!(
        ui.texts[0].color,
        [1.0, 0.0, 0.0, 1.0],
        "color=\"primary\" is $primary"
    );
    let NodeKind::Container(outer) = &ui.root[0].kind else {
        panic!()
    };
    let sheet = &outer.children[0];
    assert_eq!(
        sheet.height,
        Height::Px(32.0),
        "dense overrides h-10 with h-8"
    );
    let NodeKind::Container(c) = &sheet.kind else {
        panic!()
    };
    assert_eq!(c.padding.top, 4.0, "and p-4 with p-1");
    let x = ui
        .boxes
        .iter()
        .find(|b| b.id.as_deref() == Some("x"))
        .unwrap();
    let act = x.action.as_ref().unwrap();
    assert!(
        matches!(&act.steps[..], [Step::Set { op, .. }] if op == "+="),
        "the use site's handler"
    );
    let names: Vec<&str> = ui.stores.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        ["sys", "a", "b"],
        "a store per use of <toggle>, named by its id"
    );
    let code = code(&src);
    assert!(code.contains("self.a.on = !(self.a.on);"), "{code}");
    assert!(
        code.contains("self.b.n = ((self.b.n as f32) + ((2.0_f32))) as _;"),
        "{code}"
    );

    // Errors
    let (msg, _) = fail(&src.replace("$emit('close')", "$emit('open')"));
    assert!(msg.contains("doesn't list 'open'"), "{msg}");
    let (msg, _) = fail(&app(r#"<box :class="{ 'p-2': sys.busy }" />"#));
    assert!(msg.contains("can't change with state"), "{msg}");
    let (msg, _) = fail(&app(r#"<box @click="sys.label = 'x'" />"#));
    assert!(msg.contains("is a getter"), "{msg}");
}

#[test]
fn icons_and_drag() {
    // An icon is a text in the icon font (weight 0) holding its character;
    // :name picks between names written out.
    let ui = ui(&app(r#"
        <col>
            <icon name="search" />
            <icon :name="sys.count > 0 ? 'check' : 'close'" />
            <box @drag="sys.count = round($event.x * 10)" />
        </col>"#));
    assert_eq!(ui.texts[0].weight, 0);
    assert_eq!(ui.texts[0].literal(), "\u{f002}");
    assert!(ui.boxes.iter().any(|b| b.drag.is_some()));
    let c = code(&app(r#"<box @drag="sys.count = round($event.x * 10)" />"#));
    assert!(c.contains("fn drag(&mut self"), "a drag dispatch");
    assert!(c.contains("drag: true"), "the box captures the pointer");

    let (m, _) = fail(&app(r#"<icon name="serch" />"#));
    assert!(
        m.contains("unknown icon 'serch'") && m.contains("search"),
        "{m}"
    );
    let (m, _) = fail(&app(r#"<box @click="sys.count = round($event.x)" />"#));
    assert!(m.contains("@drag"), "{m}");
}

#[test]
fn images() {
    // :src needs a size; a file must exist; fit is checked.
    let (m, _) = fail(&app(r#"<img :src="sys.status" />"#));
    assert!(m.contains("needs a size"), "{m}");
    let (m, _) = fail(&app(r#"<img src="nope.png" />"#));
    assert!(m.contains("cannot read"), "{m}");
    let (m, _) = fail(&app(
        r#"<img :src="sys.status" fit="tile" class="w-4 h-4" />"#,
    ));
    assert!(m.contains("fit is cover, contain or fill"), "{m}");
    let c = code(&app(
        r#"<col><img :src="sys.status" class="w-4 h-4" /><img v-for="p in sys.procs" :src="p.name" class="w-4 h-4" /></col>"#,
    ));
    assert!(
        c.contains("let it = self.sys.procs.get("),
        "a list row's item"
    );
    assert!(c.contains("fn image(&self"), "an image dispatch");
    assert!(c.contains("::rui::ImageMeta { index: "));
}

#[test]
fn lists_fill_on_start() {
    let c = code(&app(
        r#"<col><text v-for="p in sys.procs">{{ p.name }}</text></col>"#,
    ));
    assert!(
        c.lines()
            .any(|l| l.trim_start().starts_with("s.rui_fill_") && l.ends_with("(true);")),
        "lists that start with items are shown"
    );
}

#[test]
fn scroll_areas_and_virtual_lists() {
    let (m, _) = fail(&app(r#"<scroll><text>x</text></scroll>"#));
    assert!(m.contains("needs a height"), "{m}");
    let (m, _) = fail(&app(
        r#"<scroll class="h-20"><scroll class="h-10"><text>x</text></scroll></scroll>"#,
    ));
    assert!(m.contains("inside another one"), "{m}");
    let (m, _) = fail(&app(
        r#"<col><text v-for="p in sys.procs" virtual>{{ p.name }}</text></col>"#,
    ));
    assert!(m.contains("fixed height"), "{m}");
    let (m, _) = fail(&app(r#"<text virtual>x</text>"#));
    assert!(m.contains("virtual goes on an element with v-for"), "{m}");
    let c = code(&app(
        r#"<scroll class="h-40"><row v-for="p in sys.procs" virtual class="h-8"><text>{{ p.name }}</text></row></scroll>"#,
    ));
    assert!(c.contains("::rui::ScrollArea { index: "));
    assert!(c.contains("::rui::layout::window("));
    assert!(c.contains("cx.extent(0, "), "the area's content height");
}

const BOARD: &str = r##"<rscript>
#[derive(rui::Store)]
pub struct Board {
    #[rui(max = 4)]
    pub cols: Vec<Col>,
    #[rui(max = 100)]
    pub big: Vec<Col>,
}

#[derive(rui::Item)]
pub struct Col {
    pub name: String,
    #[rui(max = 5)]
    pub cards: Vec<Card>,
    #[rui(max = 100)]
    pub many: Vec<Card>,
}

#[derive(rui::Item)]
pub struct Card {
    pub title: String,
    pub cards: Vec<Card>,
}

impl Board {
    pub fn open(&mut self, col: usize) { let _ = col; }
    pub fn move_card(&mut self, col: usize, card: usize) { let _ = (col, card); }
}
</rscript>
"##;

fn board(template: &str) -> String {
    format!("{BOARD}<template>{template}</template>")
}

#[test]
fn nested_v_for() {
    let c = code(&board(
        r#"<row v-for="(c, ci) in board.cols"><col>
            <text>{{ c.name }} ({{ c.cards.len }})</text>
            <box v-for="(k, ki) in c.cards" @click="board.move_card(ci, ki)">
                <text>{{ k.title }} in {{ c.name }}, {{ ci }}.{{ ki }}</text>
            </box>
            <box @click="board.open(ci)"><text>open</text></box>
        </col></row>"#,
    ));
    assert!(
        c.contains("v.board.cols[cx.slot].cards.len()"),
        "inner list length"
    );
    assert!(c.contains("cx.outer = cx.slot;"));
    assert!(c.contains("for (i0, it0) in self.board.cols.iter().take(4).enumerate()"));
    assert!(
        c.contains("it.title") && c.contains("it0.name"),
        "inner and outer items"
    );
    assert!(c.contains("self.board.move_card(i0, i)"));
    assert!(c.contains("item.map(|item| (item / 5, item % 5))"));
    assert!(c.contains("parent: Some(0)"));

    let cases = [
        (
            r#"<col v-for="c in board.cols"><text v-for="k in board.cols">x</text></col>"#,
            "repeats over a list of the outer item",
        ),
        (
            r#"<col v-for="c in board.cols"><text v-for="k in c.nope">x</text></col>"#,
            "their lists are: cards, many",
        ),
        (
            r#"<col v-for="c in board.cols"><text v-for="c in c.cards">x</text></col>"#,
            "already the outer v-for's",
        ),
        (
            r#"<col v-for="c in board.big"><text v-for="k in c.many">x</text></col>"#,
            "too many slots",
        ),
        (
            r#"<col v-for="c in board.cols"><col v-for="k in c.cards"><text v-for="z in k.cards">x</text></col></col>"#,
            "two deep at most",
        ),
        (
            r#"<col v-for="c in board.cols"><text v-for="k in c.cards" virtual class="h-8">x</text></col>"#,
            "can't be virtual",
        ),
        (
            r#"<col v-for="c in board.cols"><box v-for="(k, ki) in c.cards" @click="board.move_card(ki)"><text>x</text></box></col>"#,
            "name the index in v-for",
        ),
        (
            r#"<col v-for="(c, ci) in board.cols"><box v-for="(k, ki) in c.cards" @click="board.move_card(ki, ci)"><text>x</text></box></col>"#,
            "write board.move_card(ci, ki)",
        ),
        (
            r#"<col v-for="c in board.cols"><text>{{ c.cards }}</text></col>"#,
            "is a list: repeat it",
        ),
        (
            r#"<col v-for="(c, ci) in board.cols"><box v-for="(k, ki) in c.cards" @click="board.move_card(ci)"><text>x</text></box></col>"#,
            "write board.move_card(ci, ki)",
        ),
    ];
    for (t, want) in cases {
        let (m, _) = fail(&board(t));
        assert!(m.contains(want), "{t}: {m}");
    }
}

#[test]
fn stateful_components_in_v_for() {
    let comp = r#"
<component name="fold" props="label">
    <rscript>
    #[derive(rui::Store)]
    pub struct Fold {
        pub open: bool,
        pub hits: i32,
    }
    impl Fold {
        pub fn init(&mut self) {}
        pub fn bump(&mut self) { self.hits += 1; }
    }
    </rscript>
    <col>
        <box @click="open = !open"><text>{{ label }} {{ hits }}</text></box>
        <box @click="bump"><text>+</text></box>
        <text v-if="open">body</text>
    </col>
</component>
"#;
    let c = code(&format!(
        "{BOARD}{comp}<template><col v-for=\"c in board.cols\"><fold :label=\"c.name\" />\
         <col v-for=\"k in c.cards\"><fold :label=\"k.title\" /></col></col></template>"
    ));
    assert!(
        c.contains("pub fold_1: ::std::vec::Vec<Fold>,"),
        "a copy per row"
    );
    assert!(c.contains("fold_1: ::std::vec![::std::default::Default::default(); 4],"));
    assert!(
        c.contains("fold_2: ::std::vec![::std::default::Default::default(); 20],"),
        "4 x 5 nested slots"
    );
    assert!(c.contains("for r in 0..s.fold_1.len() { s.fold_1[r].init(); }"));
    assert!(
        c.contains("v.fold_1[cx.slot].open"),
        "layout reads the row's copy"
    );
    assert!(c.contains("v.fold_2[cx.outer * 5 + cx.slot].open"));
    assert!(c.contains("self.fold_1[i].bump()"));
    assert!(c.contains("self.fold_2[(i0 * 5 + i)].bump()"));
    assert!(
        c.contains("self.fold_1[i].open = !"),
        "assignments use the row too"
    );

    let (m, _) = fail(&format!(
        "{BOARD}{comp}<template><scroll class=\"h-20\"><col v-for=\"c in board.big\" virtual class=\"h-8\"><fold label=\"x\" /></col></scroll></template>"
    ));
    assert!(m.contains("can't be in a virtual list"), "{m}");
}
