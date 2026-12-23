fn main() {
    ruvi_build::compile("ui/app.rui");
    // An app for tests/socket.rs to talk to.
    ruvi_build::compile_dir("tests/ui");
}
