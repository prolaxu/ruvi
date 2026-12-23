//! The `ruvi` command, as a person types it.

use std::path::Path;
use std::process::{Command, Output};

fn ruvi(args: &[&str], dir: &Path) -> (Output, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ruvi"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("ruvi runs");
    let all = [out.stdout.as_slice(), out.stderr.as_slice()].concat();
    (out, String::from_utf8_lossy(&all).into_owned())
}

/// A folder of this test's own, that is in no package.
fn empty(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("ruvi-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    dir
}

#[test]
fn says_what_it_can_do() {
    let dir = empty("help");
    for args in [&[][..], &["--help"], &["help"]] {
        let (out, said) = ruvi(args, &dir);
        assert!(out.status.success(), "{said}");
        for command in ["new", "dev", "check", "android", "ios"] {
            assert!(said.contains(&format!("\n  {command} ")), "{said}");
            let (out, more) = ruvi(&[command, "--help"], &dir);
            assert!(out.status.success(), "{more}");
            assert!(more.contains(&format!("ruvi {command}")), "{more}");
        }
        assert!(!said.contains('\x1b'), "no colors in a pipe: {said}");
    }
    let (_, version) = ruvi(&["--version"], &dir);
    assert_eq!(version.trim(), concat!("ruvi ", env!("CARGO_PKG_VERSION")));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn helps_when_it_is_used_wrong() {
    let dir = empty("wrong");
    for (args, says) in [
        (&["chekc"][..], "did you mean `ruvi check`?"),
        (&["build"], "cargo build --release"),
        (&["frobnicate"], "`ruvi --help` lists them"),
        (&["new"], "which folder?"),
        (&["check"], "ruvi new my-app"),
        (&["android", "--rum"], "there is no option `--rum`"),
    ] {
        let (out, said) = ruvi(args, &dir);
        assert!(
            !out.status.success() && said.contains(says),
            "{args:?}: {said}"
        );
        assert!(said.starts_with("error: "), "{said}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn makes_an_app_once() {
    let dir = empty("new");
    let (out, said) = ruvi(&["new", "my-app"], &dir);
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("Created my-app") && said.contains("cd my-app"),
        "{said}"
    );
    let manifest = std::fs::read_to_string(dir.join("my-app/Cargo.toml")).expect("a manifest");
    assert!(manifest.contains("ruvi-build = "), "{manifest}");
    assert!(!manifest.contains("__"), "{manifest}");
    let (out, said) = ruvi(&["new", "my-app"], &dir);
    assert!(!out.status.success() && said.contains("my-app"), "{said}");
    let _ = std::fs::remove_dir_all(dir);
}
