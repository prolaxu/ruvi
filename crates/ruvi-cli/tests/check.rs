//! The `ruvi check` program, as editors and CI run it.

use std::io::Write;
use std::process::{Command, Stdio};

/// Runs `ruvi check` with `input` on stdin: whether it succeeded, and its output.
fn check(args: &[&str], input: &str) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ruvi"))
        .arg("check")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("ruvi check runs");
    let mut stdin = child.stdin.take().expect("piped");
    // It may exit without reading stdin.
    let _ = stdin.write_all(input.as_bytes());
    drop(stdin);
    let out = child.wait_with_output().expect("ruvi check exits");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn reports_errors_where_they_are() {
    let stdin = ["--stdin", "app.rui"];
    assert_eq!(
        check(&stdin, "<template>\n<col />\n</template>"),
        (true, String::new())
    );
    let (ok, out) = check(&stdin, "<template>\n<col bogus=\"1\" />\n</template>");
    assert!(!ok && out.starts_with("app.rui:2:1: error: "), "{out}");
}

#[test]
fn a_missing_file_is_named_first() {
    let (ok, out) = check(&["nope.rui"], "");
    assert!(
        !ok && out.starts_with("nope.rui:1:1: error: cannot read the file: "),
        "{out}"
    );
}
