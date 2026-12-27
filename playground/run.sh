#!/bin/sh
# Compiles /work/app.rui to /work/out, in the sandbox of server.py. Ends with
# 10 if the page is wrong, 11 if its Rust is.
set -u
t=/tools
cd /work
mkdir -p gen out
# As cargo has it, for macros that ask.
export CARGO_PKG_NAME=page CARGO_CRATE_NAME=page CARGO_PKG_VERSION=0.0.0 CARGO_MANIFEST_DIR=$t
OUT_DIR=/work/gen $t/bin/gen app.rui >/dev/null 2>gen.txt || exit 10
OUT_DIR=/work/gen /rust/bin/rustc --crate-name page --edition=2021 $t/lib.rs \
    --crate-type cdylib --emit=link --target wasm32-unknown-unknown \
    --error-format=json -C panic=abort -C embed-bitcode=no -C strip=debuginfo \
    -L $t/lib --extern ruvi --extern wasm_bindgen --extern web_sys \
    -o page.wasm 2>rustc.txt || exit 11
$t/bin/wasm-bindgen --target web --no-typescript --remove-name-section \
    --remove-producers-section --out-dir out --out-name page page.wasm 2>bindgen.txt || exit 12
