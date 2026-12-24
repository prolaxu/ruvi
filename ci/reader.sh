#!/bin/sh
# Opens a real window on a virtual X server, and reads and uses it through the
# desktop's accessibility bus, as a screen reader does.
#
#     cargo build -p counter && ci/reader.sh
#
# Needs xvfb, dbus, at-spi2-core, and python3 with gi and Atspi.
set -eu
app="${CARGO_TARGET_DIR:-target}/debug/counter"

if [ "${1:-}" != inside ]; then
    # A session of its own, so it can't get to that of whoever runs this.
    XDG_RUNTIME_DIR=$(mktemp -d)
    export XDG_RUNTIME_DIR
    trap 'rm -rf "$XDG_RUNTIME_DIR"' EXIT
    unset WAYLAND_DISPLAY AT_SPI_BUS_ADDRESS
    xvfb-run -a -s "-screen 0 900x800x24" dbus-run-session -- "$0" inside
    exit
fi

for dir in /usr/libexec /usr/lib/at-spi2-core /usr/lib; do
    [ -x $dir/at-spi-bus-launcher ] && launcher=$dir/at-spi-bus-launcher && break
done
"$launcher" --launch-immediately --a11y=1 --screen-reader=1 &
bus=$!
# If the app asks first, D-Bus starts another launcher for it, which says that
# no screen reader is running.
tries=0
until dbus-send --session --print-reply --dest=org.freedesktop.DBus / \
    org.freedesktop.DBus.NameHasOwner string:org.a11y.Bus | grep -q 'boolean true'; do
    tries=$((tries + 1))
    [ $tries -lt 100 ] || { echo "the accessibility bus didn't start" >&2; exit 1; }
    sleep 0.1
done
"$app" &
pid=$!
trap 'kill $pid $bus 2>/dev/null || true' EXIT
timeout 40 python3 "$(dirname "$0")/read-window.py" "$pid"
kill -0 $pid || { echo "the app ended by itself" >&2; exit 1; }
