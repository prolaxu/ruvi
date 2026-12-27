//! Compiles every example in `demos/` and lists them for `src/lib.rs`.
//! `RUVI_DEMOS=data,lists` takes only those folders: all of them in one crate
//! need over 4 GB of memory to build.

use std::fmt::Write;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=demos");
    println!("cargo:rerun-if-env-changed=RUVI_DEMOS");
    let only = std::env::var("RUVI_DEMOS").unwrap_or_default();
    ruvi_build::share_icons();
    let mut names = Vec::new();
    for section in std::fs::read_dir("demos").expect("demos").flatten() {
        let section = section.path();
        let name = section.file_name().expect("a name").to_string_lossy();
        if !only.is_empty() && !only.split(',').any(|o| o == name) {
            continue;
        }
        ruvi_build::compile_dir(&section);
        for file in std::fs::read_dir(&section).expect("a folder").flatten() {
            let file = file.path();
            // Not the folder with the icons of one.
            if file.extension().is_none_or(|e| e != "rui") {
                continue;
            }
            let name = file.file_stem().expect("a name").to_string_lossy();
            names.push(name.into_owned());
        }
    }
    names.sort();
    if let Some(twice) = names.windows(2).find(|w| w[0] == w[1]) {
        panic!("two examples are called {}", twice[0]);
    }
    let mut out = String::new();
    for name in &names {
        let module = name.replace('-', "_");
        writeln!(out, "mod {module} {{ ruvi::include_ui!({name:?}); }}").unwrap();
    }
    // Calls `$with!` with the name and the module of each.
    out += "#[allow(unused_macros)]\nmacro_rules! demos { ($with:ident) => { $with! {\n";
    for name in &names {
        writeln!(out, "    {name:?} {},", name.replace('-', "_")).unwrap();
    }
    out += "} } }\n";
    let dir = std::env::var_os("OUT_DIR").expect("OUT_DIR");
    std::fs::write(Path::new(&dir).join("demos.rs"), out).expect("demos.rs");
}
