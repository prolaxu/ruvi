use std::path::Path;

fn main() {
    // A page per feature; tests/<feature>.rs drives it.
    ruvi_build::compile_dir("ui");
    // A page per kit component, in the kit's sections; tests/kit/ drives them.
    let kit = Path::new("ui/kit");
    println!("cargo:rerun-if-changed={}", kit.display());
    for section in std::fs::read_dir(kit).expect("ui/kit").flatten() {
        ruvi_build::compile_dir(section.path());
    }
}
