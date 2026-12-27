#!/bin/sh
# Builds once what every run of the playground uses, in target/playground:
# ruvi for the browser, the generator, the compiler and wasm-bindgen.
#
#     playground/prepare.sh && playground/server.py
#
# Needs Rust with the target wasm32-unknown-unknown, wasm-bindgen of the version
# in Cargo.lock, and bwrap (bubblewrap).
set -eu
cd "$(dirname "$0")/.."
top=$PWD
ready=$top/target/playground
build=$ready/build
wasm=wasm32-unknown-unknown
# RUVI_CARGO: another cargo to build with.
cargo=${RUVI_CARGO:-cargo}
manifest=$top/playground/Cargo.toml
page=$top/playground/page
export CARGO_TARGET_DIR="$build" CARGO_INCREMENTAL=0
mkdir -p "$ready/out"
$cargo build --manifest-path "$manifest" -p gen --locked
OUT_DIR=$ready/out "$build/debug/gen" "$page/ui/app.rui" >/dev/null
OUT_DIR=$ready/out $cargo build --manifest-path "$manifest" -p page --target $wasm --locked \
    --message-format=json >"$ready/built.json"

# Only what a run needs, for its sandbox to see nothing else.
new=$ready/new
rm -rf "$new"
mkdir -p "$new/bin" "$new/lib"
cp "$build/debug/gen" "$(command -v wasm-bindgen)" "$new/bin/"
cp "$page/src/lib.rs" "$new/lib.rs"
# The libraries of this build, and not those of one before.
python3 - "$ready/built.json" "$new/lib" <<'PY'
import json, shutil, sys
for line in open(sys.argv[1]):
    made = json.loads(line) if line.startswith("{") else {}
    if "build-script" not in str(made.get("target", {}).get("kind")):
        for f in made.get("filenames", []):
            if f.endswith((".rlib", ".so")):
                shutil.copy(f, sys.argv[2])
PY
rm -rf "$ready/tools"
mv "$new" "$ready/tools"
cp "$top/playground/run.sh" "$ready/tools/bin/run"
rustc --print sysroot >"$ready/sysroot"
