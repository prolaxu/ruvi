#!/bin/sh
# Makes the website in target/site: the page in this folder, docs/ as a book
# under /docs, and the examples under /live. Needs mdbook, python3,
# wasm-bindgen (the version of Cargo.lock) and Rust's target
# wasm32-unknown-unknown; with wasm-opt what one downloads gets smaller.
#
#     site/build.sh && python3 -m http.server -d target/site
#
# `site/build.sh pages` leaves the examples as they were last built.
# Building them takes some minutes and up to 8 GB of memory.
set -eu
cd "$(dirname "$0")/.."
book=target/site-book
out=target/site-new
live=target/site-live
if [ "${1:-}" != pages ] || [ ! -d "$live" ]; then
    rm -rf "$live"
    cargo build -p ruvi-live --profile web --target wasm32-unknown-unknown --locked
    wasm-bindgen --target web --no-typescript --out-dir "$live" \
        target/wasm32-unknown-unknown/web/ruvi_live.wasm
    wasm=$live/ruvi_live_bg.wasm
    if command -v wasm-opt >/dev/null; then
        wasm-opt -Oz --enable-bulk-memory --enable-nontrapping-float-to-int \
            --enable-sign-ext --enable-mutable-globals --enable-reference-types \
            --enable-multivalue -o "$wasm.small" "$wasm"
        mv "$wasm.small" "$wasm"
    fi
    cp site/live/fonts/* "$live/"
fi
rm -rf "$book" "$out"
mkdir -p "$book/src" "$out"
cp -r site/book.toml site/docs.css site/theme "$book/"
cp docs/*.md site/SUMMARY.md "$book/src/"
cp CONTRIBUTING.md "$book/src/contributing.md"
cp CHANGELOG.md "$book/src/changelog.md"
# Links to what isn't in the book go to GitHub.
repo=https://github.com/prolaxu/ruvi/blob/main
sed -i -e "s#](\.\./#]($repo/#g" -e 's#](docs/#](#g' -e 's#](CHANGELOG.md)#](changelog.md)#g' "$book"/src/*.md
python3 site/pages.py "$book/src/components" "$out/index.html"
mdbook build "$book" -d "$PWD/$out/docs"
python3 site/finish.py "$out/docs"
cp -r site/live.js site/docs.js site/demo.css site/assets "$out/"
cp -r "$live" "$out/live"
# The address of a server that runs pages, see playground/server.py.
if [ -n "${RUVI_PLAYGROUND:-}" ]; then
    python3 site/playground.py "$out" "$RUVI_PLAYGROUND"
fi
python3 site/stamp.py "$out"
# Only now: when something above fails, the last good one stays.
rm -rf target/site
mv "$out" target/site
