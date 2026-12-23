#!/bin/sh
# Makes the website in target/site: the page in this folder, and docs/ as a
# book under /docs. Needs mdbook.
#
#     site/build.sh && python3 -m http.server -d target/site
set -eu
cd "$(dirname "$0")/.."
book=target/site-book
out=target/site
rm -rf "$book" "$out"
mkdir -p "$book/src" "$out"
cp site/book.toml "$book/"
cp docs/*.md site/SUMMARY.md "$book/src/"
cp CONTRIBUTING.md "$book/src/contributing.md"
cp CHANGELOG.md "$book/src/changelog.md"
# Links to what isn't in the book go to GitHub.
repo=https://github.com/prolaxu/ruvi/blob/main
sed -i -e "s#](\.\./#]($repo/#g" -e 's#](docs/#](#g' -e 's#](CHANGELOG.md)#](changelog.md)#g' "$book"/src/*.md
mdbook build "$book" -d "$PWD/$out/docs"
cp -r site/index.html site/assets "$out/"
