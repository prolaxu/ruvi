//! Named slots, `$slots`, what a slot gives to what fills it, and props
//! taken from a component around.

use super::*;

/// `<panel>` with a slot of each kind, and a page that uses it.
fn page(body: &str) -> String {
    format!(
        r##"{SYS}<component name="panel" props="title=none">
            <col>
                <row v-if="$slots.before" id="bar"><slot name="before" /></row>
                <text v-else>no before</text>
                <slot><text>nothing</text></slot>
                <slot name="no-option"><text>{{{{ title }}}}</text></slot>
                <text v-if="!$slots['no-option'] && $slots.default">plain</text>
            </col>
        </component>
        <template>{body}</template>"##
    )
}

fn texts(src: &str) -> Vec<String> {
    ui(src).texts.iter().map(|t| t.literal()).collect()
}

#[test]
fn slots_by_name_and_whether_given() {
    assert_eq!(
        texts(&page("<panel />")),
        ["no before", "nothing", "none"],
        "every fallback"
    );
    let all = r#"<panel>
        <template #before><text>a</text><text>b</text></template>
        <text>body</text>
        <template v-slot:no-option><text>empty</text></template>
    </panel>"#;
    assert_eq!(texts(&page(all)), ["a", "b", "body", "empty"]);
    let default = r#"<panel><template #default><text>body</text></template></panel>"#;
    assert_eq!(
        texts(&page(default)),
        ["no before", "body", "none", "plain"]
    );
}

#[test]
fn an_absent_slot_costs_nothing() {
    let none = ui(&page("<panel />"));
    assert!(none.boxes.is_empty(), "no box for the row of a slot");
    assert!(none.root[0].show.is_none(), "and no condition left");
}

#[test]
fn a_slot_passed_on() {
    let src = |body: &str| {
        page(body).replacen(
            "<template>",
            r##"<component name="outer"><box>
                <panel>
                    <template #before v-if="$slots.before"><slot name="before" /></template>
                    <text>x</text>
                </panel>
            </box></component><template>"##,
            1,
        )
    };
    let without = texts(&src("<outer />"));
    assert_eq!(without, ["no before", "x", "none", "plain"]);
    let with = "<outer><template #before><text>mine</text></template></outer>";
    assert_eq!(texts(&src(with)), ["mine", "x", "none", "plain"]);
}

#[test]
fn a_slot_can_be_conditional() {
    let src = page("<panel><text>x</text></panel>")
        .replace("<slot>", r#"<slot v-if="sys.busy">"#)
        .replace(
            "</slot>\n                <slot name=\"no",
            "</slot><text v-else>idle</text>\n                <slot name=\"no",
        );
    let ui = ui(&src);
    let NodeKind::Container(col) = &ui.root[0].kind else {
        panic!()
    };
    let shown = col.children.iter().filter(|c| c.show.is_some()).count();
    assert_eq!(shown, 2, "what fills it, and the v-else after it");
}

#[test]
fn slots_are_checked() {
    let err = |body: &str| fail(&page(body)).0;
    let e = err("<panel><template #befor><text>a</text></template></panel>");
    assert!(
        e.contains("component 'panel' has no slot 'befor'; did you mean 'before'?"),
        "{e}"
    );
    assert!(e.contains("before, default, no-option"), "{e}");
    let e = err("<panel><template #before /><template v-slot:before /></panel>");
    assert!(e.contains("given slot 'before' twice"), "{e}");
    let e = err("<panel><template #default /><text>a</text></panel>");
    assert!(e.contains("goes in there"), "{e}");
    let e = err("<col><template #before><text>a</text></template></col>");
    assert!(e.contains("directly inside that component's tag"), "{e}");
    let e = err(r#"<panel><template #before v-if="sys.busy" /></panel>"#);
    assert!(e.contains("can't change with state"), "{e}");
    let e = err(r#"<panel><template #before class="p-2" /></panel>"#);
    assert!(e.contains("unknown attribute 'class'"), "{e}");
    let e = err("<panel>Hello</panel>");
    assert!(e.contains("wrap it in <text>"), "{e}");
    let e = err("<text>{{ $slots.before }}</text>");
    assert!(e.contains("only works inside a component"), "{e}");
    let (e, line) = fail(&page("<panel />").replace("$slots.before", "$slots.befor"));
    assert!(e.contains("has no slot 'befor'"), "{e}");
    assert_eq!(line, SYS.lines().count() as u32 + 3);

    let own = |slot: &str| {
        fail(&app("<tag><text>a</text></tag>").replacen(
            "<template>",
            &format!(r#"<component name="tag"><col>{slot}</col></component><template>"#),
            1,
        ))
        .0
    };
    assert!(own("").contains("<tag> doesn't show what is put in it: it has no <slot/>"));
    assert!(own("<slot name=\"a b\" />").contains("slot name 'a b'"));
    assert!(own("<slot :name=\"x\" />").contains("name is fixed"));
    assert!(own("<slot class=\"p-2\" />").contains("unknown attribute 'class'"));
    assert!(own("<slot v-for=\"x in sys.procs\" />").contains("wrap it in a <col>"));
}

/// A component that repeats over a list of the page's, and gives each item.
const LISTING: &str = r##"<rscript>
#[derive(ruvi::Props)]
pub struct Props { pub rows: Vec<Proc> }
</rscript>
<template>
    <col>
        <row v-for="(p, i) in rows">
            <slot name="row" :item="p" :index="i"><text>{{ p.name }}</text></slot>
        </row>
    </col>
</template>"##;

fn listing(body: &str) -> Result<Ui, Error> {
    let main = format!("{SYS}<import src=\"listing.rui\" /><template><col>{body}</col></template>");
    with_files(&main, &[("app/listing.rui", LISTING)])
}

#[test]
fn a_slot_gives_values() {
    let got = |body: &str| {
        let ui = listing(body).unwrap_or_else(|e| panic!("{e}"));
        crate::codegen::generate(&ui)
    };
    let fallback = got(r#"<listing :rows="sys.procs" />"#);
    let named = got(
        r#"<listing :rows="sys.procs"><template #row="{ item, index }"><text>{{ item.name }}</text><text>{{ index }}</text></template></listing>"#,
    );
    assert!(fallback.contains(".name"), "{fallback}");
    assert!(named.contains(".name"), "{named}");
    // In a component, over a prop of the same name, and with what it sets.
    got(
        r#"<listing :rows="sys.procs"><template #row="{ item }"><text :color="item.tint" >{{ item.cpu > 1 ? 'a' : 'b' }}</text><box v-model="item.name"><text>{{ item.name }}</text></box></template></listing>"#,
    );
    let err = |body: &str| listing(body).map(|_| ()).expect_err(body).to_string();
    let e = err(
        r#"<listing :rows="sys.procs"><template #row="{ itm }"><text>a</text></template></listing>"#,
    );
    assert!(e.contains("gives no 'itm'; it gives: index, item"), "{e}");
    let e =
        err(r#"<listing :rows="sys.procs"><template #row="r"><text>a</text></template></listing>"#);
    assert!(e.contains("in braces: { item }"), "{e}");
    let e = err(
        r#"<listing :rows="sys.procs"><template #row="{ item }"><text>{{ item.nme }}</text></template></listing>"#,
    );
    assert!(e.contains("have no field or getter 'nme'"), "{e}");
}

/// The page's `v-for` names mean the page's rows in what fills a slot,
/// whatever the component calls its own.
#[test]
fn names_in_a_slot_are_the_pages() {
    let main = format!(
        r#"{BOARD}<component name="twice"><col><col v-for="(c, i) in board.big"><text>{{{{ c.name }}}}</text><slot :of="c.name" /></col></col></component>
        <template><col>
            <row v-for="(c, i) in board.cols" @click="board.open(i)">
                <twice><text :size="12">{{{{ c.name }}}}</text></twice>
            </row>
            <twice><template #default="{{ of }}"><row v-for="c in board.cols"><text>{{{{ of + c.name }}}}</text></row></template></twice>
        </col></template>"#
    )
    .replace("max = 100", "max = 3");
    let ui = ui(&main);
    let list_of = |t: &GenText| -> Vec<usize> {
        let mut out = Vec::new();
        for s in &t.template {
            if let Segment::Expr { expr, .. } = s {
                expr.each_sym(&mut |s| {
                    if let crate::expr::Sym::Item { list, .. } = s {
                        out.push(*list);
                    }
                });
            }
        }
        out
    };
    let name = |l: usize| ui.lists[l].name.clone();
    let first: Vec<&GenText> = ui.texts.iter().filter(|t| !t.copy).collect();
    let lists = |t: &GenText| list_of(t).into_iter().map(name).collect::<Vec<_>>();
    assert_eq!(lists(first[0]), ["big"], "the component's own c");
    assert_eq!(lists(first[1]), ["cols"], "the page's c in the slot");
    assert_eq!(lists(first[2]), ["big"]);
    assert_eq!(
        lists(first[3]),
        ["big", "cols"],
        "what the slot gives next to the page's own c"
    );
}

#[test]
fn use_site_classes_add_up() {
    let src = |used: &str| {
        app(used).replacen(
            "<template>",
            r##"<component name="tag" props="flat=false"><box class="p-4 w-fit bg-[#111111]" :class="{ 'bg-[#222222]': flat }"><text>a</text></box></component><template>"##,
            1,
        )
    };
    let bg = |used: &str| ui(&src(used)).boxes[0].bg.0[0];
    let grey = |n: u8| f32::from(n) / 255.0;
    assert_eq!(bg("<tag />"), grey(0x11));
    assert_eq!(bg("<tag flat />"), grey(0x22));
    // Both `:class`es count, the use site's last.
    assert_eq!(
        bg(r#"<tag flat :class="{ 'bg-[#333333]': true }" />"#),
        grey(0x33)
    );
    assert_eq!(bg(r##"<tag flat class="bg-[#444444]" />"##), grey(0x44));
    assert_eq!(
        ui(&src(r#"<tag class="w-40" />"#)).root[0].width,
        Width::Px(160.0)
    );
    let bound = ui(&src(
        r#"<tag :flat="sys.busy" :class="{ 'bg-[#333333]': sys.count > 1 }" />"#,
    ));
    let bg = bound.boxes[0].bind_bg.as_ref().expect("it follows state");
    let mut syms = 0;
    bg.each_sym(&mut |_| syms += 1);
    assert_eq!(syms, 2, "both conditions: {bg:?}");
}

#[test]
fn a_color_prop_takes_a_tokens_name() {
    let part = r##"<rscript>
#[derive(ruvi::Props)]
pub struct Props {
    #[ruvi(default = "danger")]
    pub track_color: ruvi::Color,
    pub label_color: Option<ruvi::Color>,
}
</rscript><template><box :bg="track_color"><text v-if="label_color.is_some()" :color="label_color">a</text></box></template>"##;
    let used = |attrs: &str| {
        let main = format!("{SYS}<style><color name=\"danger\" value=\"#ff0000\" /><color name=\"good\" value=\"#00ff00\" /></style><import src=\"bar.rui\" /><template><bar {attrs} /></template>");
        with_files(&main, &[("app/bar.rui", part)])
    };
    let ok = |attrs: &str| used(attrs).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        plain(ok("").boxes[0].bg.0),
        [1.0, 0.0, 0.0, 1.0],
        "the default"
    );
    let ui = ok("track-color=\"good\" label-color=\"danger\"");
    assert_eq!(plain(ui.boxes[0].bg.0), [0.0, 1.0, 0.0, 1.0]);
    assert_eq!(plain(ui.texts[0].color), [1.0, 0.0, 0.0, 1.0]);
    ok("track-color=\"#123\" label-color=\"$good\"");
    let e = used("track-color=\"goood\"")
        .map(|_| ())
        .expect_err("no such token");
    assert!(e.to_string().contains("did you mean 'good'?"), "{e}");
}

#[test]
fn an_optional_prop_not_given_leaves_the_attribute_out() {
    let part = r##"<rscript>
#[derive(ruvi::Props)]
pub struct Props {
    pub height: Option<f32>,
    pub picked: Option<bool>,
    pub open: Option<bool>,
}
</rscript><template><box class="h-10" :height="height" :aria-selected="picked" @click="open = true"><text>a</text></box></template>"##;
    let used = |attrs: &str| {
        let main = format!("{SYS}<import src=\"bar.rui\" /><template><bar {attrs} /></template>");
        with_files(&main, &[("app/bar.rui", part)]).unwrap_or_else(|e| panic!("{e}"))
    };
    let ui = used("");
    assert_eq!(ui.root[0].height, Height::Px(40.0), "the class's");
    assert!(ui.boxes[0].aria.is_none());
    let action = ui.boxes[0].action.as_ref().expect("a click");
    assert!(action.steps.is_empty(), "nothing to set");
    assert_eq!(used("height=\"12\"").root[0].height, Height::Px(12.0));
}

/// `<cell>` takes `dense` and `tone` from the `<grid>` it is in.
const CELL: &str = r#"<rscript>
#[derive(ruvi::Props)]
pub struct Props {
    #[ruvi(from = "grid")]
    pub dense: bool,
    #[ruvi(from = "grid", default = 7)]
    pub size: f32,
}
</rscript>
<template><box :class="{ 'h-1': dense }"><text>{{ size }}</text></box></template>"#;
const GRID: &str = r#"<rscript>
#[derive(ruvi::Props)]
pub struct Props {
    pub dense: bool,
    #[ruvi(default = 1)]
    pub size: f32,
}
</rscript>
<template><col><slot /></col></template>"#;
/// A component in between, with rows of its own that it calls `p` too.
const BETWEEN: &str = r#"<template><col v-for="p in sys.procs"><cell /><slot /></col></template>"#;

fn grid(cell: &str, body: &str) -> Result<Ui, Error> {
    let main = format!("{SYS}<import src=\"cell.rui\" /><import src=\"grid.rui\" /><import src=\"between.rui\" /><template><col>{body}</col></template>");
    with_files(
        &main,
        &[
            ("app/cell.rui", cell),
            ("app/grid.rui", GRID),
            ("app/between.rui", BETWEEN),
        ],
    )
}

#[test]
fn props_from_a_component_around() {
    let texts = |body: &str| -> Vec<String> {
        let ui = grid(CELL, body).unwrap_or_else(|e| panic!("{e}"));
        let own = ui.texts.iter().filter(|t| !t.copy);
        own.map(|t| t.literal()).collect()
    };
    assert_eq!(texts("<cell />"), ["7"], "none around: its default");
    assert_eq!(
        texts("<grid><cell /></grid>"),
        ["1"],
        "the grid's own default"
    );
    assert_eq!(
        texts(r#"<grid size="3"><row><cell /><cell size="5" /></row></grid>"#),
        ["3", "5"]
    );
    assert_eq!(
        texts(r#"<grid size="3"><cell /><grid size="4"><cell /></grid><cell /></grid>"#),
        ["3", "4", "3"],
        "the nearest"
    );
    assert_eq!(
        texts(r#"<grid size="3"><between><cell /></between></grid><cell />"#),
        ["3", "3", "7"],
        "through components in between, and not after it"
    );
    let ui = grid(CELL, "<grid dense><cell /></grid>").unwrap_or_else(|e| panic!("{e}"));
    let NodeKind::Container(col) = &ui.root[0].kind else {
        panic!()
    };
    let NodeKind::Container(grid) = &col.children[0].kind else {
        panic!()
    };
    assert_eq!(grid.children[0].height, Height::Px(4.0));
}

#[test]
fn a_prop_from_around_that_follows_state() {
    // The page's row `p`, read in a component with a row `p` of its own.
    let ui = grid(
        CELL,
        r#"<row v-for="p in sys.procs"><grid :size="p.cpu"><between /></grid></row>"#,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let Segment::Expr { expr, .. } = &ui.texts[0].template[0] else {
        panic!("it follows state")
    };
    let mut lists = Vec::new();
    expr.each_sym(&mut |s| {
        if let crate::expr::Sym::Item { list, .. } = s {
            lists.push(*list);
        }
    });
    assert_eq!(lists.len(), 1);
    assert_eq!(ui.lists[lists[0]].within, None, "the outer row's");
}

#[test]
fn from_is_checked() {
    let err = |cell: &str, body: &str| grid(cell, body).map(|_| ()).expect_err(cell).to_string();
    let e = err(&CELL.replacen("\"grid\"", "\"gird\"", 1), "<cell />");
    assert!(
        e.contains("cell.rui:5:1: prop 'dense' of <cell>: from = \"gird\": there is no component 'gird'; did you mean 'grid'?"),
        "{e}"
    );
    let e = err(
        &CELL
            .replacen("pub dense", "pub dens", 1)
            .replace("dense }", "dens }"),
        "<cell />",
    );
    assert!(e.contains("<grid> has no prop 'dens'"), "{e}");
    let e = err(
        &CELL
            .replacen("dense: bool", "dense: f32", 1)
            .replace(": dense }", ": dense > 1 }"),
        "<cell />",
    );
    assert!(e.contains("has another type"), "{e}");
    let e = err(
        &CELL.replacen("<box ", "<box @click=\"dense = true\" ", 1),
        "<cell />",
    );
    assert!(e.contains("changes its prop 'dense'"), "{e}");
}

/// `<tray>` finds the names of its `<cup>`s.
fn tray(body: &str) -> Result<Ui, Error> {
    let tray = "<rscript>#[derive(ruvi::Props)]\npub struct Props {\n#[ruvi(each = \"cup.name\")]\npub names: String,\n}</rscript>\n<template><col><text>{{ names }}</text><slot /></col></template>";
    let cup = "<rscript>#[derive(ruvi::Props)]\npub struct Props { pub name: String }</rscript>\n<template><text>{{ name }}</text></template>";
    let page = format!(
        "<import src=\"tray.rui\" /><import src=\"cup.rui\" /><rscript>pub struct Row {{ pub id: String, pub on: bool }}\n#[derive(ruvi::Store)]\npub struct Page {{ pub on: bool, pub rows: Vec<Row> }}</rscript>\n<template><tray>{body}</tray></template>"
    );
    with_files(&page, &[("app/tray.rui", tray), ("app/cup.rui", cup)])
}

#[test]
fn a_prop_with_a_line_for_each_part() {
    let first = |body: &str| {
        let ui = tray(body).expect(body);
        format!("{:?}", ui.texts[0])
    };
    let t = first("<cup name=\"a\" /><box><cup name=\"deep\" /></box><cup name=\"b\" />");
    assert!(t.contains("a\\nb\\n") && !t.contains("deep"), "{t}");
    let t = first("<cup v-for=\"n in 2\" :name=\"'n' + n\" /><cup v-if=\"page.on\" name=\"c\" />");
    assert!(t.contains("n1\\nn2\\n") && t.contains("If("), "{t}");
    let t = first("<cup v-for=\"r in page.rows\" :name=\"r.id\" />");
    assert!(t.contains("Join"), "{t}");
    let t = first("<text>none</text>");
    assert!(!t.contains("Join") && !t.contains("\\n"), "{t}");
}

#[test]
fn parts_that_cannot_be_counted() {
    let err = |body: &str| tray(body).map(|_| ()).expect_err(body).to_string();
    let e = err("<cup v-for=\"r in page.rows\" :name=\"'x' + r.id\" />");
    assert!(e.contains(":name=\"item.id\""), "{e}");
    let e = err("<cup v-for=\"r in page.rows\" v-if=\"r.on\" :name=\"r.id\" />");
    assert!(e.contains("no v-if beside it"), "{e}");
    let e = err("<cup v-if=\"page.on\" name=\"a\" /><cup v-else name=\"b\" />");
    assert!(e.contains("can't have v-else here"), "{e}");
}
