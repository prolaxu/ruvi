fn main() {
    // Imported .rui files and stores are found and watched automatically.
    ruvi_build::compile("ui/app.rui");
    // A page per component, for tests/components.rs.
    ruvi_build::compile_dir("tests/ui");
}
