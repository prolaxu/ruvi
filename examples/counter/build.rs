fn main() {
    // Imports and <rscript src> files are found and watched automatically.
    ruvi_build::compile("ui/app.rui");
    // A test page per component, for tests/components.rs.
    ruvi_build::compile_dir("tests/ui");
}
