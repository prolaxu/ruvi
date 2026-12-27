//! What is said about a `<route>` or a `to` that can't work.

use super::*;

const ROUTE: &str = "<rscript>import \"ruvi:route\";</rscript>";

fn wrong(body: &str, want: &str) {
    let (e, _) = fail(&format!("{ROUTE}<template><col>{body}</col></template>"));
    assert!(e.contains(want), "got: {e}\nwant: {want}");
}

#[test]
fn a_page_with_routes() {
    let ui = ui(&format!(
        r#"{ROUTE}<template><col>
            <box to="/orders/7"><text>x</text></box>
            <route path="/orders/new"><text>new</text></route>
            <route path="/orders/:id"><text>{{{{ id }}}}</text><text>two</text></route>
            <route path="*"><text>none</text></route>
        </col></template>"#
    ));
    let action = ui.boxes[0].action.as_ref().expect("an action");
    let Some(crate::model::Step::Call(call)) = action.steps.last() else {
        panic!("not a call: {action:?}");
    };
    assert_eq!(call.path(), "route.go");
    assert_eq!(ui.stores.len(), 1);
}

#[test]
fn what_is_wrong_with_a_route() {
    wrong(r#"<route><text>x</text></route>"#, "a <route> has a path");
    wrong(r#"<route path="orders" />"#, "a <route> has a path");
    wrong(r#"<route path="/a/*/b" />"#, "at the end of a path");
    wrong(r#"<route path="/:Id" />"#, "a name has a-z");
    wrong(r#"<route path="/:a/:a" />"#, "in this path twice");
    wrong(r#"<route path="/a" class="p-2" />"#, "class");
    wrong(
        r#"<route path="/a/:id" /><route path="/a/new" />"#,
        "never shows: one before it takes all of '/a/new'",
    );
}

#[test]
fn a_page_that_is_not_there() {
    wrong(
        r#"<box to="/ordres" /><route path="/orders" /><route path="*" />"#,
        "no <route> is for '/ordres'; there are: *, /orders",
    );
    wrong(r#"<box to="orders" />"#, "to is the path of a page");
    wrong(
        r#"<box to="/a" href="https://a.b" />"#,
        "both say what a click opens",
    );
}

#[test]
fn the_import_is_named() {
    for body in [r#"<route path="/a" />"#, r#"<box to="/a" />"#] {
        let (e, _) = fail(&format!("<template><col>{body}</col></template>"));
        assert!(e.contains("import \"ruvi:route\";"), "{e}");
    }
}
