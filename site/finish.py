#!/usr/bin/env python3
"""Gives the pages mdBook made (0.5) the bar, the list of headings and the
links to the pages before and after that the website has.

    site/finish.py OUT_DIR/docs

Fails where a page doesn't look as expected, after an update of mdBook.
"""

import html
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LOGO = (
    '<svg viewBox="0 0 32 32" width="26" height="26" aria-hidden="true"><rect width="32" height="32" rx="9" fill="#0b1020"/>'
    '<rect x="8" y="8" width="16" height="6" rx="2" fill="#7c8cff"/><rect x="8" y="18" width="9" height="6" rx="2" fill="#ffcf4a"/></svg>'
)
LINKS = [("start.html", "Docs"), ("components.html", "Components"), ("showcase.html", "Showcase"), ("reference.html", "Reference")]


def pages():
    """What each page is called, in order: {"components/button.html": "Button"}"""
    summary = (ROOT / "site/SUMMARY.md").read_text()
    found = re.findall(r"^\s*- \[(.+?)\]\((.+?)\.md\)", summary, re.M)
    return {f"{path}.html": title for title, path in found}


def one(pattern, text, page):
    found = re.findall(pattern, text, re.S)
    if len(found) != 1:
        sys.exit(f"site/finish.py: {page}: {len(found)} times {pattern}, not once")
    return found[0]


def swap(pattern, new, text, page):
    one(f"(?:{pattern})", text, page)
    return re.sub(pattern, lambda _: new, text, flags=re.S)


def bar(text, here, up, page):
    """The bar at the top. mdBook's script looks for its own buttons in it."""
    menu = one(r'(<label id="mdbook-sidebar-toggle".*?</label>)', text, page)
    looks = one(r'(<button id="mdbook-theme-toggle".*?</ul>)', text, page)
    search = one(r'(<button id="mdbook-search-toggle".*?)</button>', text, page)
    code = one(r'(<a href="https://github.com/[^"]+" title="Git repository".*?</a>)', text, page)
    now = "components.html" if here.startswith("components/") else here
    now = now if now in dict(LINKS) else "start.html"
    links = "".join(
        f'<a href="{up}{to}"{" aria-current=true" if to == now else ""}>{name}</a>' for to, name in LINKS
    )
    return (
        f'<div class="left-buttons">{menu}<a class="home" href="{up}../">{LOGO}ruvi</a></div>'
        f'<nav class="places" aria-label="Main">{links}</nav>'
        f'<div class="right-buttons">{search}<span class="word">Search</span><kbd>/</kbd></button>'
        '<button id="look" class="icon-button" type="button" aria-label="Dark or light"></button>'
        f'{code}<div hidden>{looks}<span class="menu-title"></span></div></div>'
    )


def headings(main):
    """`On this page`, for a page with some."""
    found = re.findall(r'<h([23]) id="([^"]+)"><a class="header"[^>]*>(.*?)</a></h\1>', main, re.S)
    # Every section of a long page, or else its parts too.
    if len(found) > 24:
        found = [f for f in found if f[0] == "2"]
    if len(found) < 2:
        return ""
    items = "".join(f'<li class="h{n}"><a href="#{to}">{re.sub("<[^>]+>", "", name)}</a></li>' for n, to, name in found)
    return f'<aside class="here"><nav aria-label="On this page"><p>On this page</p><ul>{items}</ul></nav></aside>'


def around(here, up, names):
    order = list(names)
    at = order.index(here)
    out = ""
    for way, word, n in [("previous", "Previous", at - 1), ("next", "Next", at + 1)]:
        if 0 <= n < len(order):
            rel = "prev" if way == "previous" else "next"
            out += (
                f'<a rel="{rel}" class="nav-chapters {way}" href="{up}{order[n]}">'
                f"<small>{word}</small>{html.escape(names[order[n]])}</a>"
            )
    return f'<nav class="around" aria-label="Pages before and after">{out}</nav>'


def finish(page, here, names):
    text = page.read_text()
    up = "../" * here.count("/")
    menu = r'(?<=<div id="mdbook-menu-bar" class="menu-bar sticky">).*?(?=</div>\s*<div id="mdbook-search-wrapper")'
    text = swap(menu, bar(text, here, up, here), text, here)
    text = swap(r'<nav class="nav-wide-wrapper".*?</nav>', "", text, here)
    links = around(here, up, names) if here in names else ""
    text = swap(r'<nav class="nav-wrapper".*?</nav>', "", text, here)
    main = one(r"<main>(.*?)</main>", text, here)
    text = swap(r"</main>", f"{links}</main>{headings(main)}", text, here)
    find = (
        '<div class="find"><input type="search" id="find" placeholder="Find a page" '
        'aria-label="Find a page" autocomplete="off" spellcheck="false"></div>'
    )
    text = swap(r"(?=<mdbook-sidebar-scrollbox)", find, text, here)
    text = text.replace('placeholder="Search this book ..."', 'placeholder="Search the docs"')
    # What a search engine shows of the page: how it starts.
    if first := re.search(r"<p>(.*?)</p>", main, re.S):
        words = " ".join(re.sub("<[^>]+>", "", first[1]).split())
        text = text.replace('<meta name="description" content="">', f'<meta name="description" content="{words[:200]}">'.replace("\n", " "), 1)
    page.write_text(text)


def main():
    out = Path(sys.argv[1])
    names = pages()
    for page in sorted(out.rglob("*.html")):
        here = page.relative_to(out).as_posix()
        # The start again, and parts that mdBook puts into others.
        if here in ("toc.html", "404.html"):
            continue
        finish(page, "start.html" if here == "index.html" else here, names)


if __name__ == "__main__":
    main()
