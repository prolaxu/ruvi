use super::*;

/// A drawing of 24 by 24, with `body` in it.
fn icon(root: &str, body: &str) -> Result<Glyph, Wrong> {
    read(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 24 24\" {root}>{body}</svg>"
    ))
}

fn filled(body: &str) -> Glyph {
    icon("", body).unwrap_or_else(|e| panic!("{body}: {e:?}"))
}

const LINES: &str = "fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"";

fn stroked(body: &str) -> Glyph {
    icon(LINES, body).unwrap_or_else(|e| panic!("{body}: {e:?}"))
}

/// Whether it is drawn at a place of the 24 by 24.
fn at(g: &Glyph, x: f64, y: f64) -> bool {
    let scale = EM / 24.0;
    let (x, y) = (x * scale + 0.01, EM - BELOW - y * scale + 0.01);
    let mut around = 0;
    for s in &g.outline {
        for (a, b) in s.iter().zip(s.iter().cycle().skip(1)) {
            let (a, b) = ((a.0 as f64, a.1 as f64), (b.0 as f64, b.1 as f64));
            if (a.1 <= y) != (b.1 <= y) && a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) > x {
                around += if b.1 > a.1 { 1 } else { -1 };
            }
        }
    }
    assert!((-1..=0).contains(&around), "{around} times around {x} {y}");
    around != 0
}

/// How much is drawn, in the units of the drawing.
fn covers(g: &Glyph) -> f64 {
    let all: i64 = g.outline.iter().map(|s| -region::area(s)).sum();
    all as f64 / 2.0 / (EM / 24.0f64).powi(2)
}

#[track_caller]
fn near(is: f64, wanted: f64) {
    assert!(
        (is - wanted).abs() < 0.02 * wanted.max(1.0),
        "{is} is not {wanted}"
    );
}

const PI: f64 = std::f64::consts::PI;

#[test]
fn shapes_are_as_large_as_they_say() {
    for (body, area) in [
        ("<rect x=\"2\" y=\"4\" width=\"10\" height=\"6\"/>", 60.0),
        ("<circle cx=\"12\" cy=\"12\" r=\"10\"/>", 100.0 * PI),
        (
            "<ellipse cx=\"12\" cy=\"12\" rx=\"10\" ry=\"5\"/>",
            50.0 * PI,
        ),
        ("<polygon points=\"0,0 24,0 0,24\"/>", 288.0),
        ("<polyline points=\"0 0 24 0 0 24\"/>", 288.0),
        (
            "<rect x=\"2\" y=\"2\" width=\"20\" height=\"20\" rx=\"4\"/>",
            400.0 - 16.0 * (4.0 - PI),
        ),
        ("<rect width=\"20\" height=\"20\" rx=\"99\"/>", 100.0 * PI),
        // Two arcs without spaces, as programs that shorten files write them.
        (
            "<path d=\"M2 12a10 10 0 1120 0 10 10 0 11-20 0z\"/>",
            100.0 * PI,
        ),
        ("<path d=\"M2,2h20v20H2Z\"/>", 400.0),
        ("<path d=\"m2 2 20 0 0 20-20 0z\"/>", 400.0),
        (
            "<path d=\"M0 12Q12-12 24 12T48 12\"/>",
            24.0 * 12.0 * 2.0 / 3.0,
        ),
        ("<path d=\"M.5.5H1.5V1.5H.5z\"/>", 1.0),
        ("<path d=\"M1e1 1E+1h2v2h-2z\"/>", 4.0),
    ] {
        near(covers(&filled(body)), area);
    }
}

#[test]
fn every_curve_ends_where_it_should() {
    // A half circle as four different commands.
    for d in [
        "M4 12A8 8 0 0 1 20 12",
        "M4 12C4 7.58 7.58 4 12 4S20 7.58 20 12",
        "M4 12c0-4.42 3.58-8 8-8s8 3.58 8 8",
        "M4 12a8 8 0 0116 0",
    ] {
        let g = filled(&format!("<path d=\"{d}\"/>"));
        near(covers(&g), 32.0 * PI);
        assert!(
            at(&g, 12.0, 4.5) && !at(&g, 12.0, 3.5) && !at(&g, 12.0, 12.5),
            "{d}"
        );
    }
    // Too small an arc grows until it reaches; a flat one is a line.
    near(
        covers(&filled("<path d=\"M4 12A1 1 0 0 1 20 12z\"/>")),
        32.0 * PI,
    );
    near(
        covers(&filled("<path d=\"M4 4A0 9 0 0 1 20 4V20H4z\"/>")),
        256.0,
    );
    // An ellipse that is turned.
    let g = filled("<path d=\"M12 2A5 10 45 0 0 12 22A5 10 45 0 0 12 2\"/>");
    assert!(at(&g, 12.0, 12.0) && at(&g, 19.0, 5.0) && !at(&g, 5.0, 5.0));
}

#[test]
fn lines_have_a_width_ends_and_corners() {
    let round = stroked("<path d=\"M4 12h16\"/>");
    near(covers(&round), 32.0 + PI);
    assert!(at(&round, 3.2, 12.0) && !at(&round, 2.9, 12.0) && !at(&round, 3.2, 11.2));
    let of = |ends: &str| {
        let g = icon(
            LINES,
            &format!("<g {ends}><line x1=\"4\" x2=\"20\" y1=\"12\" y2=\"12\"/></g>"),
        );
        covers(&g.expect("a line"))
    };
    near(of("stroke-linecap=\"butt\""), 32.0);
    near(of("stroke-linecap=\"square\""), 36.0);
    near(of("stroke-width=\"4\" stroke-linecap=\"butt\""), 64.0);

    let corner = |join: &str| {
        let body = format!("<path stroke-linejoin=\"{join}\" d=\"M4 20V4h16\"/>");
        at(&stroked(&body), 3.1, 3.1)
    };
    assert!(corner("miter") && !corner("round") && !corner("bevel"));
    let sharp = |limit: &str| {
        let body = format!("<path stroke-linejoin=\"miter\" {limit} d=\"M8 20L12 4L16 20\"/>");
        at(&stroked(&body), 12.0, 1.5)
    };
    assert!(!sharp("") && sharp("stroke-miterlimit=\"10\""));
}

#[test]
fn a_dot_is_a_line_that_goes_nowhere() {
    for dot in ["M12 12h.01", "M12 12h0", "M12 12z", "M12 12v0"] {
        near(covers(&stroked(&format!("<path d=\"{dot}\"/>"))), PI);
    }
    assert!(
        icon(LINES, "<path d=\"M12 12\"/>").is_err(),
        "it only begins"
    );
    // So wide a line covers the middle of the circle too.
    near(
        covers(&stroked("<circle cx=\"12\" cy=\"12\" r=\".5\"/>")),
        2.25 * PI,
    );
    near(
        covers(&stroked(
            "<circle cx=\"12\" cy=\"12\" r=\"1\" fill=\"#000\"/>",
        )),
        4.0 * PI,
    );
}

#[test]
fn lines_that_cross_have_no_holes() {
    let g = stroked(
        "<path d=\"M4 4l16 16\"/><path d=\"M20 4L4 20\"/><circle cx=\"12\" cy=\"12\" r=\"9\"/>",
    );
    for (x, y) in [
        (12.0, 12.0),
        (5.64, 5.64),
        (18.36, 5.64),
        (12.0, 3.0),
        (8.0, 8.0),
    ] {
        assert!(at(&g, x, y), "{x} {y}");
    }
    assert!(!at(&g, 12.0, 8.0) && !at(&g, 1.0, 12.0));
    // One line over itself, whichever way each goes.
    let g = stroked("<path d=\"M4 12h16M20 12H4M12 4v16M12 20V4\"/>");
    near(covers(&g), 2.0 * (32.0 + PI) - 4.0);
}

#[test]
fn a_ring_stays_open() {
    let g = stroked("<circle cx=\"12\" cy=\"12\" r=\"9\"/>");
    assert_eq!(g.outline.len(), 2);
    near(covers(&g), (100.0 - 64.0) * PI);
    let square = stroked("<rect x=\"4\" y=\"4\" width=\"16\" height=\"16\"/>");
    near(covers(&square), 324.0 - 4.0 + PI - 196.0);
}

#[test]
fn the_fill_rule_makes_holes() {
    let d = "M2 2h20v20H2zM8 8h8v8H8z";
    near(covers(&filled(&format!("<path d=\"{d}\"/>"))), 400.0);
    for how in ["fill-rule=\"evenodd\"", "style=\"fill-rule: evenodd\""] {
        near(covers(&filled(&format!("<path {how} d=\"{d}\"/>"))), 336.0);
        near(
            covers(&filled(&format!("<g {how}><path d=\"{d}\"/></g>"))),
            336.0,
        );
    }
    // The other way around it is a hole without that.
    near(
        covers(&filled("<path d=\"M2 2h20v20H2zM8 8v8h8V8z\"/>")),
        336.0,
    );
}

#[test]
fn groups_hand_down_their_look_and_place() {
    let g = filled("<g transform=\"translate(12 12)\"><rect transform=\"rotate(45) scale(2)\" x=\"-2\" y=\"-2\" width=\"4\" height=\"4\"/></g>");
    near(covers(&g), 64.0);
    assert!(at(&g, 12.0, 6.6) && !at(&g, 8.2, 8.2));
    let g = filled("<g transform=\"matrix(-1,0,0,1,24,0)\"><path d=\"M0 0h6v24H0z\"/></g>");
    assert!(at(&g, 20.0, 12.0) && !at(&g, 4.0, 12.0));
    near(
        covers(&filled(
            "<rect transform=\"rotate(90 12 12)\" width=\"24\" height=\"6\"/>",
        )),
        144.0,
    );
    near(
        covers(&filled(
            "<rect transform=\"skewX(45)\" width=\"6\" height=\"6\"/>",
        )),
        36.0,
    );
    // A line is as wide as it is where it is drawn.
    let g = stroked("<g transform=\"scale(2)\"><path stroke-linecap=\"butt\" d=\"M2 6h8\"/></g>");
    near(covers(&g), 64.0);
}

#[test]
fn what_is_not_drawn() {
    let one = "<rect width=\"2\" height=\"2\"/>";
    for more in [
        "<path stroke=\"none\" d=\"M0 0h24v24H0z\" fill=\"none\"/>",
        "<title>A name</title><desc>text</desc><metadata><a/></metadata>",
        "<g display=\"none\"><text>no</text><path d=\"M0 0h24v24H0z\"/></g>",
        "<path visibility=\"hidden\" d=\"M0 0h24v24H0z\"/>",
        "<path opacity=\"0\" d=\"M0 0h24v24H0z\"/>",
        "<path fill-opacity=\"0%\" d=\"M0 0h24v24H0z\"/>",
        "<defs><linearGradient id=\"a\"/></defs>",
        "<x:view xmlns:x=\"http://a.program\"/><!-- a note -->",
        "<circle r=\"0\"/><path/><path d=\"\"/><polygon/>",
        "<style>.no{fill:none}</style><path class=\"a no\" d=\"M0 0h24v24H0z\"/>",
    ] {
        near(covers(&filled(&format!("{one}{more}"))), 4.0);
    }
    // Colors are the text's.
    let g = "<path fill=\"red\" d=\"M0 0h4v4H0z\"/><path style=\"fill:#fff\" d=\"M4 0h4v4H4z\"/>";
    near(covers(&filled(g)), 32.0);
}

#[test]
fn a_frame_around_everything_is_no_mask() {
    let cut = |rect: &str, tag: &str, by: &str| {
        icon("", &format!(
            "<g {by}=\"url(#a)\"><rect width=\"4\" height=\"4\"/></g><defs><{tag} id=\"a\">{rect}</{tag}></defs>"
        ))
    };
    let whole = "<rect width=\"24\" height=\"24\" fill=\"white\"/>";
    near(
        covers(&cut(whole, "clipPath", "clip-path").expect("whole")),
        16.0,
    );
    near(covers(&cut(whole, "mask", "mask").expect("whole")), 16.0);
    for part in [
        "<rect width=\"12\" height=\"24\"/>",
        "<circle r=\"99\"/>",
        "<rect width=\"24\" height=\"24\" rx=\"4\"/>",
        "",
    ] {
        let wrong = cut(part, "clipPath", "clip-path").expect_err(part);
        assert!(wrong.message.contains("clip-path"), "{wrong:?}");
    }
}

#[test]
fn any_view_box_is_as_high_as_the_text() {
    let same = filled("<rect x=\"6\" y=\"6\" width=\"12\" height=\"12\"/>");
    assert_eq!(same.width, 1792);
    for (view, rect) in [
        (
            "0 0 256 256",
            "x=\"64\" y=\"64\" width=\"128\" height=\"128\"",
        ),
        // Material Symbols are above the line.
        (
            "0 -960 960 960",
            "x=\"240\" y=\"-720\" width=\"480\" height=\"480\"",
        ),
        ("-1,-1,2,2", "x=\"-.5\" y=\"-.5\" width=\"1\" height=\"1\""),
    ] {
        let g = read(&format!("<svg viewBox=\"{view}\"><rect {rect}/></svg>"));
        assert_eq!(g.expect(view), same, "{view}");
    }
    let size = "<svg width=\"24px\" height=\"24\"><rect x=\"6\" y=\"6\" width=\"12\" height=\"12\"/></svg>";
    assert_eq!(read(size).expect("a size"), same);
    // Wide ones take more room, and what is beside the box doesn't show.
    let wide =
        "<svg viewBox=\"0 0 48 24\"><rect x=\"-9\" y=\"-9\" width=\"99\" height=\"99\"/></svg>";
    let wide = read(wide).expect("wide");
    assert_eq!(wide.width, 2 * 1792);
    assert_eq!(
        wide.outline,
        [vec![(0, -256), (0, 1536), (3584, 1536), (3584, -256)]]
    );
}

#[test]
fn files_of_other_programs() {
    let g = read(
        "\u{feff}<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd\">\n<svg viewBox=\"0 0 24 24\"><style type=\"text/css\">/* a */ .a, .b{fill:none;stroke:#000 !important;stroke-width:2px;}</style><path class=\"b\" d=\"M4 12h16\"/></svg>",
    );
    near(covers(&g.expect("a drawing")), 32.0);
}

#[test]
fn what_cannot_be_an_icon_says_so() {
    for (body, wanted) in [
        ("<text>A</text>", "can't have <text>"),
        ("<use href=\"#a\"/>", "can't have <use>"),
        ("<image/>", "can't have <image>"),
        ("<svg/>", "can't have <svg>"),
        ("<path fill=\"url(#a)\" d=\"M0 0h1v1z\"/>", "no gradient"),
        (
            "<path mask=\"url(#a)\" d=\"M0 0h1v1z\"/>",
            "can't have a mask",
        ),
        (
            "<path style=\"filter:url(#a)\" d=\"M0 0h1v1z\"/>",
            "can't have a filter",
        ),
        ("<path opacity=\".2\" d=\"M0 0h1v1z\"/>", "see-through"),
        (
            "<path stroke-dasharray=\"2 1\" d=\"M0 0h1v1z\"/>",
            "stroke-dasharray",
        ),
        ("<path d=\"M0 0h1v1z 4\"/>", "after a z comes a letter"),
        ("<path d=\"L0 0h1v1z\"/>", "begins with M"),
        ("<path d=\"M0 0h1x\"/>", "has no 'x'"),
        ("<path d=\"M0 0l1\"/>", "missing at the end"),
        (
            "<path d=\"M0 0A1 1 0 2 0 4 4\"/>",
            "a number at \"2 0 4 4\"",
        ),
        ("<path transform=\"turn(4)\" d=\"M0 0h1v1z\"/>", "transform"),
        ("<circle r=\"50%\"/>", "r: '50%' is not a number"),
        ("<polygon points=\"1 2 3\"/>", "without a y"),
        ("<style>path{fill:none}</style>", "only have classes"),
        ("<g/>", "nothing is drawn"),
    ] {
        let e = icon("", body).expect_err(body);
        assert!(e.message.contains(wanted), "{body}: {}", e.message);
    }
    let e = read("<svg viewBox=\"0 0 9 9\">\n  <path d=\"M0 0h9v9z\"/>\n  <text/></svg>")
        .expect_err("text");
    assert_eq!((e.line, e.col), (3, 3));
    for (file, wanted) in [
        ("<html/>", "no SVG"),
        ("<svg><path/></svg>", "needs a viewBox"),
        ("<svg viewBox=\"0 0 0 9\"/>", "no size"),
        ("<svg viewBox=\"0 0 9\"/>", "four numbers"),
        ("<svg viewBox=\"0 0 900 9\"/>", "16 times"),
        ("<svg", "invalid XML"),
        ("", "invalid XML"),
    ] {
        let e = read(file).expect_err(file);
        assert!(e.message.contains(wanted), "{file}: {}", e.message);
    }
}

#[test]
fn an_icon_is_a_few_hundred_bytes() {
    let g = stroked("<circle cx=\"11\" cy=\"11\" r=\"8\"/><path d=\"m21 21-4.3-4.3\"/>");
    let points: usize = g.outline.iter().map(Vec::len).sum();
    assert!(points < 200, "{points} points");
}

#[test]
fn a_drawing_with_too_much_in_it_is_an_error_at_once() {
    // Lines that all cross each other, and shapes without end.
    let mut lines = String::new();
    for i in 0..400 {
        let x = f64::from(i) * 0.05;
        lines += &format!("M{x} 0L{} 24", 24.0 - x);
    }
    let crossing = icon(LINES, &format!("<path d=\"{lines}\"/>"));
    let dot = "<circle cx=\"12\" cy=\"12\" r=\"9\"/><rect x=\"1\" width=\"3\" height=\"9\"/>";
    let many = (0..3000).map(|i| dot.replace("12", &format!("{}", f64::from(i) * 0.008)));
    let many = icon("", &many.collect::<String>());
    for drawing in [crossing, many] {
        let wrong = drawing.expect_err("too much");
        assert!(wrong.message.contains("too detailed"), "{}", wrong.message);
    }
}
