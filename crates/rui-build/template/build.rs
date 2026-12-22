fn main() {
    // Imported .rui files and stores are found and watched automatically.
    rui_build::compile("ui/app.rui");
    // A page per component, for tests/components.rs.
    rui_build::compile_dir("tests/ui");
}
