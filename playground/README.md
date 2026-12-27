# The playground

A page of the website where people change a ruvi page and run it. GitHub Pages
can't compile Rust, so it needs a server of its own. The website has no
playground until it is built with the server's address.

- `server.py` takes a page, compiles it to WebAssembly in a sandbox, and hands
  out the result. What visitors write runs in their browser, never on the server.
- `prepare.sh` compiles ruvi once, for a run to take only some seconds.
- `site/playground.html`, `.js` and `.py` are the page itself.

## On your computer

You need Linux, Python 3, `bwrap` (the package `bubblewrap`), Rust with the
target `wasm32-unknown-unknown`, and `wasm-bindgen` in the version of
`Cargo.lock`.

```sh
playground/prepare.sh
playground/server.py --origin http://127.0.0.1:8000 &
RUVI_PLAYGROUND=http://localhost:8130 site/build.sh pages
python3 -m http.server 8000 --bind 127.0.0.1 -d target/site
```

Open <http://127.0.0.1:8000/playground.html>. The server is `localhost` and the
website `127.0.0.1` on purpose: for a browser these are two sites, and it runs
the visitor's page in another process, as it does online.

## On a server

A run takes 2 to 3 seconds of one core and up to 400 MB of memory. Rust and what
`prepare.sh` makes take about 3 GB of disk; finished pages add up to some more.

1. Make a user that owns nothing else, and run `prepare.sh` as that user.
   Run it again, and restart the server, for each new version of ruvi.
2. Let systemd run it, with a limit for all runs together:

   ```ini
   [Service]
   User=playground
   ExecStart=/srv/ruvi/playground/server.py --behind-proxy --at-once 2 --origin https://prolaxu.github.io
   MemoryMax=3G
   MemorySwapMax=0
   TasksMax=200
   ProtectHome=yes
   PrivateTmp=yes
   Restart=always
   ```

   With `ProtectHome`, Rust has to be somewhere else than in a home folder:
   set `RUSTUP_HOME` and `CARGO_HOME` for `prepare.sh`.
3. Put a web server with HTTPS in front of it, on a domain that has nothing
   else: no logins and no cookies. It must add the visitor's address to
   `X-Forwarded-For`, and should refuse bodies over 64 KB.
4. Build the website with `RUVI_PLAYGROUND=https://that.domain site/build.sh`.

## What keeps it safe

- The compiler runs in `bwrap`: no network, no files but Rust, ruvi, the
  system's programs in `/usr` and the one page, and no other processes to see.
  It stops after 20 seconds.
- A visitor can run 20 pages in a minute, a page has at most 64 KB, and at most
  8 wait. The oldest finished pages go when there are 200.
- Only the website can ask for a run from a browser.
- The result runs in a frame with an origin of its own and no network. It can't
  reach the website, its storage, or the address bar.
- The code of a shared link is in the link itself. It starts on a click only.

`python3 playground/test.py` tests all of the server.
