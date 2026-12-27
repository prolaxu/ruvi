#!/usr/bin/env python3
"""Gives the site's own files an address that changes with what is in them.

    site/stamp.py target/site

Browsers keep files for a while. One that has an old `live.js` would run it
with the new pages, which then does strange things.
"""

import hashlib
import re
import sys
from pathlib import Path

OWN = re.compile(r'((?:href|src)="(?:[^":]*/)?(?:live\.js|docs\.js|playground\.js|demo\.css|live/[\w.-]+))"')


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    out = Path(sys.argv[1])
    files = [out / n for n in ("live.js", "docs.js", "demo.css", "playground.js")]
    files = [f for f in files if f.exists()]
    files += sorted((out / "live").iterdir())
    # One for all: `live.js` hands its own on to what it loads.
    stamp = hashlib.sha256(b"".join(f.read_bytes() for f in files)).hexdigest()[:10]
    for page in out.rglob("*.html"):
        text = page.read_text()
        new = OWN.sub(rf'\1?v={stamp}"', text)
        if new != text:
            page.write_text(new)


if __name__ == "__main__":
    main()
