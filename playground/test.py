#!/usr/bin/env python3
"""Tests of the playground's server. The ones that compile need what
prepare.sh makes, and are left out without it.

    python3 playground/test.py
"""

import http.client
import json
import threading
import unittest
from pathlib import Path

import server

HERE = Path(__file__).resolve().parent
SITE = "http://site.test"
READY = (server.READY / "tools").is_dir()


def page(body="", use=""):
    return (
        '<import src="ruvi:kit" />\n<rscript>\n#[derive(ruvi::Store)]\n'
        f"pub struct Page {{ pub n: i32 }}\n{body}\n</rscript>\n"
        f"<template><text>{{{{ page.n }}}}</text>{use}</template>\n"
    )


class Messages(unittest.TestCase):
    def test_a_mistake_in_the_page_has_its_line(self):
        found = server.page_errors("app.rui:73:25: unknown element <btnn>\n")
        self.assertEqual(found, [{"line": 73, "col": 25, "message": "unknown element <btnn>"}])
        self.assertEqual(server.page_errors("what?"), [{"message": "what?"}])
        self.assertTrue(server.page_errors("")[0]["message"])

    def test_a_mistake_in_what_a_macro_made_is_where_the_macro_is(self):
        made = {"file_name": "<macro>", "is_primary": True, "line_start": 1, "column_start": 1}
        used = {"file_name": "/work/gen/ruvi/scripts/app.rui.0.rs", "line_start": 4, "column_start": 9}
        said = {"level": "error", "message": "no", "spans": [made | {"expansion": {"span": used}}]}
        end = {"level": "error", "message": "aborting due to 1 previous error", "spans": []}
        text = f"not json\n{json.dumps(said)}\n{json.dumps(end)}\n"
        self.assertEqual(server.rust_errors(text), [{"message": "no", "notes": [], "line": 4, "col": 9}])
        self.assertEqual(len(server.rust_errors("")), 1)

    def test_a_visitor_can_run_only_so_much(self):
        often = server.Often()
        self.assertFalse(any(often.too("a") for _ in range(server.PER_MINUTE)))
        self.assertTrue(often.too("a"))
        self.assertFalse(often.too("b"))


@unittest.skipUnless(READY, "playground/prepare.sh has not run")
class Pages(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        server.MADE = server.READY / "made-test"
        cls.server = server.Server(("127.0.0.1", 0), server.Handler)
        cls.server.origins, cls.server.behind_proxy = {SITE}, True
        cls.server.runs, cls.server.often = server.Runs(2), server.Often()
        cls.server.RequestHandlerClass.log_message = lambda *_: None
        threading.Thread(target=cls.server.serve_forever, daemon=True).start()

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()
        cls.server.server_close()
        server.shutil.rmtree(server.MADE)

    def ask(self, how, path, body=None, origin=SITE):
        c = http.client.HTTPConnection("127.0.0.1", self.server.server_port, timeout=90)
        # Each test is another visitor.
        c.request(how, path, body, {"Origin": origin, "X-Forwarded-For": f"9.9.9.9, {self.id()}"})
        r = c.getresponse()
        return r, r.read()

    def run_page(self, text):
        r, body = self.ask("POST", "/run", text if isinstance(text, bytes) else text.encode())
        self.assertEqual(r.status, 200, body)
        return json.loads(body)

    def wrong(self, text):
        return self.run_page(text)["errors"][0]

    def test_a_page_becomes_a_program(self):
        name = self.run_page((HERE / "page/ui/app.rui").read_text())["id"]
        r, body = self.ask("GET", f"/out/{name}/page_bg.wasm")
        self.assertEqual((r.status, r.headers["Content-Type"]), (200, "application/wasm"))
        self.assertEqual(server.gzip.decompress(body)[:4], b"\0asm")
        self.assertEqual(self.ask("GET", f"/out/{name}/page.js")[0].status, 200)

    def test_mistakes_have_the_lines_of_the_page(self):
        self.assertEqual(self.wrong(page(use="<btnn />"))["line"], 7)
        self.assertEqual(self.wrong(page('impl Page { fn go(&mut self) { self.n = ""; } }'))["line"], 5)

    def test_the_compiler_sees_no_file_of_this_computer(self):
        for file in ("/etc/passwd", str(HERE / "server.py"), "/proc/1/environ"):
            said = self.wrong(page(f'const S: &str = include_str!("{file}"); const _: () = assert!(S.len() == 0);'))
            self.assertRegex(said["message"], "No such file|Permission|assertion failed")
            if "assertion" in said["message"]:  # its own first process
                self.assertTrue(file.startswith("/proc"))

    def test_what_never_ends_is_stopped(self):
        self.assertTrue(self.wrong(page("macro_rules! b { ($($t:tt)*) => { b!{$($t)* $($t)* x} } }\nb!{x x}")))
        self.assertTrue(self.wrong(page("const N: u32 = { let mut i = 0u32; while i < 9 { i = i / 2; } i };")))

    def test_only_the_website_can_run_pages(self):
        self.assertEqual(self.ask("POST", "/run", page(), "https://other.test")[0].status, 403)
        r, _ = self.ask("GET", "/health", origin="https://other.test")
        self.assertIsNone(r.headers["Access-Control-Allow-Origin"])

    def test_what_is_no_page_is_refused(self):
        self.assertEqual(self.ask("POST", "/run", "x" * (server.LONGEST + 1))[0].status, 413)
        self.assertEqual(self.ask("POST", "/run", "")[0].status, 413)
        self.assertTrue(self.wrong(bytes(range(256))))

    def test_nothing_but_finished_pages_can_be_read(self):
        for path in ("/", "/out/../server.py", "/out/" + "0" * 32 + "/page.js", "/out/x/page.js", "//etc/passwd"):
            self.assertEqual(self.ask("GET", path)[0].status, 404, path)

    def test_the_frame_is_locked_also_when_it_is_opened_alone(self):
        rules = self.ask("GET", "/frame")[0].headers["Content-Security-Policy"]
        self.assertTrue(rules.startswith("sandbox allow-scripts; default-src 'none';"))
        self.assertNotIn("same-origin", rules)


if __name__ == "__main__":
    unittest.main()
