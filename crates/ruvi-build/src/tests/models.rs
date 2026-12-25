//! What props, `v-model`, events and imports refuse, and how they say it.

use super::*;

const PAGE: &str = r#"<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub on: bool,
    pub name: String,
    pub n: i32,
    pub tab: &'static str,
    pub rows: Vec<Row>,
    pub others: Vec<Other>,
}
#[derive(ruvi::Item)]
pub struct Row { pub name: String, pub on: bool, pub subs: Vec<Other> }
#[derive(ruvi::Item)]
pub struct Other { pub zip: i32 }
impl Row { pub fn shown(&self) -> String { self.name.clone() } }
impl Page {
    pub fn full(&self) -> String { self.name.clone() }
    pub fn take(&mut self, row: Row) {}
    pub fn look(&mut self, row: &Row) {}
    pub fn both(&mut self, a: i32, b: &str) {}
    pub fn one(&mut self, a: i32) {}
}
</rscript>"#;

/// A page that uses `<part>`, made of `rust` and a template.
fn part(rust: &str, body: &str, used: &str) -> Result<Ui, Error> {
    let file = format!("<rscript>\n{rust}\n</rscript>\n<template>{body}</template>");
    let main = format!(
        "{PAGE}<import src=\"part.rui\" /><template><col><text>top</text>\n{used}</col></template>"
    );
    with_files(&main, &[("app/part.rui", &file)])
}

fn props(fields: &str) -> String {
    format!("#[derive(ruvi::Props)]\npub struct Props {{ {fields} }}")
}

fn message(r: Result<Ui, Error>) -> String {
    r.map(|_| ()).expect_err("an error").to_string()
}

#[test]
fn bound_props_have_their_type() {
    let show = |field: &str, used: &str| part(&props(field), "<text>x</text>", used);
    for (field, used) in [
        ("pub p: u32", r#"<part :p="page.n" />"#),
        ("pub p: String", r#"<part :p="page.n" />"#),
        ("pub p: Option<String>", r#"<part :p="page.name" />"#),
        (
            "pub p: ruvi::Color",
            r##"<part :p="page.on ? #fff : #000" />"##,
        ),
        ("pub p: Vec<Row>", r#"<part :p="page.rows" />"#),
        ("pub p: Row", r#"<part v-for="r in page.rows" :p="r" />"#),
        (
            "pub p: Vec<Other>",
            r#"<part v-for="r in page.rows" :p="r.subs" />"#,
        ),
    ] {
        show(field, used).unwrap_or_else(|e| panic!("{field}: {e}"));
    }
    for (field, used, says) in [
        (
            "pub p: u32",
            r#"<part :p="page.name" />"#,
            "is a f32, but 'page.name' is a string",
        ),
        (
            "pub p: bool",
            r#"<part :p="page.n" />"#,
            "is a bool, but 'page.n' is a f32",
        ),
        (
            "pub p: String",
            r#"<part :p="page.on" />"#,
            "is a string, but 'page.on' is a bool",
        ),
        (
            "pub p: Option<bool>",
            r#"<part :p="page.n" />"#,
            "is a bool",
        ),
        (
            "pub p: bool",
            r#"<part :p="page.nope" />"#,
            "no pub field or getter 'nope'",
        ),
        (
            "pub p: Vec<Row>",
            r#"<part :p="page.others" />"#,
            "a Vec of Row, but 'page.others' is a Vec of Other",
        ),
        (
            "pub p: Vec<Row>",
            r#"<part :p="page.n" />"#,
            "it takes a list",
        ),
        (
            "pub p: Row",
            r#"<part v-for="r in page.others" :p="r" />"#,
            "a Row, but 'r' is a Other",
        ),
        (
            "pub p: Nope",
            r#"<part :p="page.n" />"#,
            "no <rscript> has a struct of that name",
        ),
        (
            "pub p: (u8, u8)",
            r#"<part :p="page.n" />"#,
            "type can't be used",
        ),
        (
            "pub p: Option<Row>",
            r#"<part />"#,
            "can be an Option of a number",
        ),
        (
            "pub model: String",
            r#"<part v-model="page.n" />"#,
            "is a string, but 'page.n' is a f32",
        ),
        (
            "pub model: String",
            r#"<part v-model="page.full" />"#,
            "is a getter",
        ),
        (
            "pub model: bool",
            r#"<part v-model.trim="page.on" />"#,
            "is for text",
        ),
        (
            "pub model: bool",
            r#"<part v-model.lazy="page.on" />"#,
            "v-model.lazy",
        ),
    ] {
        let m = message(show(field, used));
        assert!(m.contains(says), "{field} {used}: {m}");
    }
}

#[test]
fn only_v_model_lets_a_component_change_a_prop() {
    let flip = "<box @click=\"on = !on\"><text>x</text></box>";
    let use_it = |field: &str, body: &str, used: &str| part(&props(field), body, used);
    let m = message(use_it("pub on: bool", flip, r#"<part :on="page.on" />"#));
    assert!(m.contains("app/main.rui:24:1"), "the use site: {m}");
    assert!(
        m.contains("changes its prop 'on'") && m.contains("v-model:on="),
        "{m}"
    );
    let m = message(use_it("pub on: bool", flip, r#"<part on />"#));
    assert!(m.contains("which on="), "{m}");
    use_it("pub on: bool", flip, r#"<part v-model:on="page.on" />"#).expect("v-model");
    use_it(
        "pub on: bool",
        flip,
        r#"<part :on="page.on" @update:on="page.on = $event" />"#,
    )
    .expect("@update");
    let m = message(use_it(
        "pub on: bool",
        flip,
        r#"<part @update:off="page.on = $event" />"#,
    ));
    assert!(m.contains("no prop 'off'"), "{m}");
    let m = message(use_it(
        "pub on: bool",
        flip,
        r#"<part @update:on="page.name = $event" />"#,
    ));
    assert!(m.contains("'$event' is a bool"), "{m}");

    // Comparing it is not changing it, and neither is a prop of that name
    // on something else.
    let same = "<box :opacity=\"on == true ? 1 : 0.5\" @click=\"$emit('on')\"><text>x</text></box>";
    let rust = format!(
        "{}\n#[derive(ruvi::Emits)]\npub enum Emits {{ On }}",
        props("pub on: bool")
    );
    part(&rust, same, r#"<part :on="page.on" />"#).expect("only read");

    // Passed on: the outer use decides.
    let inner = format!(
        "<rscript>\n{}\n</rscript>\n<template>{flip}</template>",
        props("pub on: bool")
    );
    let outer = format!(
        "<import src=\"inner.rui\" /><rscript>\n{}\n</rscript>\n<template><box><inner v-model:on=\"lit\" /></box></template>",
        props("pub lit: bool")
    );
    let page = |used: &str| {
        let main =
            format!("{PAGE}<import src=\"outer.rui\" /><template><col>{used}</col></template>");
        with_files(
            &main,
            &[("app/outer.rui", &outer), ("app/inner.rui", &inner)],
        )
    };
    page(r#"<outer v-model:lit="page.on" />"#).expect("v-model all the way");
    page("<outer />").expect("its own state");
    let m = message(page(r#"<outer :lit="page.on" />"#));
    assert!(m.contains("<outer> changes its prop 'lit'"), "{m}");
}

#[test]
fn v_model_in_v_for() {
    let page = |body: &str| format!("{PAGE}<template><col>{body}</col></template>");
    let row = |rest: &str| {
        page(&format!(
            r#"<box v-for="r in page.rows" {rest}><text>{{{{ r.name }}}}</text></box>"#
        ))
    };
    ui(&row(r#"v-model="r.name""#));
    for (rest, says) in [
        (r#"v-model="r.on""#, "'r.on' is a bool"),
        (r#"v-model="r.shown""#, "not a getter"),
        (r#"v-model="r.nope""#, "no field or getter 'nope'"),
        (r#"v-model="r.name" autofocus"#, "autofocus can't be"),
        (r#"v-model="r.name" caret="page.n""#, "caret can't follow"),
        (r#"@click="r.shown = 'a'""#, "is a getter"),
        (r#"@click="r.on = 1""#, "'r.on' is a bool but '1' is a f32"),
    ] {
        let m = fail(&row(rest)).0;
        assert!(m.contains(says), "{rest}: {m}");
    }
    // A computed list is made again: a change to its items would be lost.
    let m = fail(
        r#"<rscript>
        #[derive(ruvi::Item)]
        pub struct Row { pub on: bool }
        let all: Vec<Row> = ref(vec![]);
        let some: Vec<Row> = computed(|| all.clone());
        </rscript>
        <template><col><box v-for="r in some" @click="r.on = true"><text>x</text></box></col></template>"#,
    );
    assert!(m.0.contains("'some' is computed"), "{}", m.0);
}

#[test]
fn events_carry_items_and_several_values() {
    let rust = format!(
        "{}\n#[derive(ruvi::Emits)]\npub enum Emits {{ Took(Row), Moved(i32, String) }}",
        props("pub row: Row")
    );
    let body = "<col><box @click=\"$emit('took', row)\"><text>a</text></box><box @click=\"$emit('moved', 1, 'b')\"><text>b</text></box></col>";
    let used = |on: &str| format!(r#"<part v-for="(r, i) in page.rows" :row="r" {on} />"#);
    for on in [
        r#"@took="page.take""#,
        r#"@took="page.look($event)""#,
        r#"@took="page.name = $event.shown""#,
        r#"@moved="page.both""#,
        r#"@moved="page.both($event.0, $event.1)""#,
        r#"@moved="page.one($event.0)""#,
    ] {
        part(&rust, body, &used(on)).unwrap_or_else(|e| panic!("{on}: {e}"));
    }
    for (on, says) in [
        (r#"@took="page.one($event)""#, "is not one"),
        (
            r#"@took="page.name = $event""#,
            "$event is a Row; use one of its fields",
        ),
        (r#"@took="page.name = $event.zip""#, "Row has no 'zip'"),
        (
            r#"@moved="page.n = $event""#,
            "carries 2 values: $event.0 (a f32), $event.1 (a string)",
        ),
        (r#"@moved="page.n = $event.2""#, "carries 2 values"),
        (
            r#"@moved="page.one($event.1)""#,
            "is a string but this needs a f32",
        ),
    ] {
        let m = message(part(&rust, body, &used(on)));
        assert!(m.contains(says), "{on}: {m}");
    }
    let m = message(part(
        &rust,
        &body.replace("'took', row", "'took', 3"),
        &used(""),
    ));
    assert!(m.contains("needs a Row"), "{m}");
    let m = message(part(&rust, &body.replace(", 'b'", ""), &used("")));
    assert!(m.contains("write $emit('moved', value, value)"), "{m}");
}

#[test]
fn imports_in_a_script() {
    let card = "<template><text>card</text></template>";
    let many = "<component name=\"one\"><text>1</text></component><component name=\"two\"><text>2</text></component>";
    let notes = "#[derive(ruvi::Store)]\npub struct Notes { pub n: i32 }";
    let files = [
        ("app/parts/big-card.rui", card),
        ("app/parts/many.rui", many),
        ("app/stores/notes.rs", notes),
    ];
    let page = |script: &str, body: &str| {
        let main = format!("<rscript>{script}</rscript>\n<template><col>{body}</col></template>");
        with_files(&main, &files)
    };
    for (script, body) in [
        (
            "import big-card from \"parts/big-card.rui\";",
            "<big-card />",
        ),
        (
            "\nimport BigCard from './parts/big-card.rui'\n",
            "<big-card />",
        ),
        ("import BigCard from \"parts/big-card\"", "<big-card />"),
        ("import { big-card, } from \"parts\";", "<big-card />"),
        (
            "import { one, two } from \"parts/many.rui\";",
            "<one /><two />",
        ),
        ("import \"parts/many.rui\";", "<one />"),
        (
            "// Parts.\nuse std::fmt;\nimport {\n  btn,\n  Checkbox,\n} from \"ruvi:kit\";",
            "<btn label=\"a\" />",
        ),
        (
            "import btn from \"ruvi:kit/buttons/btn\";",
            "<btn label=\"a\" />",
        ),
        (
            "import \"stores/notes.rs\";\n\nlet n = ref(1);",
            "<text>{{ n }} {{ notes.n }}</text>",
        ),
    ] {
        page(script, body).unwrap_or_else(|e| panic!("{script}: {e}"));
    }
    for (script, says) in [
        (
            "\n  import card from \"parts/big-card.rui\";",
            "app/main.rui:2:3: 'app/parts/big-card.rui' is the component <big-card>, not <card>",
        ),
        (
            "import { three } from \"parts/many.rui\";",
            "it has: one, two",
        ),
        (
            "import { nope } from \"ruvi:kit\";",
            "'ruvi:kit' has no component 'nope'",
        ),
        ("import { a as b } from \"parts\";", "keeps its own name"),
        ("import big-card;", "an import is import todo-item from"),
        ("import { } from \"parts\";", "imports nothing"),
        ("import x from \"stores/notes.rs\";", "used by its own name"),
        ("import \"nope.rui\";", "cannot read"),
        (
            "let n = ref(1);\nimport big-card from \"parts/big-card.rui\";",
            "imports go first",
        ),
        (
            "fn a() {}\nimport big-card from \"parts/big-card.rui\";",
            "imports go first",
        ),
    ] {
        let m = message(page(script, ""));
        assert!(m.contains(says), "{script}: {m}");
    }
    // From the project's folder, wherever the file is.
    let deep = "<rscript>import BigCard from \"@/parts/big-card.rui\";</rscript><template><big-card /></template>";
    let project = |script: &str, body: &str| {
        let main = format!("<rscript>{script}</rscript>\n<template><col>{body}</col></template>");
        with_files(
            &main,
            &[
                (
                    "app/Cargo.toml",
                    "[package]\nversion = \"1.0.0\"\nname = \"my-app\" # it\n[lib]\nname = \"x\"",
                ),
                ("app/ui/parts/big-card.rui", card),
                ("app/ui/pages/deep.rui", deep),
                ("app/ui/stores/notes.rs", notes),
                ("app/src/lone.rui", card),
            ],
        )
    };
    let all = "import { big-card } from \"@/parts\";\nimport \"ui/parts/big-card.rui\";\nimport \"@/ui/parts/big-card.rui\";\nimport \"@/stores/notes.rs\";\nimport \"ui/stores/notes.rs\";\nimport \"@/pages/deep.rui\";\nimport \"@/src/lone.rui\";";
    let ui = project(
        all,
        "<big-card /><deep /><lone /><text>{{ notes.n }}</text>",
    )
    .expect("loads");
    assert_eq!(ui.files.len(), 5, "each file once: {:?}", ui.files);
    for (script, says) in [
        ("import \"@my-app/parts/big-card.rui\";", "root is @/"),
        ("import { a } from \"@parts\";", "root is @/"),
        ("import \"@/nope.rui\";", "cannot read 'app/ui/nope.rui'"),
    ] {
        let m = message(project(script, ""));
        assert!(m.contains(says), "{script}: {m}");
    }
    // Only what is imported is there.
    let m = message(page(
        "import { btn } from \"ruvi:kit\";",
        "<checkbox v-model=\"a\" />",
    ));
    assert!(m.contains("import { checkbox } from \"ruvi:kit\""), "{m}");
    // The rest of the script keeps its lines.
    let e = page("import { btn } from \"ruvi:kit\";\nlet a = 5;", "");
    assert!(message(e).starts_with("app/main.rui:2:"));
}

#[test]
fn a_statement_behind_a_condition() {
    let c = code(&app(
        r#"<box @click="sys.busy && sys.count > 1 && sys.reset; sys.count = 2"><text>a</text></box>"#,
    ));
    assert!(c.contains("{ self.sys.reset();"), "{c}");
    assert!(c.contains("self.sys.count = "), "{c}");
    // A key goes on when the condition doesn't hold.
    let c = code(&app(
        r#"<box id="a" @keydown.right="sys.busy && sys.reset"><text>a</text></box>"#,
    ));
    assert!(c.contains("{ return false; }"), "{c}");
    let c = code(&app(
        r#"<box id="a" @keydown.right="sys.busy && sys.reset; sys.count = 1"><text>a</text></box>"#,
    ));
    assert!(!c.contains("{ return false; }"), "one is always run: {c}");
    // Known now: no condition is left, or no statement.
    let ui = ui(&app(
        r#"<box @click="1 == 1 && sys.reset; false && sys.reset; sys.busy == true && false && sys.save"><text>a</text></box>"#,
    ));
    let steps = &ui.boxes[0].action.as_ref().expect("a click").steps;
    assert!(matches!(steps[0], Step::Call(_)), "{steps:?}");
    // It isn't taken for one in a value.
    let c = code(&app(
        r#"<box id="b" @click="sys.status = sys.busy && sys.count > 1 ? 'a' : 'b'"><text>a</text></box>"#,
    ));
    assert!(c.contains("self.sys.status"), "{c}");
    let (m, _) = fail(&app(
        r#"<box @click="sys.count && sys.reset"><text>a</text></box>"#,
    ));
    assert!(m.contains("needs a bool"), "{m}");
}

#[test]
fn text_for_a_text_prop_is_text() {
    let part = r#"<rscript>
#[derive(ruvi::Props)]
pub struct Props { pub model: String, pub value: String }
</rscript><template><box @click="model = value"><text v-if="model == value">{{ value + 1 }}</text></box></template>"#;
    let main = format!("{SYS}<import src=\"opt.rui\" /><template><opt v-model=\"sys.status\" value=\"1\" /></template>");
    let ui = with_files(&main, &[("app/opt.rui", part)]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(ui.texts[0].literal(), "11");
}
