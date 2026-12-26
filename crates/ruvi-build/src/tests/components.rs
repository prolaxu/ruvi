//! Components, files, the built-in kit, icons and images.

use super::*;
use crate::codegen::generate;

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
        &[],
        r#"<import src="rui:kit" /><template/>"#,
        "is called 'ruvi:kit'",
    );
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
    .replace("<template>", r##"<import src="ruvi:kit" /><style><color name="accent" value="#ff00ff" /></style><template>"##));
    assert_eq!(ui.inputs.len(), 1);
    let accent = ui.colors.iter().find(|(n, _)| n == "accent").unwrap().1;
    assert_eq!(
        plain(accent),
        [1.0, 0.0, 1.0, 1.0],
        "the app's own token wins"
    );
    let (msg, _) = fail(
        &app("<page><btn label=\"Go\" @click=\"sys.nope\" /></page>")
            .replace("<template>", "<import src=\"ruvi:kit\" /><template>"),
    );
    // Reported where it was written, not inside the kit.
    assert!(
        msg.contains("has no method 'nope'") && !msg.contains("ruvi:kit"),
        "{msg}"
    );
}

#[test]
fn an_app_component_replaces_the_kits() {
    // Also its declared props, events and state: `select` has all of them.
    let own = |name: &str| {
        format!(
            r#"<import src="ruvi:kit" /><component name="{name}" props="mine"><text>{{{{ mine }}}}</text></component><template><{name} mine="yes" /></template>"#
        )
    };
    for name in ["btn", "chip", "select"] {
        let ui = ui(&own(name));
        assert_eq!(ui.texts[0].literal(), "yes", "{name}");
        assert!(ui.stores.is_empty(), "{name}");
    }
    // As a file, too.
    let main = r#"<import src="ruvi:kit" /><import src="btn.rui" /><template><btn mine="yes" /></template>"#;
    let file = "<rscript>\n#[derive(ruvi::Props)]\npub struct Props { pub mine: String }\n</rscript><template><text>{{ mine }}</text></template>";
    let ui = with_files(main, &[("app/btn.rui", file)]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(ui.texts[0].literal(), "yes");
}

#[test]
fn kit_props_are_checked() {
    let err = |body: &str| {
        let src = format!(r#"<import src="ruvi:kit" /><template>{body}</template>"#);
        fail(&src).0
    };
    let e = err(r#"<checkbox label="A" />"#);
    assert!(e.contains("needs v-model="), "{e}");
    let e = err(r#"<btn label="A" flat="maybe" />"#);
    assert!(e.contains("takes true or false"), "{e}");
    let e = err(r#"<textarea rows="many" v-model="x" />"#);
    assert!(e.contains("takes a number"), "{e}");
}

#[test]
fn every_builtin_module_parses() {
    for name in crate::kit::names() {
        let src = format!("<import src=\"{name}\" /><template/>");
        ui(&src);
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
            #[derive(ruvi::Store)]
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
        plain(ui.texts[0].color),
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
    let (msg, _) = fail(&app(r#"<box :class="{ 'm-2': sys.busy }" />"#));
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
    assert!(c.contains("::ruvi::ImageMeta { index: "));
    assert!(!c.contains("preload: true"));
    let img = |more: &str| {
        app(&format!(
            r#"<img :src="sys.status" class="w-4 h-4" {more} />"#
        ))
    };
    assert!(code(&img("preload")).contains("fit: 0, preload: true }"));
    assert!(code(&img("preload=\"false\"")).contains("preload: false }"));
    let (m, _) = fail(&img(":preload=\"sys.busy\""));
    assert!(m.contains("preload"), "{m}");
}

#[test]
fn window_app_id_and_icon() {
    let window = |attrs: &str| format!("<template title=\"a\" {attrs}><text>a</text></template>");
    let c = code(&window(""));
    assert!(c.contains("app_id: env!(\"CARGO_PKG_NAME\")"), "{c}");
    assert!(c.contains("icon: ::std::option::Option::None"), "{c}");
    let c = code(&window("app-id=\"org.example.Notes\""));
    assert!(c.contains("app_id: \"org.example.Notes\""), "{c}");
    for id in ["", "my app", "../x", ".x"] {
        let (m, _) = fail(&window(&format!("app-id=\"{id}\"")));
        assert!(m.contains("app-id is letters"), "{m}");
    }
    let (m, _) = fail(&window("icon=\"nope.png\""));
    assert!(m.contains("cannot read"), "{m}");
}

#[test]
fn component_files_with_their_own_state() {
    let fold = r#"<rscript>
#[derive(ruvi::Store)]
pub struct Fold {
    pub open: bool,
}
</rscript>
<template props="label" emits="toggled">
    <col>
        <row @click="open = !open; $emit('toggled')"><text>{{ label }}</text></row>
        <col v-if="open"><slot /></col>
    </col>
</template>"#;
    let main = format!(
        "{SYS}<import src=\"fold.rui\" /><template><col>\
         <fold label=\"A\" @toggled=\"sys.reset\"><text>a</text></fold>\
         <fold label=\"B\" /></col></template>"
    );
    let ui = with_files(&main, &[("app/fold.rui", fold)]).unwrap_or_else(|e| panic!("{e}"));
    let names: Vec<&str> = ui.stores.iter().map(|s| s.name.as_str()).collect();
    assert!(
        names.contains(&"fold_1") && names.contains(&"fold_2"),
        "a store per use: {names:?}"
    );
}

/// A component file like a Vue SFC: props and events declared in Rust.
const CHIP: &str = r#"<rscript>
#[derive(ruvi::Props)]
pub struct Props {
    pub label: String,
    #[ruvi(default = "2")]
    pub size: f32,
    pub dense: bool,
}

#[derive(ruvi::Emits)]
pub enum Emits {
    Removed,
    ValueChanged,
}
</rscript>
<template>
    <row @click="$emit('removed')"><text :size="size">{{ label }}</text></row>
</template>"#;

fn chip_app(use_site: &str) -> Result<Ui, Error> {
    let main =
        format!("{SYS}<import src=\"chip.rui\" /><template><col>{use_site}</col></template>");
    with_files(&main, &[("app/chip.rui", CHIP)])
}

#[test]
fn props_and_emits_declared_in_rust() {
    // Defaults: `size` from #[ruvi(default)], `dense` false as a bool.
    let ui = chip_app(r#"<chip label="A" @removed="sys.reset" @value-changed="sys.reset" />"#)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(ui.texts.len(), 1);
    // The declarations are taken out of the compiled Rust; the lines stay.
    for s in &ui.scripts {
        if let crate::model::Script::Inline { code, .. } = s {
            assert!(
                !code.contains("ruvi::Props") && !code.contains("enum Emits"),
                "{code}"
            );
        }
    }

    let err = |use_site: &str| {
        chip_app(use_site)
            .map(|_| ())
            .expect_err("an error")
            .to_string()
    };
    assert!(err(r#"<chip />"#).contains("needs label="), "required prop");
    assert!(err(r#"<chip label="A" size="big" />"#).contains("prop 'size' takes a number"));
    assert!(err(r#"<chip label="A" dense="maybe" />"#).contains("takes true or false"));
    assert!(err(r#"<chip label="A" colour="red" />"#).contains("has no prop 'colour'"));
    assert!(err(r#"<chip label="A" @remove="sys.reset" />"#)
        .contains("has no event 'remove'; its events are: removed, value-changed"));
    // The nearest name, of its own and of what goes on its root.
    for (written, meant) in [
        ("@remove=\"sys.reset\"", "removed"),
        ("@clik=\"sys.reset\"", "click"),
        ("lable=\"B\"", "label"),
        (":denze=\"true\"", "dense"),
        ("clas=\"p-2\"", "class"),
    ] {
        let e = err(&format!("<chip label=\"A\" {written} />"));
        assert!(e.ends_with(&format!("did you mean '{meant}'?")), "{e}");
    }
    assert!(err("<chp label=\"A\" />").ends_with("did you mean 'chip'?"));
}

#[test]
fn what_is_wrong_in_a_props_attribute() {
    let err = |attr: &str, ty: &str| {
        let part = format!("<rscript>\n#[derive(ruvi::Props)]\npub struct Props {{\n    #[ruvi({attr})]\n    pub size: {ty},\n}}\n</rscript><template><box /></template>");
        let main = format!("{SYS}<import src=\"part.rui\" /><template><part /></template>");
        let e = with_files(&main, &[("app/part.rui", &part)]).map(|_| ());
        e.expect_err("an error").to_string()
    };
    let e = err("defualt = 2", "f32");
    assert!(
        e.contains("part.rui:5:") && e.contains("a prop takes #[ruvi(default"),
        "{e}"
    );
    let e = err("default = \"big\"", "f32");
    assert!(
        e.contains("prop 'size' of <part>: its default, 'big', isn't"),
        "{e}"
    );
    assert!(err("default = 1", "bool").contains("isn't of its type"));
}

#[test]
fn props_declared_twice_or_outside_a_component() {
    let both = CHIP.replace("<template>", "<template props=\"label\">");
    let main = format!(
        "{SYS}<import src=\"chip.rui\" /><template><col><chip label=\"A\" /></col></template>"
    );
    let e = with_files(&main, &[("app/chip.rui", &both)])
        .map(|_| ())
        .expect_err("an error");
    assert!(e.to_string().contains("drop props="), "{e}");

    let app = format!(
        "{SYS}<rscript>\n#[derive(ruvi::Props)]\npub struct Props {{ pub a: f32 }}\n</rscript><template><col /></template>"
    );
    let e = parse::parse(&app, "app.rui")
        .map(|_| ())
        .expect_err("an error");
    assert!(
        e.to_string()
            .contains("goes in a component's own <rscript>"),
        "{e}"
    );
}

/// A component whose events carry values, and with two models.
const PICKER: &str = r#"<rscript>
#[derive(ruvi::Props)]
pub struct Props {
    pub id: u32,
    pub title: String,
}

#[derive(ruvi::Emits)]
pub enum Emits {
    Picked(u32),
    Named(String),
    Closed,
}
</rscript>
<template>
    <col>
        <row @click="$emit('picked', id)"><text>pick</text></row>
        <row @click="$emit('named', 'x' + title)"><text>name</text></row>
        <row @click="title = 'new'; $emit('closed')"><text>{{ title }}</text></row>
    </col>
</template>"#;

const PAGE: &str = r#"<rscript>
#[derive(ruvi::Store)]
pub struct Page {
    pub at: u32,
    pub name: String,
}

impl Page {
    pub fn pick(&mut self, id: u32) {
        self.at = id;
    }
    pub fn rename(&mut self, name: &str) {
        self.name = name.into();
    }
    pub fn reset(&mut self) {}
}
</rscript>"#;

fn picker(attrs: &str, part: &str) -> Result<Ui, Error> {
    let main = format!("{PAGE}<import src=\"picker.rui\" /><template><picker :id=\"page.at\" {attrs} /></template>");
    with_files(&main, &[("app/picker.rui", part)])
}

#[test]
fn events_with_a_value() {
    let ok = |attrs: &str| {
        let ui = picker(
            &format!("title=\"t\" {attrs}"),
            &PICKER.replace("title = 'new'; ", ""),
        );
        generate(&ui.unwrap_or_else(|e| panic!("{attrs}: {e}")))
    };
    // A method written alone takes the value, as in Vue; the id keeps its type.
    for call in ["page.pick", "page.pick($event)"] {
        let c = ok(&format!("@picked=\"{call}\""));
        assert!(c.contains("= self.page.at;"), "not through an f32");
        assert!(c.contains("self.page.pick(ev"), "{call}");
    }
    assert!(ok("@named=\"page.rename\"").contains("Into::into(ev"));
    ok("@named=\"page.name = $event\" @picked=\"page.at = $event * 2\"");
    assert!(!ok("@picked=\"page.reset\"").contains("let ev"), "not used");
    ok("@closed=\"page.reset\"");

    let err = |attrs: &str| {
        let r = picker(
            &format!("title=\"t\" {attrs}"),
            &PICKER.replace("title = 'new'; ", ""),
        );
        r.map(|_| ()).expect_err(attrs).to_string()
    };
    assert!(err("@picked=\"page.rename\"").contains("@picked carries a f32"));
    assert!(err("@picked=\"page.name = $event\"").contains("is a string but '$event' is a f32"));
    assert!(err("@closed=\"page.pick($event)\"").contains("carries no value"));
    assert!(err("@closed=\"page.at = $event\"").contains("carries a value"));
    assert!(err("@picked=\"page.reset($event)\"").contains("takes no arguments"));
}

#[test]
fn emits_are_checked_against_their_declaration() {
    let err = |from: &str, to: &str| {
        let part = PICKER.replace(from, to);
        assert_ne!(part, PICKER, "{from}");
        let r = picker("v-model:title=\"page.name\"", &part);
        r.map(|_| ()).expect_err(to).to_string()
    };
    assert!(err("'picked', id", "'picked'").contains("write $emit('picked', value)"));
    assert!(err("'closed'", "'closed', id").contains("carries no value"));
    assert!(err("'picked', id", "'picked', title").contains("needs a f32"));
    assert!(err("'closed'", "'update:title', title").contains("set the prop itself"));
    assert!(err("Picked(u32)", "Picked(u32, u32)").contains("write $emit('picked', value, value)"));
    assert!(err("Picked(u32)", "Picked(Vec<u32>)").contains("can carry numbers"));
    assert!(err("Picked(u32)", "Picked(Nope)").contains("event 'picked' can't carry that"));
}

#[test]
fn several_models() {
    let ui = picker("v-model:title=\"page.name\"", PICKER).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        generate(&ui).contains("self.page.name = "),
        "the child writes it"
    );
    let err = |attrs: &str| {
        let r = picker(attrs, PICKER);
        r.map(|_| ()).expect_err(attrs).to_string()
    };
    assert!(err("title=\"t\" v-model:nope=\"page.name\"").contains("no prop 'nope'"));
    assert!(err("title=\"t\" v-model:bg=\"page.name\"").contains("no prop 'bg'"));
    let (m, _) = fail("<template><box v-model:title=\"a.b\" /></template>");
    assert!(m.contains("v-model:title"), "{m}");
}

#[test]
fn fixed_props_cost_nothing() {
    let src = app(r#"<tag label="Hi" /><tag :label="sys.status" bold />"#).replace(
        "</rscript>",
        r##"</rscript>
        <component name="tag" props="label bold=false">
            <col><text>{{ bold ? upper(label) : label }}</text>
            <text v-if="label != ''">{{ label == 'Hi' && !bold ? 'yes' : 'no' }}</text></col>
        </component>"##,
    );
    let ui = ui(&src);
    assert_eq!(ui.texts[0].literal(), "Hi", "no longer an expression");
    assert_eq!(ui.texts[1].literal(), "yes");
    let c = generate(&ui);
    assert!(!c.contains("if false") && !c.contains("if true {"), "{c}");
    assert!(c.contains(r#"!= "")"#), "{c}");
}

#[test]
fn a_fixed_prop_given_state_is_named() {
    let src =
        |call: &str| app(call).replacen("<template", "<import src=\"ruvi:kit\" />\n<template", 1);
    let (m, _) = fail(&src(r#"<btn label="A" :flat="sys.busy" />"#));
    assert!(m.contains("<btn>'s 'flat' can't change with state"), "{m}");
    assert!(m.contains("two <btn>s with v-if"), "{m}");
    let (m, _) = fail(&src(r#"<btn-dropdown label="A" :outline="sys.busy" />"#));
    assert!(
        m.contains("<btn-dropdown>'s 'outline'"),
        "the app's own: {m}"
    );
    let (m, _) = fail(&src(r#"<avatar :icon="sys.status" />"#));
    assert!(
        m.contains("<avatar>'s 'icon' picks between icon names"),
        "{m}"
    );
    ui(&src(
        r#"<btn label="A" :color="sys.busy ? $primary : $negative" outline />"#,
    ));

    let (m, _) = fail(&app(
        r##"<text>{{ 'a' + (sys.busy ? #fff : #000) }}</text>"##,
    ));
    assert!(m.contains("can't be joined to a color"), "{m}");
    let (m, _) = fail(&app(r#"<box :border="sys.status" />"#));
    assert!(m.contains("pick between those"), "{m}");
}

/// A store in its own file is shared, like a Pinia store; one written in a
/// component is that component's own.
#[test]
fn a_store_in_its_own_file_is_shared() {
    let store = "#[derive(ruvi::Store)]\npub struct Nav { pub at: i32 }";
    let page = |own: &str| {
        format!(
            "<rscript src=\"../stores/nav.rs\" />{own}<template><text>{{{{ nav.at }}}}</text></template>"
        )
    };
    let (home, about) = (page(""), page(OWN));
    const OWN: &str =
        "<rscript>\n#[derive(ruvi::Store)]\npub struct Mine { pub n: i32 }\n</rscript>";
    let files = [
        ("app/stores/nav.rs", store),
        ("app/pages/home.rui", home.as_str()),
        ("app/pages/about.rui", about.as_str()),
    ];
    let main = "<import src=\"pages/home.rui\" /><import src=\"pages/about.rui\" />\
        <template><col><home /><about /><about /></col></template>";
    let ui = with_files(main, &files).unwrap_or_else(|e| panic!("{e}"));
    let names: Vec<&str> = ui.stores.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names.iter().filter(|n| **n == "nav").count(),
        1,
        "{names:?}"
    );
    assert_eq!(names.len(), 3, "and one of its own per <about>: {names:?}");
    assert_eq!(ui.scripts.len(), 2, "the file is compiled once");
}

/// An editor checks a page's file alone; its own state has bare names there
/// too, also in what it passes to components.
#[test]
fn a_page_checks_on_its_own() {
    let page = |body: &str| {
        format!(
            "<import src=\"ruvi:kit\" /><rscript>\n#[derive(ruvi::Store)]\npub struct Home {{ pub on: bool, pub n: i32 }}\n</rscript>\n{body}"
        )
    };
    let good = "<template><col><text>{{ n }}</text><toggle v-model=\"on\" label=\"On\" /><btn label=\"Add\" @click=\"n += 1\" /></col></template>";
    crate::check_str(&page(good), "home.rui").unwrap_or_else(|e| panic!("{e}"));
    let typo = good.replace("{{ n }}", "{{ m }}");
    let e = crate::check_str(&page(&typo), "home.rui").expect_err("a typo");
    assert!(e.to_string().contains("undefined name 'm'"), "{e}");
    // The app's window uses its stores by name.
    let window = good.replacen("<template>", "<template title=\"App\">", 1);
    assert!(crate::check_str(&page(&window), "app.rui").is_err());
}

#[test]
fn an_import_is_shown_as_written() {
    let e = parse::parse(
        "<import src=\"a<b.rui\" /><template><col /></template>",
        "app.rui",
    );
    let e = e.map(|_| ()).expect_err("an error").to_string();
    assert!(e.contains("a<b.rui"), "{e}");
}

#[test]
fn a_prop_that_only_says_where_it_starts() {
    let part = |attr: &str| {
        format!("<rscript>\n#[derive(ruvi::Props)]\npub struct Props {{\n    #[ruvi({attr})]\n    pub page: f32,\n}}\n</rscript><template><box @click=\"page += 1\"><text>{{{{ page }}}}</text></box></template>")
    };
    let main =
        format!("{SYS}<import src=\"part.rui\" /><template><part /><part page=\"5\" /></template>");
    let c = with_files(&main, &[("app/part.rui", &part("start, default = 1"))]);
    let c = c.unwrap_or_else(|e| panic!("{e}"));
    // The files are named by what is in them: other windows have theirs in the
    // same folder, and may begin with something else.
    let begins = |n: &str| {
        let mut all = c.scripts.iter().filter_map(|s| match s {
            crate::model::Script::Inline { name, code } if code.contains(n) => Some(name),
            _ => None,
        });
        let name = all.next().unwrap_or_else(|| panic!("{:?}", c.scripts));
        assert!(name.starts_with("own.part-"), "{name}");
        name
    };
    assert_ne!(begins("= 1"), begins("= 5"));
    let e = with_files(&main, &[("app/part.rui", &part("default = 1"))]);
    let e = e.map(|_| ()).expect_err("nothing takes the change");
    assert!(e.to_string().contains("changes its prop 'page'"), "{e}");
}

#[test]
fn an_id_that_a_component_uses_itself() {
    let part = "<rscript>\n#[derive(ruvi::Store)] pub struct Own { pub n: i32 }\nimpl Own { pub fn pick(&mut self) { self.n += 1; } }\n</rscript><template><box @click=\"pick\" /></template>";
    let main = |id: &str| {
        let main =
            format!("{SYS}<import src=\"part.rui\" /><template><part id=\"{id}\" /></template>");
        with_files(&main, &[("app/part.rui", part)]).map(|_| ())
    };
    main("other").unwrap_or_else(|e| panic!("{e}"));
    let e = main("pick").expect_err("two of that name").to_string();
    assert!(e.contains("has something called 'pick' itself"), "{e}");
}
