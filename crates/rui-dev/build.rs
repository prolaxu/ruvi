fn main() {
    rui_build::compile("ui/app.rui");
    // An app for tests/socket.rs to talk to.
    rui_build::compile_dir("tests/ui");
}
