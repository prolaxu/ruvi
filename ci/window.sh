#!/bin/sh
# Opens a real window on a virtual X server, with software Vulkan and with
# OpenGL alone, and checks that it draws, takes its name and closes.
#
#     cargo build -p counter && ci/window.sh
#
# Needs xvfb, xdotool, ImageMagick, python3 and Mesa's Vulkan and EGL drivers.
set -eu
app="${CARGO_TARGET_DIR:-target}/debug/counter"
icds=/usr/share/vulkan/icd.d

if [ "${1:-}" != inside ]; then
    # A folder of its own, so it can't find the Wayland session of whoever
    # runs this.
    XDG_RUNTIME_DIR=$(mktemp -d)
    export XDG_RUNTIME_DIR
    trap 'rm -rf "$XDG_RUNTIME_DIR"' EXIT
    unset WAYLAND_DISPLAY
    vulkan=$(ls $icds/lvp_icd*.json | head -n 1)
    VK_DRIVER_FILES=$vulkan xvfb-run -a -s "-screen 0 900x800x24" "$0" inside vulkan
    VK_DRIVER_FILES=/none.json xvfb-run -a -s "-screen 0 900x800x24" "$0" inside opengl
    exit
fi

"$app" &
pid=$!
trap 'kill $pid 2>/dev/null || true' EXIT
fail() {
    echo "window test, $2: $1" >&2
    exit 1
}

window=$(timeout 20 xdotool search --sync --onlyvisible --class '^counter$' | head -n 1)
[ -n "$window" ] || fail "no window with the class 'counter'" "$2"

# Text and buttons are many colors; a window that isn't drawn is one.
colors=0
for _ in 1 2 3 4 5 6 7 8 9 10; do
    kill -0 $pid 2>/dev/null || fail "the app ended by itself" "$2"
    colors=$(import -window "$window" -format %k info:)
    [ "$colors" -gt 20 ] && break
    sleep 0.5
done
[ "$colors" -gt 20 ] || fail "nothing is drawn ($colors colors)" "$2"

# As a click on the close button does.
python3 "$(dirname "$0")/close-window.py" "$window"
for _ in 1 2 3 4 5 6 7 8 9 10; do
    kill -0 $pid 2>/dev/null || break
    sleep 0.5
done
kill -0 $pid 2>/dev/null && fail "it doesn't close" "$2"
wait $pid || fail "it ended with an error" "$2"
echo "window test, $2: ok"
