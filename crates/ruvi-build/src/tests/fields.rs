//! `v-model` boxes: what they can be told, and what a component made with one
//! passes on.

use super::*;
use crate::expr::Expr;

#[test]
fn what_a_text_box_can_be_told() {
    let ui = ui(&app(
        r#"<box v-model="sys.status" readonly accept="number" maxlength="0" debounce="250"
                @change="sys.reset" @focus="sys.reset" @blur="sys.reset" />"#,
    ));
    let i = &ui.inputs[0];
    assert_eq!((&i.readonly, i.digits, i.max), (&Expr::Bool(true), true, 0));
    assert!(i.late().is_some() && ui.debounces() && ui.tells());

    let plain = code(&app(r#"<box v-model="sys.status" @change="sys.reset" />"#));
    for part in ["ruvi_told", "ruvi_late", "ruvi_tell", "fn late"] {
        assert!(
            !plain.contains(part),
            "{part} in a box that has no use for it"
        );
    }

    for (attr, want) in [
        (r#"accept="date""#, "accept is text or number, not 'date'"),
        (r#":accept="sys.status""#, "accept"),
        (
            r#"maxlength="1.5""#,
            "maxlength must be a whole number, or 0",
        ),
        (r#"debounce="-1""#, "debounce cannot be negative"),
    ] {
        let (message, _) = fail(&app(&format!(r#"<box v-model="sys.status" {attr} />"#)));
        assert!(message.contains(want), "{message}");
    }
    for attr in [
        "readonly",
        r#"accept="number""#,
        r#"debounce="9""#,
        r#"@blur="sys.reset""#,
    ] {
        let (message, _) = fail(&app(&format!("<box {attr} />")));
        assert!(
            message.contains("only applies to a box with v-model"),
            "{message}"
        );
    }
}

#[test]
fn a_text_box_can_have_a_mask() {
    let masked = |attrs: &str| {
        app(&format!(
            r#"<box v-model="sys.status" {attrs}><text>{{{{ sys.status }}}}</text></box>"#
        ))
    };
    let own = code(&masked(r###"mask="##/##" fill-mask"###));
    for part in [
        "::ruvi::mask::__shape(",
        r###"Borrowed("##/##")"###,
        r#"Borrowed("_")"#,
    ] {
        assert!(own.contains(part), "{part}");
    }
    assert!(
        own.contains("::ruvi::mask::show("),
        "the text is shown in it"
    );
    // An empty one is none, and costs nothing.
    assert!(!code(&masked(r#"mask="" :fill-mask="''""#)).contains("ruvi::mask"));
    for (attrs, want) in [
        (r#"mask="--""#, "the mask '--' has no place to type in"),
        (r###"mask="\#""###, "has no place to type in"),
        (
            r###"mask="##" fill-mask="__""###,
            "fill-mask is one character",
        ),
        (r###"mask="##" multiline"###, "can't be multiline"),
        (r###"mask="##" accept="number""###, "can't be a number"),
        (
            r###"mask="##" caret="sys.at""###,
            "caret can't follow a box with a mask",
        ),
        ("fill-mask", "fill-mask needs a mask"),
        ("reverse-fill-mask", "reverse-fill-mask needs a mask"),
        ("unmasked-value", "unmasked-value needs a mask"),
        (r#":mask="sys.cpu""#, "mask"),
    ] {
        let (message, line) = fail(&masked(attrs));
        assert!(message.contains(want) && line > 0, "{message}");
    }
    let (message, _) = fail(&app(r###"<box mask="##" />"###));
    assert!(
        message.contains("only applies to a box with v-model"),
        "{message}"
    );
}

#[test]
fn a_component_can_tell_of_a_change() {
    let part = |name: &str, root: &str| {
        format!(
            r#"{SYS}<component name="{name}" props="model" emits="{}">{root}</component>
            <template><{name} v-model="sys.status" @change="sys.reset" /></template>"#,
            if root.contains("v-model") {
                ""
            } else {
                "change"
            }
        )
    };
    // In a text box, `change` is there without being listed.
    let clear = r#"<box v-model="model"><box @click="model = ''; $emit('change')" /></box>"#;
    let ui1 = ui(&part("field", clear));
    let run = ui1.boxes[1].action.as_ref().expect("a click");
    assert_eq!(run.steps.len(), 2, "sets the text and tells");
    // In another component it is an event like any.
    let pick = r#"<box><box @click="model = ''; $emit('change')" /></box>"#;
    assert_eq!(
        ui(&part("pick", pick)).boxes[1]
            .action
            .as_ref()
            .map(|a| a.steps.len()),
        Some(2)
    );
    let listed = format!(
        r#"{SYS}<component name="field" props="model" emits="change"><box v-model="model" /></component>
        <template><field v-model="sys.status" /></template>"#
    );
    assert!(fail(&listed).0.contains("'change' is a built-in event"));
}

#[test]
fn focus_utilities_under_a_fixed_condition() {
    let src = |plain: &str| {
        app(&format!(
            r##"<box v-model="sys.status" class="bg-[#111111]" :class="{{ 'focus:bg-[#222222]': {plain} }}" />"##
        ))
    };
    assert!(ui(&src("true")).boxes[0].bind_bg.is_some());
    assert!(ui(&src("false")).boxes[0].bind_bg.is_none());
}
