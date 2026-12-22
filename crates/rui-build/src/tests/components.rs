//! Components, files, the built-in kit, icons and images.

use super::*;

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
fn component_files_with_their_own_state() {
    let fold = r#"<rscript>
#[derive(rui::Store)]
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
#[derive(rui::Props)]
pub struct Props {
    pub label: String,
    #[rui(default = "2")]
    pub size: f32,
    pub dense: bool,
}

#[derive(rui::Emits)]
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
    // Defaults: `size` from #[rui(default)], `dense` false as a bool.
    let ui = chip_app(r#"<chip label="A" @removed="sys.reset" @value-changed="sys.reset" />"#)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(ui.texts.len(), 1);
    // The declarations are taken out of the compiled Rust; the lines stay.
    for s in &ui.scripts {
        if let crate::model::Script::Inline { code, .. } = s {
            assert!(
                !code.contains("rui::Props") && !code.contains("enum Emits"),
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
        "{SYS}<rscript>\n#[derive(rui::Props)]\npub struct Props {{ pub a: f32 }}\n</rscript><template><col /></template>"
    );
    let e = parse::parse(&app, "app.rui")
        .map(|_| ())
        .expect_err("an error");
    assert!(
        e.to_string().contains("goes in a component's <rscript>"),
        "{e}"
    );
}
