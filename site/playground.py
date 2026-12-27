#!/usr/bin/env python3
"""Adds the playground to the website, for a server that runs pages.

    site/playground.py target/site https://play.example.org

The server is playground/server.py.
"""

import html
import re
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEMOS = HERE / "live/demos"
# The ones to start from, by folder; the rest are there for the docs' links.
FIRST = {"tutorial": "Build your first app", "showcase": "Whole screens"}
BASIC = re.compile(r"-basic$")


def alone(page):
    """It needs no file but itself."""
    return not re.search(r'src="(?!ruvi:)[^"]*"', page.read_text())


def title(name):
    step = re.match(r"tutorial-(\d)-(.*)", name)
    if step:
        return f"Step {step[1]}: {step[2]}"
    name = BASIC.sub("", name.removeprefix("showcase-"))
    return html.escape(name.replace("-", " ").capitalize())


def link(page, up):
    """The page's menu, and its examples, lead to the playground."""
    text = page.read_text()
    if "ruvi-playground" in text:
        return
    to = f"{up}playground.html"
    text = text.replace("</head>", f'<meta name="ruvi-playground" content="{to}">\n</head>', 1)
    menu = re.compile(r'(<a [^>]*showcase\.html"[^>]*>Showcase</a>)')
    page.write_text(menu.sub(rf'\1<a href="{to}">Playground</a>', text, count=1))


def main():
    if len(sys.argv) != 3 or not re.fullmatch(r"https?://[\w.:-]+(/[\w./-]*)?", sys.argv[2]):
        sys.exit(__doc__)
    out, server = Path(sys.argv[1]), sys.argv[2].rstrip("/")
    (out / "examples").mkdir(exist_ok=True)
    pages = [p for p in sorted(DEMOS.glob("*/*.rui")) if alone(p)]
    for p in pages:
        shutil.copy(p, out / "examples")
    groups = {k: [] for k in FIRST}
    for p in pages:
        folder = p.parent.name
        if folder in FIRST or BASIC.search(p.stem):
            groups.setdefault(folder, []).append(p.stem)
    options = ""
    for folder, names in groups.items():
        options += f'    <optgroup label="{FIRST.get(folder, folder.capitalize())}">\n'
        for n in names:
            options += f'      <option value="{n}">{title(n)}</option>\n'
        options += "    </optgroup>\n"
    for p in [out / "index.html", *(out / "docs").rglob("*.html")]:
        link(p, "../" * (len(p.relative_to(out).parts) - 1))
    page = (HERE / "playground.html").read_text()
    page = page.replace("{{server}}", html.escape(server)).replace("{{examples}}", options)
    (out / "playground.html").write_text(page)
    shutil.copy(HERE / "playground.js", out)


if __name__ == "__main__":
    main()
