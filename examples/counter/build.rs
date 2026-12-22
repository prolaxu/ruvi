fn main() {
    // Imports and <rscript src> files are found and watched automatically.
    rui_build::compile("ui/app.rui");
    // A test page per component, for tests/components.rs.
    rui_build::compile_dir("tests/ui");
}
