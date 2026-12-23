#!/bin/sh
# Opens an app's second window on a virtual X server, and checks that there is
# just one, that closing it leaves the app running, and that the app ends with
# its last window.
#
#     cargo build -p two-windows && ci/two-windows.sh
#
# Needs xvfb, xdotool, python3 and Mesa's Vulkan driver.
set -eu
app="${CARGO_TARGET_DIR:-target}/debug/two-windows"

if [ "${1:-}" != inside ]; then
    # As in window.sh.
    XDG_RUNTIME_DIR=$(mktemp -d)
    export XDG_RUNTIME_DIR
    trap 'rm -rf "$XDG_RUNTIME_DIR"' EXIT
    unset WAYLAND_DISPLAY
    VK_DRIVER_FILES=$(ls /usr/share/vulkan/icd.d/lvp_icd*.json | head -n 1)
    export VK_DRIVER_FILES
    xvfb-run -a -s "-screen 0 1000x700x24" "$0" inside
    exit
fi

"$app" &
pid=$!
trap 'kill $pid 2>/dev/null || true' EXIT
fail() {
    echo "two windows: $1" >&2
    exit 1
}
find_window() {
    timeout 20 xdotool search --sync --onlyvisible --name "^$1\$" | head -n 1
}
close_window() {
    python3 "$(dirname "$0")/close-window.py" "$1"
    sleep 1
}
# Tab to "Settings", the first button, and press it.
open_settings() {
    xdotool windowfocus --sync "$first"
    xdotool key Tab
    sleep 0.3
    xdotool key Return
}

first=$(find_window "Two windows")
[ -n "$first" ] || fail "no first window"
sleep 1
open_settings
second=$(find_window Settings)
[ -n "$second" ] || fail "the second window doesn't open"
sleep 1

xdotool windowfocus --sync "$first"
xdotool key Return
sleep 1
count=$(xdotool search --onlyvisible --name '^Settings$' | wc -l)
[ "$count" -eq 1 ] || fail "$count settings windows, not 1"

close_window "$first"
kill -0 $pid 2>/dev/null || fail "the app ended with its first window"
close_window "$second"
for _ in 1 2 3 4 5 6 7 8 9 10; do
    kill -0 $pid 2>/dev/null || break
    sleep 0.5
done
kill -0 $pid 2>/dev/null && fail "the app outlives its last window"
wait $pid || fail "it ended with an error"
echo "two windows: ok"
