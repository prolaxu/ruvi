//! Stores from Rust, actions, and what the generated code does with them.

use super::*;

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
fn generated_code() {
    let code = code(&app(r##"
        <col>
            <text>{{ sys.status }} {{ sys.count }}</text>
            <box @click="sys.save" />
            <row v-for="(p, i) in sys.procs" @click="sys.pick(i)"><text>{{ p.name }}</text></row>
        </col>"##));
    for want in [
        "mod ruvi_script_0",
        "pub use ruvi_script_0::*;",
        "::ruvi::__text(&self.sys.status)",
        "(self.sys.count as f32)",
        "::ruvi::report(\"sys.save\", &e)",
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

const PARTS: &str = r##"<rscript>
#[derive(ruvi::Store)]
pub struct App { pub player: Player, inner: Player }
#[derive(ruvi::Store)]
pub struct Player {
    pub volume: i32,
    #[ruvi(max = 3)]
    pub queue: Vec<Song>,
}
#[derive(ruvi::Item)]
pub struct Song { pub name: String, pub by: Person }
#[derive(ruvi::Item)]
pub struct Person { pub name: String }
impl App {
    pub fn loud(&self) -> bool { self.player.volume > 5 }
}
impl Player {
    pub fn next(&mut self) {}
    pub fn half(&self) -> i32 { self.volume / 2 }
}
</rscript>
"##;

#[test]
fn stores_in_stores() {
    let page = |t: &str| format!("{PARTS}<template><col>{t}</col></template>");
    let c = code(&page(
        r#"<text>{{ app.player.volume }} {{ app.player.half }}</text>
        <text v-if="app.loud">loud</text>
        <box class="h-8" @click="app.player.next"><text>next</text></box>
        <box class="h-8" @click="app.player.volume += 1"><text>up</text></box>
        <text v-for="s in app.player.queue">{{ s.name }} by {{ s.by.name }}</text>"#,
    ));
    assert!(c.contains("self.app.player.next()"));
    assert!(c.contains("self.app.player.volume"));
    assert!(c.contains("it.by.name"));
    // It is a field of the other, not of `UiState`.
    assert!(!c.contains("pub player:  ") && !c.contains("app.player: Player"));
    assert_eq!(c.matches("pub app: App,").count(), 1);

    let cases = [
        ("<text>{{ app.player }}</text>", "'app.player' is a store"),
        ("<text>{{ player.volume }}</text>", "app.player"),
        (
            "<text>{{ app.player.nope }}</text>",
            "store 'app.player' (Player) has no pub field or getter 'nope'",
        ),
        (
            "<text>{{ app.inner.volume }}</text>",
            "no pub field or getter 'inner'",
        ),
        (
            r#"<box class="h-8" @click="app.player"><text>x</text></box>"#,
            "is a store; call one of its methods",
        ),
        (
            r#"<text v-for="s in app.player.queue">{{ s.by }}</text>"#,
            "by.name",
        ),
    ];
    for (t, want) in cases {
        let (m, _) = fail(&page(t));
        assert!(m.contains(want), "{t}: {m}");
    }
}
