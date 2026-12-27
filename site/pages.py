#!/usr/bin/env python3
"""Turns the pages of docs/ with examples into those of the website:

    [Example: Colors](../../site/live/demos/buttons/btn-colors.rui)
        the example, running, with its source
    [API: btn](../../crates/ruvi-build/kit/buttons/btn.rui)
        tables of the component's props, events and slots, from its file

    site/pages.py OUT_DIR FRONT_PAGE

Fails if a link leads nowhere, a prop has no `///` comment, or an example or a
component is on no page.
"""

import html
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PAGES = ROOT / "docs/components"
DEMOS = ROOT / "site/live/demos"
KIT = ROOT / "crates/ruvi-build/kit"
REPO = "https://github.com/prolaxu/ruvi/blob/main/"
TYPES = {"String": "text", "f32": "number", "bool": "yes or no", "ruvi::Color": "color"}
LINK = re.compile(r"^\[(Example|API): ([^\]]+)\]\(([^)]+\.rui)\)$", re.M)

seen = set()


def fail(what):
    sys.exit(f"site/pages.py: {what}")


def example(file, title):
    source = file.read_text()
    height = re.search(r'<template[^>]* height="(\d+)"', source)
    if not height:
        fail(f"{file}: its <template> needs a height")
    template = source[source.index("<template") :].strip()
    script = re.search(r"<rscript>\n(.*?)\n</rscript>", source, re.S)
    parts = [("Template", "html", template)]
    if script:
        parts.append(("Script", "rust,ignore", script[1]))
    code = "\n\n".join(
        f'<div class="demo-code" data-tab="{tab}">\n\n```{lang}\n{text}\n```\n\n</div>'
        for tab, lang, text in parts
    )
    path = file.relative_to(ROOT).as_posix()
    # The whole file, for the copy button: it runs as it is.
    return (
        f'<div class="demo" data-demo="{file.stem}" data-title="{html.escape(title)}" '
        f'data-source="{REPO}{path}">\n'
        f'<div class="demo-stage" style="height:{height[1]}px"></div>\n\n'
        f'<script type="text/plain" class="demo-file">{source}</script>\n\n{code}\n\n</div>'
    )


def fields(body, item):
    """(name, rest, attributes, comment) of each line of a struct or enum."""
    note, attrs = [], ""
    for line in body.split("\n"):
        line = line.strip()
        if line.startswith("///"):
            note.append(line[3:].strip())
        elif line.startswith("#["):
            attrs += line
        elif found := re.match(item, line):
            yield found[1], found[2], attrs, " ".join(note)
            note, attrs = [], ""
        elif line and not line.startswith("//"):
            fail(f"can't read this line of a component's props or events: {line}")


def table(names, rows):
    # A tag in a comment is text, unless it is in backticks, where it is already.
    plain = lambda c: re.sub(r"(`[^`]*`)|<", lambda m: m[1] or "&lt;", c)
    line = lambda cells: "| " + " | ".join(plain(c).replace("|", "\\|") for c in cells) + " |"
    return "\n".join([line(names), line(["---"] * len(names)), *map(line, rows)])


def has_prop(tag, prop):
    """Whether <tag> of the kit has the prop; else it is part of its state."""
    source = next(KIT.glob(f"*/{tag}.rui")).read_text()
    props = re.search(r"pub struct Props \{\n(.*?)\n\}", source, re.S)
    return bool(props and re.search(rf"^\s*pub (r#)?{prop}: ", props[1], re.M))


def api(file, name):
    source = file.read_text()
    # Not the notes at its top, nor the parts it is made of.
    source = re.sub(r"<!--.*?-->|<component name=.*?</component>", "", source, flags=re.S)
    template = source[source.index("<template") :]
    out = [f"### `<{name}>`"]
    # What `v-model` binds; a range has two.
    models = {"lo", "hi"} if name == "range" else {"model"}
    rows = []
    props = re.search(r"pub struct Props \{\n(.*?)\n\}", source, re.S)
    for prop, kind, attrs, note in fields(props[1] if props else "", r"pub (?:r#)?(\w+): (.+),"):
        around = re.search(r'from = "([^"]+)"', attrs)
        if around and all(t.startswith("ruvi-") or not has_prop(t, prop) for t in around[1].split()):
            continue  # only for what a part of the kit tells another
        if "each = " in attrs:
            continue  # it finds that out itself
        if not note:
            fail(f"{file}: say what `{prop}` does in a `///` comment")
        note = re.sub(r"`(\w+)_(\w+)`", r"`\1-\2`", note)
        default = re.search(r'default = ("[^"]*"|[^,)]+)', attrs)
        if around:
            tags = " or ".join(f"`<{t}>`" for t in around[1].split())
            note += f" If not given, that of the {tags} around it."
        default = default[1].strip('"') if default else None
        shown = prop.replace("_", "-")
        if prop in models:
            shown = "v-model" if prop == "model" else f"v-model:{prop}"
        if default is None and kind.startswith("Option<"):
            default = "none"
        elif default is None:
            default = "no" if kind == "bool" and prop not in models else "**needed**"
        elif default == "":
            default = "none"
        else:
            default = {"true": "yes", "false": "no"}.get(default, default)
            default = default if default in ("yes", "no") else f"`{default.lstrip('$')}`"
        rows.append([f"`{shown}`", TYPES.get(re.sub(r"^Option<(.+)>$", r"\1", kind), f"`{kind}`"), default, note])
    if rows:
        out.append(table(["Prop", "Type", "Default", "What it does"], rows))
    emits = re.search(r"pub enum Emits \{\n(.*?)\n\}", source, re.S)
    if emits:
        rows = []
        for event, value, _, note in fields(emits[1], r"(\w+)(\(.*\))?,"):
            if not note:
                fail(f"{file}: say when `{event}` is sent in a `///` comment")
            kebab = re.sub(r"(?<!^)([A-Z])", r"-\1", event).lower()
            rows.append([f"`@{kebab}`", note])
        out.append(table(["Event", "When"], rows))
    slots = re.findall(r'<slot(?: name="([\w-]+)")?', template)
    named = [f"`#{s}`" for s in dict.fromkeys(slots) if s]
    if "" in slots and named:
        out.append(f"What is inside it is its content; it also has the slots {', '.join(named)}.")
    elif "" in slots:
        out.append("What is inside it is its content.")
    elif named:
        out.append(f"Slots: {', '.join(named)}.")
    if len(out) == 1:
        out.append("It has no props.")
    return "\n\n".join(out)


def expand(page):
    def one(found):
        kind, name, target = found.groups()
        file = (page.parent / target).resolve()
        if not file.is_file():
            fail(f"{page}: there is no {target}")
        seen.add(file)
        return example(file, name) if kind == "Example" else api(file, name)

    text = LINK.sub(one, page.read_text())
    return text.replace("](../../", f"]({REPO}")


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    summary = (ROOT / "site/SUMMARY.md").read_text()
    for page in sorted(PAGES.glob("*.md")):
        if f"(components/{page.name})" not in summary:
            fail(f"site/SUMMARY.md doesn't have components/{page.name}")
        (out / page.name).write_text(expand(page))
    for page in [ROOT / "docs/start.md", ROOT / "docs/guide.md", ROOT / "docs/theming.md", ROOT / "docs/layout-grid.md", ROOT / "docs/helpers.md"]:
        (out.parent / page.name).write_text(expand_doc(page))
    front(Path(sys.argv[2]))
    for file in [*DEMOS.glob("*/*.rui"), *KIT.glob("*/*.rui")]:
        if file.resolve() not in seen:
            fail(f"{file.relative_to(ROOT)} is on no page of docs/")


def front(out):
    """The front page: `<!-- example buttons/btn-basic: Buttons -->` runs there."""

    def color(lang, text):
        text = html.escape(text, quote=False)
        if lang == "html":
            text = re.sub(r"(&lt;/?)([\w-]+)", r"\1<i>\2</i>", text)
            return re.sub(r"(\{\{.*?\}\})|((?:v-|@|:)[\w:.-]+)(?==)", r"<em>\g<0></em>", text)
        return re.sub(r"\b(pub|struct|impl|fn|let|mut|if|match|self|true|false)\b", r"<i>\1</i>", text)

    def one(found):
        shown = example(DEMOS / f"{found[1]}.rui", found[2])
        code = lambda c: f"<pre><code>{color(c[1].split(',')[0], c[2])}</code></pre>"
        return re.sub(r"\n```([\w,]+)\n(.*?)\n```\n", code, shown, flags=re.S)

    page = (ROOT / "site/index.html").read_text()
    page = re.sub(r"<!-- example (\S+): (.+?) -->", one, page)
    out.write_text(page)


def expand_doc(page):
    return expand(page).replace("](../", f"]({REPO}")


if __name__ == "__main__":
    main()
