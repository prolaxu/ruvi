//! Colors for each mode, `<theme>`, `<font>`, `<defaults>`, and the kit's two
//! palettes.

use super::*;
use crate::theme::{Palette, Token};

const DARK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
const LIGHT: [f32; 4] = [1.0; 4];

fn page(style: &str, body: &str) -> String {
    format!("{SYS}<style><color name=\"bg\" value=\"#000\" light=\"#fff\" />{style}</style><template>{body}</template>")
}

/// What `c` is in dark and in light mode.
fn both(tokens: &[Token], c: [f32; 4]) -> [[f32; 4]; 2] {
    [true, false].map(|dark| {
        let p = Palette::default();
        for t in tokens {
            p.add(&t.name, t.dark, t.light, t.mix);
        }
        plain(look(tokens, c, dark))
    })
}

fn look(tokens: &[Token], c: [f32; 4], dark: bool) -> [f32; 4] {
    let Some(t) = tokens.iter().find(|t| t.mark[..3] == c[..3]) else {
        return c;
    };
    let [a, b] = [t.dark, t.light].map(|c| look(tokens, c, dark));
    let own = match t.mix {
        0.0 if dark => a,
        0.0 => b,
        m => std::array::from_fn(|i| a[i] + (b[i] - a[i]) * m),
    };
    let alpha = match t.mark[3] {
        a if a == c[3] => own[3],
        a if a > 0.0 => own[3] * c[3] / a,
        _ => c[3],
    };
    [own[0], own[1], own[2], alpha]
}

#[test]
fn a_value_for_each_mode() {
    let src = page(
        r##"<color name="plain" value="#f00" />
            <color name="card" value="$raised" light="#eee" /><color name="raised" value="#222" light="#ddd" />
            <gradient name="sky" from="$bg" to="$card" />
            <shadow name="deep" x="0" y="1" blur="2" color="$bg/50" />"##,
        r#"<box class="bg-card border border-bg shadow-deep"><text class="text-plain">a</text></box>
           <box bg="$sky" /><box bg="light-dark(#fff, $plain)" /><box class="bg-bg/20" />"#,
    );
    let ui = ui(&src);
    let of = |c| both(&ui.tokens, c);
    let gray = |v: u8| {
        let v = f32::from(v) / 255.0;
        plain([v, v, v, 1.0])
    };
    let b = &ui.boxes[0];
    assert_eq!(of(b.bg.0), [gray(0x22), gray(0xee)], "a token's token");
    assert_eq!(of(b.border.1), [DARK, LIGHT]);
    let half = of(b.shadow.color);
    assert!(half[0][3] > 0.49 && half[0][3] < 0.51 && half[1][0] == 1.0);
    let red = [1.0, 0.0, 0.0, 1.0];
    assert_eq!(of(ui.texts[0].color), [red, red], "the same in both");
    let sky = ui.boxes[1].bg;
    assert_eq!(
        (of(sky.0), of(sky.1)),
        ([DARK, LIGHT], [gray(0x22), gray(0xee)])
    );
    assert_eq!(of(ui.boxes[2].bg.0), [red, LIGHT]);
    assert_eq!(
        of(ui.boxes[3].bg.0)[1],
        plain([1.0, 1.0, 1.0, 51.0 / 255.0])
    );
}

#[test]
fn utilities_for_one_mode() {
    let ui = ui(&page(
        r##"<shadow name="deep" x="0" y="1" blur="2" color="#000" />"##,
        r##"<box class="bg-bg dark:bg-[#ff0000] light:hover:bg-[#00ff00] dark:border dark:border-[#ff0000] light:shadow-deep" />
            <text class="dark:text-[#ff0000]">a</text>"##,
    ));
    let of = |c| both(&ui.tokens, c);
    let (red, green) = ([1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]);
    let b = &ui.boxes[0];
    assert_eq!(of(b.bg.0), [red, LIGHT]);
    let hover = b.interact.as_ref().unwrap().hover_bg.unwrap().0;
    assert_eq!(
        of(hover),
        [red, green],
        "without the pointer's color: its own"
    );
    assert_eq!((b.border.0, of(b.border.1)), (1.0, [red, [0.0; 4]]));
    assert_eq!(of(b.shadow.color), [[0.0; 4], DARK]);
    assert_eq!(of(ui.texts[0].color)[0], red);
}

#[test]
fn is_dark_and_functions_of_tokens() {
    let src = page(
        "",
        r##"<text v-if="is_dark()">night</text>
            <box :class="{ 'p-4': !is_dark() }" :bg="sys.count > 1 ? $bg/50 : light-dark(#fff, #123456)" />
            <box :bg="mix($bg, #ff0000, 0.5)" />"##,
    );
    assert!(code(&src).contains("theme::is_dark()"));
    let ui = ui(&src);
    let half = |v: f32| plain([0.5 + v / 2.0, v / 2.0, v / 2.0, 1.0]);
    let mixed = ui.tokens.iter().find(|t| t.mix > 0.0).expect("a mix");
    assert_eq!(both(&ui.tokens, mixed.mark), [half(0.0), half(1.0)]);
}

#[test]
fn theme_mistakes() {
    for (style, body, wanted) in [
        (
            "<theme mode=\"night\" />",
            "",
            "mode is dark, light or auto, not 'night'",
        ),
        (
            "<theme mode=\"dark\" /><theme mode=\"auto\" />",
            "",
            "<theme> is declared twice",
        ),
        ("<theme dark=\"yes\" />", "", "dark"),
        (
            "<color name=\"a\" value=\"$b\" /><color name=\"b\" value=\"$a\" />",
            "",
            "made of itself",
        ),
        ("<color name=\"a\" value=\"$bgg\" />", "", "bg"),
        (
            "<color name=\"a\" value=\"#fff\" light=\"\" />",
            "",
            "color",
        ),
        (
            "<color name=\"a\" value=\"light-dark(#fff)\" />",
            "",
            "takes two colors",
        ),
        ("<font name=\"serif\" src=\"a.ttf\" />", "", "sans or mono"),
        ("<font name=\"sans\" src=\"no.ttf\" />", "", "cannot read"),
        ("<colour name=\"a\" />", "", "<style> holds <color>"),
        (
            "<class name=\"c\" apply=\"p-4\" />",
            "<box class=\"dark:c\" />",
            "not the class 'c'",
        ),
        ("", "<box class=\"dark:p-4\" />", "only changes colors"),
        (
            "",
            "<box :class=\"{ 'dark:bg-bg': sys.busy }\" />",
            "is_dark()",
        ),
        (
            "<defaults for=\"nope\" a=\"1\" />",
            "",
            "there is no component <nope>",
        ),
    ] {
        let body = if body.is_empty() { "<box />" } else { body };
        let (message, line) = fail(&page(style, body));
        assert!(message.contains(wanted), "{style} {body}: {message}");
        assert!(line > 1, "{style} {body}: line {line}");
    }
}

#[test]
fn defaults_for_a_component() {
    let src = |style: &str, body: &str| {
        page(style, body).replace("<template>", "<import src=\"ruvi:kit\" /><template>")
    };
    let notify = r#"<notify v-model="sys.on" message="Saved" />"#;
    let sys = |s: String| s.replace("pub load: f32,", "pub load: f32, pub on: bool,");
    // Without the places in the source, for the dev tools.
    let code_of = |style: &str, body: &str| {
        let c = code(&sys(src(style, body)));
        let lines = c.lines().filter(|l| !l.contains("dev::Origin"));
        lines.collect::<Vec<_>>().join("\n")
    };
    let app = r#"<defaults for="notify" position="bottom" timeout="2" />"#;
    let (plain, set) = (code_of("", notify), code_of(app, notify));
    let written = notify.replace("message", "position=\"bottom\" timeout=\"2\" message");
    assert_ne!(plain, set);
    assert_eq!(set, code_of("", &written), "the same as on the component");
    // A flag, and inside other components of the kit.
    let flags = "<defaults for=\"btn\" rounded /><defaults for=\"confirm\" ok=\"Go\" />";
    let confirm = r#"<confirm v-model="sys.on" title="Sure?" />"#;
    let made = ui(&sys(src(flags, confirm)));
    assert!(made.texts.iter().any(|t| t.literal() == "Go"));
    assert!(made.boxes.iter().any(|b| b.radius > 100.0));
    for (style, wanted) in [
        (
            "<defaults for=\"notify\" positon=\"top\" />",
            "did you mean 'position'?",
        ),
        ("<defaults for=\"notify\" timeout=\"soon\" />", "timeout"),
        ("<defaults position=\"top\" />", "for"),
    ] {
        let (message, _) = fail(&sys(src(style, notify)));
        assert!(message.contains(wanted), "{style}: {message}");
    }
}

#[test]
fn a_new_app_follows_the_system() {
    let page = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ruvi-cli/template/ui/app.rui"
    );
    let source = std::fs::read_to_string(page).expect("the template of a new app");
    let load = |p: &std::path::Path| std::fs::read_to_string(p);
    let ui = parse::parse_with(&source, page, &load, false).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(ui.mode.as_deref(), Some("auto"));
}

/// How far apart two colors are in light, as WCAG has it.
fn contrast(a: [f32; 4], b: [f32; 4]) -> f32 {
    let light = |c: [f32; 4]| {
        let l = |v: f32| match v <= 0.04045 {
            true => v / 12.92,
            false => ((v + 0.055) / 1.055).powf(2.4),
        };
        0.2126 * l(c[0]) + 0.7152 * l(c[1]) + 0.0722 * l(c[2])
    };
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn the_kits_colors_can_be_read_in_both_modes() {
    let ui = ui("<import src=\"ruvi:kit\" /><template><box /></template>");
    let of = |name: &str| {
        let (_, c) = ui.colors.iter().find(|(n, _)| n == name).expect(name);
        both(&ui.tokens, *c)
    };
    // `a` of `top` over `under`.
    let over = |top: [f32; 4], a: f32, under: [f32; 4]| -> [f32; 4] {
        std::array::from_fn(|i| under[i] + (top[i] - under[i]) * a)
    };
    for (i, mode) in ["dark", "light"].into_iter().enumerate() {
        let c = |name: &str| of(name)[i];
        let check = |a: &str, on: &str, under: [f32; 4], least: f32| {
            let is = contrast(c(a), under);
            assert!(is >= least, "{mode}: {a} on {on} is {is:.2}, not {least}");
        };
        let brand = [
            "primary",
            "secondary",
            "positive",
            "negative",
            "warning",
            "info",
            "accent",
            "ok",
            "warn",
            "danger",
        ];
        for under in ["bg", "surface", "surface-2"] {
            for text in ["text", "muted", "faint"].iter().chain(&brand) {
                check(text, under, c(under), 4.5);
            }
            // Under the pointer, and a badge's own tint.
            let hover = over(c("wash"), 0.08, c(under));
            for text in ["text", "muted"].iter().chain(&brand) {
                check(text, &format!("{under}, hovered"), hover, 4.5);
            }
            for text in brand {
                let tint = over(c(text), 0.16, c(under));
                check(text, &format!("its tint on {under}"), tint, 3.0);
                if mode == "light" {
                    check(text, &format!("its tint on {under}"), tint, 4.5);
                    check("line-field", under, c(under), 3.0);
                    check("line-hover", under, c(under), 3.0);
                }
            }
        }
        for fill in brand {
            check("on-primary", fill, c(fill), 4.5);
        }
    }
}
