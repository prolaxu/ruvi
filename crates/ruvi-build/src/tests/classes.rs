//! The grid, what is out of the flow, lines, text and the events that tell
//! where something is. What they come to is in `crates/ruvi-tests`.

use super::*;

fn first(class: &str) -> Ui {
    ui(&format!(
        "<template><col><box class=\"{class}\"><text>a</text></box></col></template>"
    ))
}

fn cell(class: &str) -> Cell {
    let ui = first(class);
    let NodeKind::Container(col) = &ui.root[0].kind else {
        panic!("a column")
    };
    col.children[0].cell
}

fn wrong(cases: &[(&str, &str)]) {
    for (src, want) in cases {
        let src = match src.starts_with('<') {
            true => src.to_string(),
            false => {
                format!("<template>\n<col class=\"grid\"><box class=\"{src}\" /></col></template>")
            }
        };
        let (msg, line) = fail(&src);
        assert!(msg.contains(want), "{src}\n  got:  {msg}\n  want: {want}");
        assert_eq!(line, 2, "{src}: {msg}");
    }
}

#[test]
fn places_in_a_grid() {
    let c = cell("col-span-3 col-start-2 row-span-2 order-1");
    assert_eq!((c.span, c.start, c.rows, c.order), (3, 2, 2, 1));
    let c = cell("offset-4 -order-2");
    assert_eq!((c.offset, c.order), (4, -2));
    assert_eq!(cell("col-offset-4").offset, 4);
    assert_eq!(cell("order-first").order, -999);
    // From the top clockwise.
    let auto = |class| cell(class).auto;
    assert_eq!(auto("ml-auto"), [false, false, false, true]);
    assert_eq!(auto("mx-auto"), [false, true, false, true]);
    assert_eq!(auto("m-auto"), [true; 4]);
    wrong(&[
        ("grid-cols-0", "a grid has 1 to 24 columns"),
        ("grid-cols-25", "a grid has 1 to 24 columns"),
        ("grid-cols-[1fr_wide]", "wide"),
        ("col-start-0", "'col-start-0': unknown value"),
        ("row-span-x", "'row-span-x': unknown value"),
        ("order-1.5", "'order-1.5': unknown value"),
        ("-order-x", "a whole number like -order-1"),
        ("m-auto-1", "expected a number like m-4"),
    ]);
}

#[test]
fn what_is_drawn_over_what() {
    let ui = first("z-10 translate-x-2 -translate-y-1 cursor-grab");
    let b = &ui.boxes[0];
    assert_eq!(b.z, 10);
    assert!(b.moves.is_some());
    wrong(&[
        ("z-1000", "'z-1000': unknown value"),
        ("-z-10", "can be negative"),
        ("translate-x-1/2", "a part of its own size isn't possible"),
        ("cursor-hand", "hand"),
        ("rotate-45", "elements can't be turned"),
        ("blur-sm", "nothing drawn can be read back"),
        ("ease-in", "starts fast and ends slow"),
        ("outline-2", "use ring-2"),
    ]);
}

#[test]
fn windows_below_and_turned() {
    let ui = ui(r#"
        <template>
            <row class="gap-2 max-md:gap-1 landscape:p-4"><box /></row>
        </template>"#);
    let n = &ui.root[0];
    let gap = |at: f32| {
        let alts = n.alts.iter().rev().find(|(from, _)| *from <= at);
        let kind = alts.map_or(&n.kind, |(_, n)| &n.kind);
        let NodeKind::Container(c) = kind else {
            panic!("a row")
        };
        (c.gap, c.padding.top)
    };
    let landscape = crate::utility::LANDSCAPE;
    assert_eq!(gap(0.0), (4.0, 0.0));
    assert_eq!(gap(767.0), (4.0, 0.0));
    assert_eq!(gap(768.0), (8.0, 0.0));
    assert_eq!(gap(landscape + 600.0), (4.0, 16.0));
    assert_eq!(gap(landscape + 900.0), (8.0, 16.0));
}

#[test]
fn letters_of_a_text() {
    let ui = ui(
        r#"<template><text>{{ letter('hHh', 1) }}</text><text>{{ letter('ab', 7) }}</text></template>"#,
    );
    let said = |i: usize| format!("{:?}", ui.texts[i].template);
    assert!(
        said(0).contains('H') && !said(0).contains("Letter"),
        "{}",
        said(0)
    );
    assert!(!said(1).contains("Letter"), "worked out: {}", said(1));
}

#[test]
fn events_that_watch() {
    let code = code(&format!(
        "{SYS}<template><scroll class=\"h-10\" @scroll=\"sys.load = $event.y\"><box @visible=\"$event && sys.count += 1\" @resize=\"sys.load = $event.w\" /></scroll></template>"
    ));
    for want in ["Watches::Scroll", "Watches::Visible", "Watches::Resize"] {
        assert!(code.contains(want), "{want}");
    }
    let err = |attr: &str| fail(&format!("{SYS}<template><box {attr} /></template>")).0;
    let e = err("@scroll=\"sys.load = $event.w\"");
    assert!(e.contains("@scroll has $event.x and $event.y"), "{e}");
    let e = err("@resize=\"sys.load = $event.y\"");
    assert!(e.contains("@resize has $event.w and $event.h"), "{e}");
    let e = err("@timer=\"sys.load = $event.y\" timer=\"5\"");
    assert!(e.contains("@timer has $event.passed"), "{e}");
    let e = err("@timer=\"sys.count += 1\"");
    assert!(e.contains("@timer needs the seconds"), "{e}");
    let e = err("timer=\"5\"");
    assert!(e.contains("timer is for @timer"), "{e}");
    let e = err("@visible=\"sys.load = $event.y\"");
    assert!(e.contains("@visible has only $event"), "{e}");
    // Not a word of it where nothing watches.
    let without = self::code("<template><box><text>a</text></box></template>");
    assert!(without.contains("watches: &[]"));
}

#[test]
fn links() {
    let link = |attr: &str| format!("{SYS}<template>\n<box {attr} /></template>");
    let made = code(&link(":href=\"sys.status\" @click=\"sys.reset\""));
    let (click, open) = (made.find("sys.reset()"), made.find("__follow("));
    assert!(click.is_some() && click < open, "the link comes last");
    assert!(made.contains("Role::Link"));
    for attr in ["href=\"\"", ":href=\"''\"", "href=\"https://a.b\" disabled"] {
        let made = code(&link(attr));
        assert!(!made.contains("__follow("), "{attr}");
    }
    for (attr, want) in [
        (
            "href=\"file:///etc/passwd\"",
            "href opens links that begin with https://",
        ),
        (
            "href=\"/settings\"",
            "for another page of the app use @click",
        ),
        ("href=\"https://\"", "not 'https://'"),
        (":href=\"sys.load\"", "is a f32 but this needs a string"),
        (
            "href=\"https://a.b\" @click.repeat=\"sys.reset\"",
            "once for each click",
        ),
    ] {
        let (e, line) = fail(&link(attr));
        assert!(e.contains(want), "{attr}: {e}");
        assert_eq!(line, 32, "{attr}");
    }
}

/// A slot that is written in two places of a component: what it is given has
/// its state once.
#[test]
fn a_slot_shown_twice() {
    let parts = r#"
        <component name="count"><rscript>
        #[derive(ruvi::Store)]
        pub struct Counting { pub n: u32 }
        </rscript><box @click="n += 1"><text>{{ n }}</text></box></component>
        <component name="twice" props="big"><col>
            <box v-if="big"><slot /></box>
            <box v-else><slot /></box>
        </col></component>"#;
    let ui = ui(&format!(
        "{SYS}{parts}<template><twice :big=\"sys.count > 1\"><count id=\"one\" /></twice><twice :big=\"sys.count > 2\"><count id=\"other\" /></twice></template>"
    ));
    let counting = ui.stores.iter().filter(|s| s.ty == "Counting");
    assert_eq!(counting.count(), 2, "one for each use, not for each place");
    let ids: Vec<_> = ui.boxes.iter().filter_map(|b| b.id.as_deref()).collect();
    assert_eq!(ids, ["one", "one_2", "other", "other_2"]);
    let (e, _) = fail(&format!(
        "{SYS}{parts}<template><twice :big=\"sys.count > 1\"><box id=\"a\" /><box id=\"a\" /></twice></template>"
    ));
    assert!(e.contains("id 'a' is used twice"), "{e}");
}

/// The layout can't cut off a label that scrolls in what cuts it off.
#[test]
fn labels_that_move_in_what_cuts_them_off() {
    let clips = |inside: &str| {
        let code = code(&format!(
            "<template><box class=\"h-10 overflow-hidden\">{inside}</box></template>"
        ));
        let from = code.find("ClipBox {").expect("one");
        (code[from..].split('}').next().unwrap().to_string(), code)
    };
    let (clip, code) = clips("<box class=\"bg-[#fff]\"><text>a</text></box>");
    assert!(clip.contains("texts: (0, 0)"), "{clip}");
    assert!(code.contains("clip_text_more(0, 0)"));
    let (clip, code) =
        clips("<scroll class=\"h-full\"><box class=\"bg-[#fff]\"><text>a</text></box></scroll>");
    assert!(clip.contains("texts: (0, 1)"), "{clip}");
    assert!(!code.contains("clip_text_more(0, 0)"));
}

#[test]
fn files_come_from_outside() {
    let sys = |attrs: &str| app(&format!("<col><box {attrs} /></col>"));
    let out = code(&sys(
        "@drop-files=\"sys.status = $event\" @drag-files=\"$event && sys.count += 1\"",
    ));
    for want in [
        "Watches::DropFiles",
        "Watches::DragFiles",
        "::ruvi::__dropped()",
    ] {
        assert!(out.contains(want), "{want}");
    }
    let quiet = code(&sys("@drop-files=\"sys.count += 1\""));
    assert!(!quiet.contains("__dropped"), "who doesn't ask gets no copy");
    for (attrs, want) in [
        (
            "@drop-files=\"sys.status = $event.name\"",
            "write just $event",
        ),
        ("@drop-files=\"sys.load = $event\"", "f32"),
        (
            "@drag-files=\"sys.load = $event.x\"",
            "@drag-files has only $event",
        ),
    ] {
        let (m, line) = fail(&sys(attrs));
        assert!(m.contains(want) && line > 0, "{attrs}: {m}");
    }
}

#[test]
fn text_has_lines_and_lists_a_sum() {
    let out = code(&app(
        "<col><text>{{ file_name(line(sys.label, 1)) }} {{ lines(sys.label) }} {{ sum(sys.procs, 'cpu') }} {{ join(sys.procs, 'name') }}</text></col>",
    ));
    assert!(
        out.contains("__names") && out.contains("sum::<f64>()"),
        "{out}"
    );
    let (m, _) = fail(&app("<col><text>{{ sum(sys.procs, 'name') }}</text></col>"));
    assert!(m.contains("have no f32 field 'name'"), "{m}");
    let (m, _) = fail(&app("<col><text>{{ sum(sys.procs) }}</text></col>"));
    assert!(m.contains("write sum(cart.items, 'price')"), "{m}");
}

#[test]
fn an_arc_can_start_anywhere() {
    let ring = |attrs: &str| app(&format!("<col><box border=\"4 #ffffff\" {attrs} /></col>"));
    let out = code(&ring("arc=\"0.5\" arc-from=\"-0.25\" arc-back"));
    assert!(out.contains("arc_from: 0.75, arc_back: true"), "{out}");
    let plain = code(&ring("arc=\"0.5\""));
    assert!(!plain.contains("arc_from"), "it costs others nothing");
    for (attrs, want) in [
        ("arc-from=\"0.5\"", "arc-from is about an arc"),
        ("arc-back", "arc-back is about an arc"),
        ("arc=\"1\" arc-back=\"no\"", "arc-back takes no value"),
        ("arc=\"1\" :arc-from=\"sys.load\"", "arc-from"),
    ] {
        let (m, line) = fail(&ring(attrs));
        assert!(m.contains(want) && line > 0, "{attrs}: {m}");
    }
}

#[test]
fn the_wheel_tells_how_far() {
    let sys = |src: &str| app(&format!("<col><box @wheel=\"{src}\" /></col>"));
    let out = code(&sys("$event.focus && sys.load += $event.y"));
    assert!(out.contains("Watches::Wheel") && out.contains("return false;"));
    let (m, _) = fail(&sys("sys.load = $event.dy"));
    assert!(m.contains("@wheel has $event.x and $event.y"), "{m}");
}

#[test]
fn gestures_name_their_ways() {
    let on = |attrs: &str| app(&format!("<col><box {attrs} /></col>"));
    let out = code(&on(
        "@pan.left=\"sys.load = $event.x\" @pan.vertical=\"sys.load = $event.dy\" @hold.800=\"sys.load = 1\"",
    ));
    for want in ["Watches::Pan(1)", "Watches::Pan(12)", "Watches::Hold(800)"] {
        assert!(out.contains(want), "{want}");
    }
    let out = code(&on(
        "@swipe=\"$event.direction == 'left' && sys.load += 1\"",
    ));
    assert!(out.contains("Watches::Swipe(15)"));
    let out = code(&on(
        "@click.repeat=\"sys.load += 1\" @hold=\"sys.load = 0\"",
    ));
    assert!(out.contains("Watches::Repeat") && out.contains("Watches::Hold(600)"));
    let out = code(&on("@pan.down.edge=\"sys.load = $event.y\""));
    assert!(out.contains("Watches::Pan(24)"));
    let out = code(&on("@dblclick=\"sys.load = 0\""));
    assert!(out.contains("Watches::Double"));
    for (attrs, want) in [
        (
            "@dblclick.left=\"sys.load = 1\"",
            "@dblclick has nothing after it",
        ),
        (
            "@swipe.down.edge=\"sys.load = 1\"",
            "'@swipe.down.edge' is not a way it goes",
        ),
        (
            "@pan.side=\"sys.load = 1\"",
            "'@pan.side' is not a way it goes; there are @pan.left",
        ),
        ("@hold.long=\"sys.load = 1\"", "from 100 to 10000"),
        ("@hold.5=\"sys.load = 1\"", "from 100 to 10000"),
        ("@click.twice=\"sys.load = 1\"", "@click has .repeat"),
        (
            "@click=\"sys.load = 1\" @click.repeat=\"sys.load = 2\"",
            "not both",
        ),
        (
            "@swipe=\"sys.load = $event.dx\"",
            "@swipe has $event.direction",
        ),
        ("@pan=\"sys.load = $event.w\"", "@pan has $event.x"),
        ("@hold=\"sys.load = $event.x\"", "$event"),
    ] {
        let (m, line) = fail(&on(attrs));
        assert!(m.contains(want) && line > 0, "{attrs}: {m}");
    }
}

#[test]
fn a_submenu_is_for_an_item() {
    let item = |attrs: &str, sub: &str| {
        app(&format!(
            "<col><box class=\"hover:bg-black/10\" {attrs}><overlay {sub}><box /></overlay></box></col>"
        ))
        .replace("pub load: f32,", "pub load: f32, pub on: bool,")
    };
    let out = code(&item("", "submenu=\"sys.on\" position=\"anchor-right\""));
    assert!(out.contains("submenu: true"));
    for (attrs, sub, want) in [
        ("", "submenu=\"sys.on\"", "names the variable"),
        (
            "",
            "submenu=\"sys.on\" position=\"anchor\" @close=\"sys.on = false\"",
            "names the variable",
        ),
        (
            "@click=\"sys.on = true\"",
            "submenu=\"sys.on\" position=\"anchor\"",
            "has no @click",
        ),
        ("", "submenu=\"sys.load\" position=\"anchor\"", ""),
    ] {
        let (m, line) = fail(&item(attrs, sub));
        assert!(m.contains(want) && line > 0, "{sub}: {m}");
    }
    let (m, _) = fail(&app("<col><box><overlay submenu=\"sys.on\" position=\"anchor\"><box /></overlay></box></col>").replace("pub load: f32,", "pub load: f32, pub on: bool,"));
    assert!(m.contains("reacts to the pointer"), "{m}");
}

#[test]
fn only_tooltips_wait() {
    let tip = |attrs: &str| {
        app(&format!(
            "<col><box><overlay position=\"anchor\" {attrs}><box /></overlay></box></col>"
        ))
    };
    let out = code(&tip("hover delay=\"300\" hide-delay=\"20\""));
    assert!(out.contains("delay: (300, 20)"));
    let (m, line) = fail(&tip("delay=\"300\""));
    assert!(
        m.contains("delay is for a hover overlay") && line > 0,
        "{m}"
    );
}

#[test]
fn a_slider_can_go_below_zero() {
    let out = code(&app(
        "<col><box role=\"slider\" aria-label=\"Balance\" aria-valuenow=\"-0.5\" aria-valuemin=\"-1\" aria-valuemax=\"1\" /></col>",
    ));
    assert!(out.contains("-1.0"));
}
