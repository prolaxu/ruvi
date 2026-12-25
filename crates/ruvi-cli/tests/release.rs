//! Nothing of the dev tools is in a program that is shipped. It needs a release
//! build, so it only runs when asked:
//!
//! ```sh
//! cargo build --release -p counter
//! RUVI_RELEASED=target/release/counter cargo test -p ruvi-cli --test release -- --ignored
//! ```

/// Texts that are only in the code for `ruvi dev`: the connection, its
/// messages, the table of elements, the checks and the recorder.
const ONLY_IN_DEV: &[&str] = &[
    "RUVI_DEV",
    "state kept",
    "set in ruvi dev",
    "can't reach ruvi dev",
    "/proc/self/status",
    "s.click(",
    "s.type_text(",
    "is cut off: ",
    "small-target",
    "ruvi:kit/",
];

fn found(program: &[u8]) -> Vec<&'static str> {
    let has = |t: &&&str| program.windows(t.len()).any(|w| w == t.as_bytes());
    ONLY_IN_DEV.iter().filter(has).copied().collect()
}

#[test]
fn it_would_be_noticed() {
    assert_eq!(
        found(b"\0\0state kept\0RUVI_DEV"),
        ["RUVI_DEV", "state kept"]
    );
}

#[test]
#[ignore = "needs a release build; see the top of the file"]
fn a_release_has_no_dev_tools() {
    let path = std::env::var_os("RUVI_RELEASED").expect("RUVI_RELEASED, the program to look in");
    // Tests run in the crate's folder; the path is from the workspace's.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let program = std::fs::read(root.join(path)).expect("a program");
    assert_eq!(found(&program), [""; 0]);
}
