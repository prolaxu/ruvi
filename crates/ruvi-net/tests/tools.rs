//! What `ruvi dev` sees of a request, and what it can do to the next one.
//! In a program of its own, as there is one line to `ruvi dev` in each.
#![cfg(debug_assertions)]

use ruvi::dev::{self, Value};
use ruvi_net::{get, Error};
use std::sync::mpsc::channel;

#[test]
fn requests_are_listed_and_changed() {
    let (say, heard) = channel();
    dev::connect(say);
    let next = || Value::parse(&heard.try_recv().expect("a message")).expect("JSON");
    let rules = r#"[
        {"url":"https://b.test/a?*","method":"GET","then":"answer","status":500,"body":"no"},
        {"url":"https://b.test/b","method":"GET","then":"fail"}
    ]"#;
    dev::set_rules(Value::parse(rules).expect("JSON"));

    let r = get("https://b.test/a?x=1").bearer("secret").send();
    assert_eq!(r.map(|r| (r.status, r.text())), Ok((500, "no".into())));
    let sent = next();
    assert_eq!(
        (sent.text("is"), sent.text("url")),
        ("request", "https://b.test/a?x=1")
    );
    assert!(!sent.to_string().contains("secret"), "{sent}");
    let answer = next();
    assert_eq!((answer.num("status"), answer.text("how")), (500.0, "faked"));
    assert_eq!(answer.num("id"), sent.num("id"));

    let r = get("https://b.test/b").send();
    assert!(matches!(r, Err(Error::Network(_))), "{r:?}");
}
