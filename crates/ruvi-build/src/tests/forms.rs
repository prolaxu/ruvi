//! `<form>`, `rules` and the kit's words: what is an error, and that they are
//! no code for who doesn't use them.

use super::*;

fn kit(template: &str) -> String {
    format!(
        "<import src=\"ruvi:kit/inputs\"/><import src=\"ruvi:kit/buttons/btn\"/>{}",
        app(template)
    )
}

#[test]
fn a_form_costs_nothing_where_there_is_none() {
    let plain = code(&kit(r#"<input v-model="sys.status" label="Name"/>"#));
    for part in ["ruvi_rule", "ruvi_form", "ruvi_checked", "RuviCheck"] {
        assert!(!plain.contains(part), "{part}");
    }
    let form = code(&kit(
        r#"<form @submit="sys.reset"><input v-model="sys.status" rules="required"/></form>"#,
    ));
    assert!(form.contains("ruvi_rule") && form.contains("fn ruvi_form"));
}

#[test]
fn a_wrong_rule_is_an_error() {
    let field = |rules: &str| fail(&kit(&format!("\n<input v-model=\"sys.status\" {rules}/>")));
    for (rules, want) in [
        (r#"rules="requird""#, "did you mean 'required'"),
        (
            r#":rules="[min_length]""#,
            "write min_length(3), or min_length(3, 'what is wrong')",
        ),
        (r#":rules="[between(3)]""#, "write between(3, 3)"),
        (r#":rules="[min_length('a')]""#, "rules"),
        (
            r#":rules="[sys.status == 'a']""#,
            "is a bool; say what is wrong",
        ),
        (
            r#":rules="[sys.count]""#,
            "a rule is text that says what is wrong",
        ),
        (
            r#":rules="[sys.pick]""#,
            "must be pub fn pick(&self, value: &str) -> Option<String>",
        ),
        (r#":rules="[crate::a b]""#, "is no path of a Rust function"),
        (r#"lazy-rules"#, "there are none"),
        (r#"rules="required" lazy-rules="later""#, "ondemand"),
    ] {
        let (message, line) = field(rules);
        assert!(message.contains(want), "{rules}: {message}");
        assert_eq!(line, src_line(), "{rules}: {message}");
    }
    let (message, _) = fail(&kit(r#"<checkbox :model="sys.busy" :rules="[email]"/>"#));
    assert!(
        message.contains("email isn't for a field that holds a bool"),
        "{message}"
    );
    let (message, _) = fail(&kit(r#"<btn label="A" rules="required"/>"#));
    assert!(message.contains("rules"), "{message}");
}

/// The line that the second line of a template in `kit` is.
fn src_line() -> u32 {
    kit("").lines().count() as u32 + 1
}

#[test]
fn a_wrong_form_is_an_error() {
    for (template, want) in [
        (
            r#"<btn type="submit" label="A"/>"#,
            "is for a button in a <form>",
        ),
        (
            r#"<form><btn type="send" label="A"/></form>"#,
            "type is button, submit or reset, not 'send'",
        ),
        (
            r#"<form><col><form><text>a</text></form></col></form>"#,
            "can't be in another one",
        ),
        (
            r#"<box><overlay v-if="sys.busy" backdrop-submits @close="sys.reset"><text>a</text></overlay></box>"#,
            "is for an <overlay> with a <form> in it",
        ),
        (
            r#"<box><overlay v-if="sys.busy" backdrop-submits><form><text>a</text></form></overlay></box>"#,
            "backdrop-submits needs @close",
        ),
        (
            r#"<col><input v-model="sys.status" rules="$rules"/></col>"#,
            "$rules are those that a component is given",
        ),
        (
            r#"<col><form id="a"><text>a</text></form><form id="a"><text>b</text></form></col>"#,
            "id 'a' is used twice",
        ),
        (
            r#"<col greedy><text>a</text></col>"#,
            "greedy only applies to a <form>",
        ),
        (
            r#"<col><form v-for="p in sys.procs" autofocus><input v-model="p.name"/></form></col>"#,
            "each row has one",
        ),
        (
            r#"<form @sumbit="sys.reset"><text>a</text></form>"#,
            "submit",
        ),
    ] {
        let (message, _) = fail(&kit(template));
        assert!(message.contains(want), "{template}: {message}");
    }
}

const LISTS: &str = r#"<import src="ruvi:kit/inputs"/><import src="ruvi:kit/overlays/select"/><rscript>
#[derive(ruvi::Item)]
pub struct Food { pub value: String, pub label: String, pub picked: bool, pub price: f32 }
#[derive(ruvi::Item)]
pub struct Place { pub id: u32, pub name: String }
#[derive(ruvi::Store)]
pub struct Page {
    pub at: String,
    pub foods: Vec<Food>,
    pub places: Vec<Place>,
}
</rscript>
"#;

fn lists(template: &str) -> String {
    format!("{LISTS}<template>{template}</template>")
}

#[test]
fn options_name_their_fields() {
    let group = |attrs: &str| lists(&format!("<option-group {attrs}/>"));
    code(&group(
        r#"v-model="page.at" :options="page.foods" :rules="[required]""#,
    ));
    code(&group(
        r#":options="page.foods" type="checkbox" :rules="[min_picked(1)]""#,
    ));
    code(&group(
        r#"v-model="page.at" :options="page.places" option-value="id" option-label="name""#,
    ));
    for (attrs, want) in [
        (
            r#"v-model="page.at" :options="page.places""#,
            "have no field or getter 'value'; they have: id, name",
        ),
        (
            r#"v-model="page.at" :options="page.foods" option-label="titel""#,
            "no field or getter 'titel'",
        ),
        (
            r#"v-model="page.at" :options="page.foods" option-disable="gone""#,
            "no field or getter 'gone'",
        ),
        (
            r#":options="page.places" option-label="name" type="toggle""#,
            "no field or getter 'picked'",
        ),
        (r#":options="page.foods""#, "v-model"),
        (r#"v-model="page.at""#, "needs options"),
        (
            r#"v-model="page.at" :options="page.at""#,
            "this prop takes a list, like store.items, not 'page.at'",
        ),
        (
            r#"v-model="page.at" :options="page.foods" rules="min_picked(1)""#,
            "more than one can be picked",
        ),
        (
            r#"type="checkbox" :options="page.foods" rules="email""#,
            "isn't for picked options",
        ),
    ] {
        let (message, _) = fail(&group(attrs));
        assert!(message.contains(want), "{attrs}: {message}");
    }
}

#[test]
fn what_an_expression_asks_a_list() {
    let text = |e: &str| lists(&format!("<text>{{{{ {e} }}}}</text>"));
    for e in [
        "count(page.foods, 'picked')",
        "join(page.foods, 'picked', 'label')",
        "find(page.places, 'id', 3, 'name')",
        "find(page.places, 'id', page.at, 'name')",
        "count(page.places, 'gone') ?? 0",
    ] {
        code(&text(e));
    }
    for (e, want) in [
        (
            "count(page.foods, 'label')",
            "have no bool field 'label'; they have: picked",
        ),
        ("count(page.at, 'x')", "is no list"),
        ("count(page.foods)", "write count(page.todos, 'done')"),
        ("find(page.places, 'id', true, 'name')", "write find("),
        (
            "join(page.foods, page.at, 'label')",
            "names of fields as text",
        ),
        ("count(page.foods, 'picked') ?? 'none'", "what is after ??"),
    ] {
        let (message, _) = fail(&text(e));
        assert!(message.contains(want), "{e}: {message}");
    }
    // A field that the items don't have.
    let row = |e: &str| {
        lists(&format!(
            "<text v-for=\"p in page.places\">{{{{ {e} }}}}</text>"
        ))
    };
    let shown = |src: &str| ui(src).texts[0].literal();
    assert_eq!(shown(&row("p.icon ?? 'none'")), "none");
    assert_eq!(shown(&row("p[''] ?? p.icon ?? 'none'")), "none");
    code(&row("p['name'] ?? p.icon ?? ''"));
    for (e, want) in [
        ("p.icon", "no field or getter 'icon'"),
        ("p['icon'] ?? 'none'", "no field or getter 'icon'"),
        ("p.name ?? 3", "is a string, and what is after ?? a f32"),
        ("q.name ?? ''", "undefined name"),
    ] {
        let (message, _) = fail(&row(e));
        assert!(message.contains(want), "{e}: {message}");
    }
}

#[test]
fn the_words_of_the_kit() {
    let words = |tag: &str| {
        let src = format!(
            "<style>{tag}</style>{}",
            app("<text>{{ word('cancel') }}</text>")
        );
        compile_str(&src, "test.rui")
    };
    assert!(
        words(r#"<defaults for="words" cancel="Abbrechen" min_length="Mindestens {}"/>"#).is_ok()
    );
    for (tag, want) in [
        (r#"<defaults for="words" cancle="Nein"/>"#, "cancel"),
        (
            r#"<defaults for="words" min_length="Zu kurz {} {}"/>"#,
            "{}",
        ),
    ] {
        let message = words(tag).map(|_| ()).unwrap_err().to_string();
        assert!(message.contains(want), "{message}");
    }
    let (message, _) = fail(&app("<text>{{ word('cancle') }}</text>"));
    assert!(message.contains("cancel"), "{message}");
    let (message, _) = fail(&app("<text>{{ word('min_length') }}</text>"));
    assert!(message.contains("min_length"), "{message}");
}

#[test]
fn rules_of_an_uploader_are_about_how_many() {
    let up = |rules: &str| {
        lists(&format!(
            r#"<uploader :files="page.places" rules="{rules}"/>"#
        ))
    };
    let out = code(&up("required, max_picked(3)"));
    assert!(out.contains("rules::min_picked") && out.contains("rules::max_picked"));
    let (m, _) = fail(&up("email"));
    assert!(m.contains("email isn't for picked options"), "{m}");
    let (m, _) = fail(&lists(r#"<uploader :files="page.at" />"#));
    assert!(m.contains("this prop takes a list"), "{m}");
}

#[test]
fn a_component_hands_its_rules_to_a_field_in_it() {
    let own = |field: &str, uses: &str| {
        let own = format!(
            "<component name=\"named\" props=\"model label=''\"><col><text>{{{{ label }}}}</text>{field}</col></component>"
        );
        kit(&format!("<col>{uses}</col>")).replacen("<template", &format!("{own}<template"), 1)
    };
    let field = r#"<input v-model="model" rules="$rules" lazy-rules/>"#;
    let without = code(&own(field, r#"<named v-model="sys.status"/>"#));
    assert!(!without.contains("ruvi_rule"), "none given, none there");
    let with = code(&own(
        field,
        r#"<named v-model="sys.status" rules="required"/>"#,
    ));
    assert!(with.contains("ruvi_rule"));
    // Not one that has no such field.
    let (m, _) = fail(&own(
        r#"<input v-model="model"/>"#,
        r#"<named v-model="sys.status" rules="required"/>"#,
    ));
    assert!(m.contains("can't have rules"), "{m}");
    let (m, _) = fail(&own(
        field,
        r#"<named v-model="sys.status" rules="requird"/>"#,
    ));
    assert!(m.contains("did you mean 'required'"), "{m}");
}

#[test]
fn what_a_slot_gives_can_be_bound() {
    let own = r#"<component name="own" props="model"><col><slot :value="model"/></col></component><template"#;
    let uses = r#"<own v-model="sys.status"><template #default="{ value }"><input v-model="value"/></template></own>"#;
    let got = code(&kit(uses).replacen("<template", own, 1));
    assert!(got.contains("fn ruvi_editing"));
}
