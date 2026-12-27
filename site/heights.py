#!/usr/bin/env python3
"""How tall each running example is on the website, in heights.json:

    "btn-basic": [226, 122, 226, 122]
        closed on a phone, closed on a page, and both while one uses it

An example that opens something, like a menu, starts as tall as what it shows
and grows when it is used. Measured by the tests of site/live, for all of them:

    for part in inputs buttons,data,display,card,theming \\
            feedback,helpers,grid,layout,lists,navigation,overlays; do
        RUVI_DEMOS=$part RUVI_HEIGHTS=/tmp/heights.txt cargo test -p ruvi-live
    done
    site/heights.py /tmp/heights.txt
"""

import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
# The space below what is lowest, as above what is highest.
SPACE = 24
# These fill what they get.
FILLS = r"<scroll|<layout|<page|<splitter|<fab|<parallax|<intersection|<infinite|<pull-|virtual|h-full|flex-1|sticky|max-h|absolute|max-height"
# What may show more than at first.
OPENS = (
    r"v-if|v-for|v-show|rules|counter|autogrow|error|<(autocomplete|select|date|time|color-picker|menu|context-menu|popover|"
    r"dialog|confirm|drawer|bottom-sheet|btn-dropdown|tooltip|notifications?|notify|popup-edit|expansion-item|"
    r"slide-transition|loading|tree|uploader|file|tab|step)"
)


def main():
    demos = {f.stem: f.read_text() for f in HERE.glob("live/demos/*/*.rui")}
    out = {}
    for line in Path(sys.argv[1]).read_text().splitlines():
        name, full, phone, page = line.split()
        full, phone, page = float(full), float(phone), float(page)
        source = demos[name]
        # Less where it is wide and fewer lines are needed.
        wide = full - max(0, phone - page)
        rest = [full, wide]
        if not re.search(FILLS, source):
            # Also when that is more than its window has: here nothing scrolls.
            rest = [phone + SPACE, page + SPACE]
        opens = re.search(OPENS, source) and full - rest[0] > SPACE
        used = [max(full, rest[0]), max(wide, rest[1])] if opens else rest
        out[name] = [round(h) for h in rest + used]
    if missing := sorted(set(demos) - set(out)):
        sys.exit(f"site/heights.py: not measured: {', '.join(missing)}")
    lines = ",\n".join(f'  "{n}": {json.dumps(h)}' for n, h in sorted(out.items()))
    (HERE / "heights.json").write_text(f"{{\n{lines}\n}}\n")


if __name__ == "__main__":
    main()
