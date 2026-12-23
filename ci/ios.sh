#!/bin/sh
# Starts the counter in the iOS simulator, saves a picture of its screen, and
# checks that it keeps running. Needs a Mac with Xcode.
#
#     ci/ios.sh out.png
set -eu
phone=$(xcrun simctl list devices available | grep -oE 'iPhone.*\([0-9A-F-]{36}\)' | grep -oE '[0-9A-F-]{36}' | head -n 1)
[ -n "$phone" ] || { echo "no simulator for an iPhone" >&2; exit 1; }
xcrun simctl boot "$phone" 2>/dev/null || true
xcrun simctl bootstatus "$phone" -b >/dev/null
cargo run -q -p rui-build --bin rui-pack -- ios -p counter --run | tee "${1:-ios.png}.log"
sleep 10
xcrun simctl io "$phone" screenshot "${1:-ios.png}"
xcrun simctl spawn "$phone" launchctl list | grep -q app.counter || {
    echo "the app ended by itself" >&2
    xcrun simctl spawn "$phone" log show --last 1m --predicate 'process == "counter"' | tail -n 40
    exit 1
}
echo "iOS test: ok"
