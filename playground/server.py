#!/usr/bin/env python3
"""The playground's server: compiles a page that someone edits on the website.

    playground/prepare.sh && playground/server.py [--port 8130] [--at-once 1]
        [--origin https://prolaxu.github.io] [--behind-proxy]

POST /run      a .rui file; answers {"id": ...} or {"errors": [...]}
GET  /out/ID/page.js, /out/ID/page_bg.wasm
GET  /frame   what draws them, for the website to show in a frame
GET  /health

What visitors write is never run here: it is compiled to WebAssembly, which
their browser runs. The compiler works in a sandbox all the same (bwrap): it
has no network, sees only itself and that one page, and has a limit for time,
memory and the size of files.

It listens on this computer only. Put a web server with HTTPS in front of it,
and say --behind-proxy for it to count each visitor's runs.
"""

import argparse
import gzip
import hashlib
import json
import os
import re
import resource
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from collections import OrderedDict, defaultdict, deque
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

READY = Path(__file__).resolve().parent.parent / "target/playground"
MADE = READY / "made"
LONGEST = 64 * 1024  # of a page, in bytes
SECONDS = 20
MEMORY = 3 << 30
FILE = 64 << 20
LARGEST = 16 << 20  # finished; ruvi itself has 7 MB
WAITING = 8  # runs that wait for their turn
KEPT = 200  # finished pages
PER_MINUTE = 20  # runs of one visitor
FRAME = Path(__file__).resolve().with_name("frame.html")
# Nothing from anywhere, also if someone opens it outside of a frame.
LOCKED = (
    "sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' blob:; "
    "style-src 'unsafe-inline'; img-src blob: data:"
)
SERVED = {"page.js": "text/javascript", "page_bg.wasm": "application/wasm"}
ID = re.compile(r"[0-9a-f]{32}")


def limits():
    """In the new process, before it becomes the sandbox."""
    os.nice(10)
    resource.setrlimit(resource.RLIMIT_AS, (MEMORY, MEMORY))
    resource.setrlimit(resource.RLIMIT_CPU, (SECONDS * 2, SECONDS * 2))
    resource.setrlimit(resource.RLIMIT_FSIZE, (FILE, FILE))
    resource.setrlimit(resource.RLIMIT_NOFILE, (256, 256))
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))


def sandbox(work, rust):
    return [
        "bwrap", "--unshare-all", "--die-with-parent", "--new-session", "--cap-drop", "ALL",
        "--clearenv", "--setenv", "PATH", "/usr/bin", "--setenv", "HOME", "/work",
        "--ro-bind", "/usr", "/usr", "--symlink", "usr/lib", "/lib",
        "--symlink", "usr/lib64", "/lib64", "--symlink", "usr/bin", "/bin",
        "--proc", "/proc", "--dev", "/dev",
        "--ro-bind", rust, "/rust", "--ro-bind", str(READY / "tools"), "/tools",
        "--bind", str(work), "/work", "--chdir", "/work", "/tools/bin/run",
    ]  # fmt: skip


def said(file):
    """What a step printed, but not without end."""
    try:
        with open(file, "rb") as f:
            return f.read(1 << 20).decode(errors="replace")
    except OSError:
        return ""


def page_errors(text):
    """`app.rui:12:5: what is wrong`, as ruvi's own compiler says it."""
    m = re.match(r"(?:error: )?app\.rui:(\d+):(\d+): (?:error: )?(.*)", text, re.S)
    if m:
        return [{"line": int(m[1]), "col": int(m[2]), "message": m[3].strip()}]
    return [{"message": text.strip() or "the page can't be read"}]


def rust_errors(text):
    """The compiler's messages, at their lines of the page."""
    out = []
    for line in text.splitlines():
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("level") != "error" or d.get("message", "").startswith("aborting due to"):
            continue
        error = {"message": d["message"]}
        notes = [c["message"] for c in d.get("children", []) if c.get("message")]
        for span in d.get("spans", []):
            if not span.get("is_primary"):
                continue
            # Where a macro is used, for what it made.
            while not is_script(span) and (span.get("expansion") or {}).get("span"):
                span = span["expansion"]["span"]
            if span.get("label"):
                notes.insert(0, span["label"])
            if is_script(span):  # it has the lines of the page
                error |= {"line": span["line_start"], "col": span["column_start"]}
            break
        out.append(error | {"notes": notes[:4]})
    # What can't be shown in the page mostly follows from what can.
    out.sort(key=lambda e: "line" not in e)
    return out[:10] or [{"message": "the Rust of this page doesn't compile"}]


def is_script(span):
    return "/scripts/app.rui." in span.get("file_name", "")


class Busy(Exception):
    pass


class Runs:
    def __init__(self, at_once):
        self.turn = threading.Semaphore(at_once)
        self.lock = threading.Lock()
        self.waiting = 0
        self.kept = OrderedDict()  # id: errors, or None
        self.going = {}  # id: an event
        self.rust = (READY / "sysroot").read_text().strip()
        # Another ruvi is another page.
        self.stamp = str((READY / "tools").stat().st_mtime_ns).encode()
        shutil.rmtree(MADE, ignore_errors=True)
        MADE.mkdir(parents=True)

    def run(self, page):
        """The page's id, and its errors if it has any."""
        name = hashlib.sha256(self.stamp + page).hexdigest()[:32]
        while True:
            with self.lock:
                if name in self.kept:
                    self.kept.move_to_end(name)
                    return name, self.kept[name]
                other = self.going.get(name)
                if other is None:
                    if self.waiting >= WAITING:
                        raise Busy
                    self.waiting += 1
                    done = self.going[name] = threading.Event()
                    break
            other.wait(SECONDS * 4)
        try:
            with self.turn:
                errors, keep = self.compile(page, name)
            with self.lock:
                if keep:
                    self.kept[name] = errors
                while len(self.kept) > KEPT:
                    old, _ = self.kept.popitem(last=False)
                    shutil.rmtree(MADE / old, ignore_errors=True)
            return name, errors
        finally:
            with self.lock:
                self.waiting -= 1
                del self.going[name]
            done.set()

    def compile(self, page, name):
        """What is wrong, or None, and whether it always will be."""
        with tempfile.TemporaryDirectory(dir=READY, prefix="run-") as work:
            work = Path(work)
            (work / "app.rui").write_bytes(page)
            run = subprocess.Popen(
                sandbox(work, self.rust),
                stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                preexec_fn=limits,
                start_new_session=True,
            )
            try:
                code = run.wait(SECONDS)
            except subprocess.TimeoutExpired:
                os.killpg(run.pid, signal.SIGKILL)
                run.wait()
                return [{"message": f"it took longer than {SECONDS} seconds to compile"}], False
            if code == 10:
                return page_errors(said(work / "gen.txt")), True
            if code == 11:
                return rust_errors(said(work / "rustc.txt")), True
            if code != 0:
                print(f"run ended with {code}: {said(work / 'bindgen.txt')[:300]}", file=sys.stderr)
                return [{"message": "this page can't be compiled here"}], False
            if (work / "out/page_bg.wasm").lstat().st_size > LARGEST:
                return [{"message": "this page gets too large"}], True
            new = MADE / f"{name}.new"
            new.mkdir()
            for file in SERVED:
                # Not through a link, if it could be one.
                with open(os.open(work / "out" / file, os.O_RDONLY | os.O_NOFOLLOW), "rb") as f:
                    (new / file).write_bytes(gzip.compress(f.read(), 5))
            new.rename(MADE / name)
            return None, True


class Often:
    """Who ran how much in the last minute."""

    def __init__(self):
        self.lock = threading.Lock()
        self.runs = defaultdict(deque)

    def too(self, who):
        now = time.monotonic()
        with self.lock:
            if len(self.runs) > 10_000:
                old = [w for w, r in self.runs.items() if now - r[-1] > 60]
                for w in old:
                    del self.runs[w]
            runs = self.runs[who]
            while runs and now - runs[0] > 60:
                runs.popleft()
            if len(runs) >= PER_MINUTE:
                return True
            runs.append(now)
            return False


class Handler(BaseHTTPRequestHandler):
    server_version = "ruvi-playground"
    sys_version = ""
    timeout = 30  # for one that sends nothing

    def answer(self, status, body=b"", kind="application/json", **headers):
        if not isinstance(body, bytes):
            body = json.dumps(body).encode()
        self.send_response(status)
        origin = self.headers.get("Origin", "")
        if origin in self.server.origins:
            self.send_header("Access-Control-Allow-Origin", origin)
        self.send_header("Vary", "Origin")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        for k, v in headers.items():
            self.send_header(k.replace("_", "-"), v)
        self.end_headers()
        if self.command != "HEAD":
            self.wfile.write(body)

    def do_GET(self):
        if self.path == "/health":
            return self.answer(200, {"ok": True})
        if self.path.split("?")[0] == "/frame":
            return self.answer(
                200, FRAME.read_bytes(), "text/html; charset=utf-8", Content_Security_Policy=LOCKED
            )
        parts = self.path.split("/")
        if len(parts) == 4 and parts[1] == "out" and ID.fullmatch(parts[2]) and parts[3] in SERVED:
            try:
                body = (MADE / parts[2] / parts[3]).read_bytes()
            except OSError:
                return self.answer(404, {"error": "gone: run it again"})
            forever = "public, max-age=86400, immutable"
            return self.answer(
                200, body, SERVED[parts[3]], Content_Encoding="gzip", Cache_Control=forever
            )
        self.answer(404, {"error": "nothing is here"})

    do_HEAD = do_GET

    def do_POST(self):
        # Not from any page that someone has open.
        if self.headers.get("Origin", "") not in self.server.origins:
            return self.answer(403, {"error": "not from there"})
        if self.path != "/run":
            return self.answer(404, {"error": "nothing is here"})
        try:
            size = int(self.headers.get("Content-Length", ""))
        except ValueError:
            return self.answer(411, {"error": "how long is it?"})
        if not 0 < size <= LONGEST:
            self.close_connection = True
            return self.answer(413, {"error": f"a page can have {LONGEST // 1024} KB"})
        if self.server.often.too(self.who()):
            return self.answer(429, {"error": "that was a lot: wait a minute"})
        page = self.rfile.read(size)
        try:
            name, errors = self.server.runs.run(page)
        except Busy:
            return self.answer(503, {"error": "many people are running pages: try again soon"})
        self.answer(200, {"errors": errors} if errors else {"id": name})

    def who(self):
        # The proxy adds the address it saw at the end; the rest anyone can write.
        seen = self.headers.get("X-Forwarded-For", "").split(",")[-1].strip()
        return seen if self.server.behind_proxy and seen else self.client_address[0]

    def log_message(self, how, *args):
        # Without addresses: who visits is nobody's business.
        print(time.strftime("%H:%M:%S"), how % args, flush=True)


class Server(ThreadingHTTPServer):
    daemon_threads = True


def main():
    options = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    options.add_argument("--port", type=int, default=8130)
    options.add_argument("--at-once", type=int, default=max(1, (os.cpu_count() or 1) // 4))
    options.add_argument("--origin", action="append", default=[])
    options.add_argument("--behind-proxy", action="store_true")
    options = options.parse_args()
    if not (READY / "tools").is_dir():
        sys.exit("run playground/prepare.sh first")
    server = Server(("127.0.0.1", options.port), Handler)
    server.origins = set(options.origin or ["http://127.0.0.1:8000", "http://localhost:8000"])
    server.behind_proxy = options.behind_proxy
    server.runs = Runs(options.at_once)
    server.often = Often()
    print(f"http://127.0.0.1:{options.port}, for {', '.join(sorted(server.origins))}", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
