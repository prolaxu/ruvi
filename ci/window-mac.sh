#!/bin/sh
# Opens a real window on macOS, saves a picture of the screen, and checks that
# the app keeps running.
#
#     cargo build -p counter && ci/window-mac.sh out.png
set -eu
target/debug/counter &
pid=$!
trap 'kill $pid 2>/dev/null || true' EXIT
sleep 8
kill -0 $pid 2>/dev/null || { echo "the app ended by itself" >&2; exit 1; }
screencapture -x "${1:-window.png}"
# How many windows of its own are on the screen.
windows=$(swift - "$pid" <<'SWIFT'
import CoreGraphics
let pid = Int(CommandLine.arguments[1])!
let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
print(all.filter { $0[kCGWindowOwnerPID as String] as? Int == pid }.count)
SWIFT
)
[ "$windows" -gt 0 ] || { echo "no window" >&2; exit 1; }
echo "window test, macOS: ok, $windows window(s)"
