"""Finds the window of process argv[1] on the accessibility bus, prints what
is in it, presses its buttons and checks that what it says changes."""

import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

pid = int(sys.argv[1])


def window():
    desktop = Atspi.get_desktop(0)
    for i in range(desktop.get_child_count()):
        app = desktop.get_child_at_index(i)
        if app and app.get_process_id() == pid and app.get_child_count():
            return app.get_child_at_index(0)


def walk(node, deep=0):
    node.clear_cache()
    yield deep, node
    for i in range(node.get_child_count()):
        child = node.get_child_at_index(i)
        if child:
            yield from walk(child, deep + 1)


def said(node):
    name = node.get_name()
    text = node.get_text_iface()
    return name or (text and Atspi.Text.get_text(text, 0, -1)) or ""


def read():
    return [(d, n.get_role_name(), said(n), n) for d, n in walk(window())]


end = time.time() + 20
while not (window() and len(read()) > 3):
    if time.time() > end:
        sys.exit("no window with anything in it on the accessibility bus")
    time.sleep(0.3)

before = read()
for deep, role, name, _ in before:
    print("  " * deep + f"{role} {name!r}")
buttons = [b for b in before if "button" in b[1]]
if not buttons or not all(b[2] for b in buttons):
    sys.exit("buttons without a name, or none at all")

changed = False
for _, _, name, node in buttons:
    if not node.get_action_iface().do_action(0):
        sys.exit(f"{name!r} can't be pressed")
    time.sleep(0.5)
    changed |= [r[:3] for r in read()] != [r[:3] for r in before]
if not changed:
    sys.exit("pressing the buttons changes nothing")
print("reader test: ok")
