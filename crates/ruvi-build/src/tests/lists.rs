//! `v-for`: slots, virtual lists, scroll areas, nested lists and components
//! with state in rows.

use super::*;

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

#[test]
fn lists_fill_on_start() {
    let c = code(&app(
        r#"<col><text v-for="p in sys.procs">{{ p.name }}</text></col>"#,
    ));
    assert!(
        c.lines()
            .any(|l| l.trim_start().starts_with("s.ruvi_fill_") && l.ends_with("(true);")),
        "lists that start with items are shown"
    );
}

#[test]
fn a_key_is_what_an_item_is_known_by() {
    let list = |key: &str| {
        app(&format!(
            r#"<col><row v-for="(p, i) in sys.procs" {key}><text>{{{{ p.name }}}}</text></row></col>"#
        ))
    };
    code(&list(r#":key="p.name""#));
    code(&list(r#":key="i""#));
    for (key, says) in [
        (r#":key="p.nam""#, "one of p.name, p.cpu, not 'p.nam'"),
        (r#":key="p""#, "one of p.name, p.cpu, not 'p'"),
        (r#":key="p.tint""#, "one of p.name, p.cpu"),
        (r#"key="p.name""#, "key is bound: :key="),
    ] {
        let (m, _) = fail(&list(key));
        assert!(m.contains(says), "{key}: {m}");
    }
    let (m, _) = fail(&app(r#"<box :key="sys.load" />"#));
    assert!(m.contains("key goes on an element with v-for"), "{m}");
}

#[test]
fn scroll_areas_and_virtual_lists() {
    let (m, _) = fail(&app(r#"<scroll><text>x</text></scroll>"#));
    assert!(m.contains("needs a height"), "{m}");
    let c = code(&app(
        r#"<scroll class="h-20"><scroll class="max-h-10"><text>x</text></scroll></scroll>"#,
    ));
    assert!(c.contains("cx.extent(1, "), "one inside another");
    let (m, _) = fail(&app(r#"<col class="max-h-10"><text>x</text></col>"#));
    assert!(m.contains("max-height is for a <scroll>"), "{m}");
    let (m, _) = fail(&app(
        r#"<col><box v-for="p in sys.procs" virtual class="h-8"><scroll class="h-4"><text>{{ p.name }}</text></scroll></box></col>"#,
    ));
    assert!(m.contains("can't be in a virtual list's rows"), "{m}");
    let c = code(&app(
        r#"<row><scroll v-for="p in sys.procs" class="h-8"><text>{{ p.name }}</text></scroll></row>"#,
    ));
    let areas = c.matches("::ruvi::ScrollArea { index: ").count();
    assert_eq!(areas, 3, "one for each row");
    let (m, _) = fail(&app(
        r#"<col><text v-for="p in sys.procs" virtual>{{ p.name }}</text></col>"#,
    ));
    assert!(m.contains("fixed height"), "{m}");
    // A box without one is as tall as what is in it.
    let c = code(&app(
        r#"<scroll class="h-40"><col v-for="p in sys.procs" virtual><text>{{ p.name }}</text></col></scroll>"#,
    ));
    assert!(c.contains("::ruvi::layout::window_of("));
    assert!(c.contains("uneven: true") && c.contains("fn rows("));
    let (m, _) = fail(&app(r#"<text virtual>x</text>"#));
    assert!(m.contains("virtual goes on an element with v-for"), "{m}");
    let c = code(&app(
        r#"<scroll class="h-40"><row v-for="p in sys.procs" virtual class="h-8"><text>{{ p.name }}</text></row></scroll>"#,
    ));
    assert!(c.contains("::ruvi::ScrollArea { index: "));
    assert!(c.contains("::ruvi::layout::window("));
    assert!(c.contains("cx.extent(0, "), "the area's content height");
}

#[test]
fn popups_in_rows() {
    // One set of boxes, whatever the number of rows.
    let menu = r#"<overlay v-if="p.cpu > 1" position="anchor" @close="p.cpu = 0"><box class="p-2"><text>{{ p.name }}</text></box></overlay>"#;
    let row = |inside: &str| {
        app(&format!(
            r#"<col><box v-for="p in sys.procs" class="h-8">{inside}</box></col>"#
        ))
    };
    let c = code(&row(menu));
    assert!(
        c.contains("ruvi_open") && c.contains("fn ruvi_find_0"),
        "{c}"
    );
    assert_eq!(c.matches("::ruvi::Layer {").count(), 1);

    let (m, _) = fail(&app(
        r#"<box class="p-2 bg-white/5"><col v-for="p in sys.procs"><text>{{ p.name }}</text><overlay v-if="p.cpu > 1" position="anchor" @close="p.cpu = 0"><box><text>x</text></box></overlay></col></box>"#,
    ));
    assert!(m.contains("inside the same v-for row"), "{m}");
    let (m, _) = fail(&row(&format!(
        r#"<scroll class="h-4"><box>{menu}</box></scroll>"#
    )));
    assert!(m.contains("<scroll>"), "{m}");
    let (m, _) = fail(&row(
        r#"<overlay v-if="p.cpu > 1" @close="p.cpu = 0"><scroll class="h-20"><box v-for="q in sys.procs" virtual class="h-8"><text>{{ q.name }}</text></box></scroll></overlay>"#,
    ));
    assert!(
        m.contains("a list in a popup of a v-for row can't be virtual"),
        "{m}"
    );
}

#[test]
fn lists_of_any_depth() {
    // `Card` has cards, and so on.
    let deep = |n: usize| {
        let mut s = r#"<col v-for="c0 in board.cols"><text>{{ c0.name }}</text>"#.to_string();
        for k in 1..n {
            s += &format!(r#"<col v-for="c{k} in c{}.cards">"#, k - 1);
        }
        s + "<text>x</text>" + &"</col>".repeat(n)
    };
    let small = BOARD.replace(
        "pub cards: Vec<Card>,",
        "#[ruvi(max = 1)] pub cards: Vec<Card>,",
    );
    let small = small.replace("#[ruvi(max = 5)]", "");
    let src = |n| format!("{small}<template><col>{}</col></template>", deep(n));
    let c = code(&src(4));
    assert!(c.contains("cx.at[2] = cx.slot;"));
    code(&src(8));
    let (m, _) = fail(&src(9));
    assert!(m.contains('8'), "{m}");
    // The same list in the rows of another, and of itself.
    code(&app(
        r#"<col><row v-for="p in sys.procs"><text>{{ p.name }}</text><text v-for="q in sys.procs">{{ q.name }}{{ p.name }}</text></row></col>"#,
    ));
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
    assert!(c.contains("cx.at[0] = cx.slot;"));
    assert!(c.contains("for (r0, it0) in self.board.cols.iter().take(4).enumerate()"));
    assert!(
        c.contains("it.title") && c.contains("it0.name"),
        "inner and outer items"
    );
    assert!(c.contains("self.board.move_card(i0, i)"));
    assert!(c.contains("item.map(|item| (item / 5, item % 5))"));
    assert!(c.contains("parent: Some(0)"));

    let cases = [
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
            r#"<col v-for="c in board.cols"><col v-for="k in c.cards"><col v-for="z in k.cards"><text v-for="y in z.cards">x</text></col></col></col>"#,
            "too many slots",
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
    #[derive(ruvi::Store)]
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
    assert!(c.contains("v.fold_2[cx.at[0] * 5 + cx.slot].open"));
    assert!(c.contains("self.fold_1[i].bump()"));
    assert!(c.contains("self.fold_2[i0 * 5 + i].bump()"));
    assert!(
        c.contains("self.fold_1[i].open = !"),
        "assignments use the row too"
    );

    let (m, _) = fail(&format!(
        "{BOARD}{comp}<template><scroll class=\"h-20\"><col v-for=\"c in board.big\" virtual class=\"h-8\"><fold label=\"x\" /></col></scroll></template>"
    ));
    assert!(m.contains("can't be in a virtual list"), "{m}");
}

#[test]
fn a_list_too_long_for_its_rows_is_reported_in_every_build() {
    let c = code(&board(
        r#"<col><col v-for="c in board.cols"><text v-for="k in c.cards">{{ k.title }}</text></col></col>"#,
    ));
    let line = |what: &str| {
        let at = c.find(what).unwrap_or_else(|| panic!("no {what} in\n{c}"));
        c[..at].lines().last().unwrap_or_default().to_string()
    };
    line(r#"::ruvi::__cut("board.cols","#);
    let inner = line(r#"::ruvi::__cut("board.cols[..].cards","#);
    assert!(inner.contains("for ("), "in each outer row: {inner}");
    assert!(!inner.contains("debug_assertions"));
    // A virtual list shows all of its rows.
    let c = code(&app(
        r#"<col><scroll height="80"><row v-for="p in sys.procs" virtual height="20"><text>{{ p.name }}</text></row></scroll></col>"#,
    ));
    assert!(!c.contains("__cut"));
}

#[test]
fn a_v_for_can_count() {
    let ui1 = ui(&app(
        r#"<col><text v-for="(n, i) in 3">{{ n * 10 + i }}</text><text>last</text></col>"#,
    ));
    let said: Vec<_> = ui1
        .texts
        .iter()
        .map(|t| format!("{:?}", t.template))
        .collect();
    assert_eq!(ui1.texts.len(), 4);
    for (t, want) in said.iter().zip(["10", "21", "32", "last"]) {
        assert!(t.contains(want), "{t}: {want}");
    }
    // What is known not to show isn't in the app; the rest follows the state.
    let ui1 = ui(&app(
        r##"<col><col v-for="n in 2 * 2" v-if="n != 2"><box v-for="k in n" v-if="k < sys.count" bg="#ffffff" /></col></col>"##,
    ));
    assert_eq!(ui1.boxes.len(), 1 + 3 + 4, "not the second");
    // In the rows of a list, and with a component in it.
    let own = r#"<component name="dot" props="at"><box :width="at" class="h-1" /></component>"#;
    let page =
        app(r#"<col><row v-for="p in sys.procs"><dot v-for="n in 5" :at="n" /></row></col>"#)
            .replacen("<template>", &format!("{own}<template>"), 1);
    assert!(ui(&page).boxes.len() >= 5);

    for (list, want) in [
        ("n in sys.count", "known when the app is built"),
        ("n in 1000", "counts to 200 at most"),
        ("(a, b, c) in 3", "is written"),
        ("n in sys.nothing", "nothing"),
    ] {
        let (m, line) = fail(&app(&format!(r#"<col><box v-for="{list}" /></col>"#)));
        assert!(m.contains(want) && line > 0, "{m}");
    }
    for page in [
        r#"<col><box v-if="sys.busy" /><box v-for="n in 3" v-else /></col>"#,
        r#"<col><box v-for="n in 3" v-if="sys.busy" /><box v-else /></col>"#,
    ] {
        let (m, _) = fail(&app(page));
        assert!(m.contains("v-else"), "{m}");
    }
    // What fills a slot knows it too, and after it the name is free again.
    let own =
        r#"<component name="card" props="n"><col><text>{{ n }}</text><slot /></col></component>"#;
    let page =
        app(r#"<col><card v-for="n in 2" :n="n * 100"><text>{{ n + 40 }}</text></card></col>"#)
            .replacen("<template>", &format!("{own}<template>"), 1);
    let u = ui(&page);
    let said: Vec<_> = u
        .texts
        .iter()
        .map(|t| format!("{:?}", t.template))
        .collect();
    for (t, want) in said.iter().zip(["100", "41", "200", "42"]) {
        assert!(t.contains(want), "{t}: {want}");
    }
    let (m, _) = fail(&app(
        r#"<col><box v-for="n in 2" /><text>{{ n }}</text></col>"#,
    ));
    assert!(m.contains("'n'"), "{m}");
    // One element holds it, and that can't be the component itself.
    let own = r##"<component name="dot"><box v-for="n in 3" bg="#ffffff" /></component>"##;
    let page = app("<col><dot /></col>").replacen("<template>", &format!("{own}<template>"), 1);
    let (m, _) = fail(&page);
    assert!(m.contains("only one can be here"), "{m}");
    let (m, _) = fail(&app(r#"<col><row v-for="n in 3" id="same" /></col>"#));
    assert!(m.contains("id 'same' is used twice"), "{m}");
    let (m, _) = fail(&app(r#"<col><box v-for="n in 3" virtual /></col>"#));
    assert!(m.contains("virtual is for a v-for over a list"), "{m}");
}
