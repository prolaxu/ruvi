// The playground: sends the page in the editor to playground/server.py, which
// compiles it, and runs the answer in a frame of its own.
//
// What runs there can be anybody's: a link has the code in it. So the frame is
// another origin with no network, and gets all it needs as a message. It comes
// from the server, for the browser to run it in a process of its own: an endless
// loop in it doesn't stop this page.

const $ = id => document.getElementById(id);
const server = document.querySelector("meta[name=playground]").content;
const here = new URL(import.meta.url);
const text = $("text"), paint = $("paint"), say = $("say"), list = $("errors");
const FONTS = ["Inter-Regular", "Inter-SemiBold", "Inter-Bold", "JetBrainsMono-Regular"];
const FIRST = "tutorial-4-app";
const isDark = () => document.documentElement.classList.contains("navy");
const saved = {
  get: () => { try { return JSON.parse(localStorage.getItem("ruvi-playground")); } catch { return null; } },
  set: v => { try { localStorage.setItem("ruvi-playground", JSON.stringify(v)); } catch { /* private window */ } },
};

// ---- the editor: a textarea without color over the same text with it ----

const TOKENS = /(<!--[\s\S]*?(?:-->|$)|\/\/[^\n]*)|("[^"\n]*")|((?<![\w:&])<\/?[a-z][\w:-]*|\/>)|\b(pub|fn|let|mut|impl|struct|enum|use|if|else|match|for|in|while|loop|return|self|Self|const|static|true|false|as|move|where|trait|type|mod)\b|(#\[[^\]\n]*\])/g;
const KINDS = ["quiet", "value", "tag", "word", "quiet"];
let wrong = new Set();

function draw() {
  const out = document.createDocumentFragment();
  let line = document.createElement("span"), number = 1;
  const start = () => {
    line = document.createElement("span");
    line.className = wrong.has(number) ? "line wrong" : "line";
    out.append(line);
  };
  const add = (piece, kind) => piece.split("\n").forEach((part, i) => {
    if (i) { line.append("\n"); number++; start(); }
    if (!part) return;
    if (!kind) return line.append(part);
    const s = document.createElement("span");
    s.className = kind;
    s.textContent = part;
    line.append(s);
  });
  start();
  let at = 0;
  for (const m of text.value.matchAll(TOKENS)) {
    add(text.value.slice(at, m.index));
    add(m[0], KINDS[m.slice(1).findIndex(g => g !== undefined)]);
    at = m.index + m[0].length;
  }
  add(text.value.slice(at));
  paint.replaceChildren(out);
  // As tall and wide as its text: the box around both scrolls.
  text.style.height = `${paint.offsetHeight}px`;
  text.style.width = `${paint.scrollWidth}px`;
}

const insert = s => document.execCommand("insertText", false, s); // it can be undone

let leaving = false;
text.addEventListener("keydown", e => {
  if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) { e.preventDefault(); return run(); }
  // Tab is for the code; after Escape it goes on to the next button.
  if (e.key === "Escape") { leaving = true; return; }
  if (e.key === "Tab" && !leaving) {
    const from = text.value.lastIndexOf("\n", text.selectionStart - 1) + 1;
    if (!e.shiftKey) { e.preventDefault(); insert("    "); }
    else if (text.value.startsWith("    ", from)) {
      e.preventDefault();
      const at = Math.max(from, text.selectionStart - 4);
      text.setSelectionRange(from, from + 4);
      document.execCommand("delete");
      text.setSelectionRange(at, at);
    } else e.preventDefault();
  } else if (e.key === "Enter") {
    const from = text.value.lastIndexOf("\n", text.selectionStart - 1) + 1;
    const indent = text.value.slice(from, text.selectionStart).match(/^ */)[0];
    e.preventDefault();
    insert("\n" + indent);
  }
  if (e.key !== "Shift") leaving = false;
});

let name = FIRST, later;
text.addEventListener("input", () => {
  wrong.clear();
  draw();
  clearTimeout(later);
  later = setTimeout(() => saved.set({ name, code: text.value }), 400);
});

function goTo(line, col) {
  const lines = text.value.split("\n");
  const at = lines.slice(0, line - 1).reduce((n, l) => n + l.length + 1, 0) + Math.max(0, col - 1);
  text.focus({ preventScroll: true });
  text.setSelectionRange(at, at);
  paint.children[line - 1]?.scrollIntoView({ block: "center" });
  $("editor").scrollLeft = 0;
}

function set(code) {
  text.value = code;
  wrong.clear();
  draw();
  $("editor").scrollTo(0, 0);
}

// ---- running ----

function tell(message, kind = "") {
  say.textContent = message;
  say.dataset.kind = kind;
}

function show(errors) {
  wrong = new Set(errors.map(e => e.line).filter(Boolean));
  draw();
  list.replaceChildren(...errors.map(e => {
    const li = document.createElement("li");
    const head = document.createElement(e.line ? "button" : "span");
    head.textContent = e.line ? `Line ${e.line}: ${e.message}` : e.message;
    if (e.line) { head.type = "button"; head.onclick = () => goTo(e.line, e.col ?? 1); }
    li.append(head);
    for (const n of e.notes ?? []) {
      const p = document.createElement("p");
      p.textContent = n;
      li.append(p);
    }
    return li;
  }));
}

const bytes = async address => {
  const answer = await fetch(address);
  if (!answer.ok) throw new Error(`${address}: ${answer.status}`);
  return answer.arrayBuffer();
};
let fonts;
const getFonts = () => (fonts ??= Promise.all(FONTS.map(f => bytes(new URL(`live/${f}.ttf${here.search}`, here)))));

let ready, answers, frame, going = 0;

// Nothing of the last run stays. One that hangs in a loop can't make room by
// itself: it has to be gone before the next, or both share its process.
async function newFrame() {
  if (frame) {
    const well = await Promise.race([
      new Promise(r => { answers = () => r(true); frame.contentWindow.postMessage({ ping: 1 }, "*"); }),
      new Promise(r => setTimeout(r, 400, false)),
    ]);
    frame.remove();
    if (!well) await new Promise(r => setTimeout(r, 1500));
  }
  frame = document.createElement("iframe");
  frame.title = "Your page, running";
  frame.setAttribute("sandbox", "allow-scripts");
  const open = new Promise((r, no) => { ready = r; setTimeout(no, 15000, new Error("the frame doesn't open")); });
  frame.src = `${server}/frame`;
  $("side").append(frame);
  await open;
}

addEventListener("message", e => {
  if (e.source !== frame?.contentWindow) return;
  if (e.data.kind === "pong") answers?.();
  if (e.data.kind === "ready") ready?.();
  if (e.data.kind === "running") tell("Running", "good");
  if (e.data.kind === "crash") {
    // The first says why; what comes after it is only that it stopped.
    if (say.textContent === "It crashed") return;
    tell("It crashed", "bad");
    const what = String(e.data.what);
    const at = what.match(/panicked at \S*\/scripts\/app\.rui\.\d+\.rs:(\d+):(\d+):\n([^]*)/);
    show([at ? { line: +at[1], col: +at[2], message: at[3].trim() } : { message: what }]);
  }
});

async function run() {
  const mine = ++going;
  $("run").disabled = true;
  tell("Compiling …", "busy");
  try {
    getFonts();
    const answer = await fetch(`${server}/run`, { method: "POST", body: text.value });
    const said = await answer.json();
    if (mine !== going) return;
    if (said.error) return tell(said.error[0].toUpperCase() + said.error.slice(1), "bad");
    if (said.errors) {
      show(said.errors);
      return tell(said.errors.length === 1 ? "1 mistake" : `${said.errors.length} mistakes`, "bad");
    }
    show([]);
    tell("Loading …", "busy");
    const [script, program, faces] = await Promise.all([
      bytes(`${server}/out/${said.id}/page.js`),
      bytes(`${server}/out/${said.id}/page_bg.wasm`),
      getFonts(),
    ]);
    await newFrame();
    if (mine !== going) return;
    frame.contentWindow.postMessage({ script, program, fonts: faces, dark: isDark() }, "*", [program]);
  } catch (e) {
    console.error(e);
    fonts = undefined;
    tell("The playground can't be reached right now", "bad");
  } finally {
    if (mine === going) $("run").disabled = false;
  }
}

// ---- the bar ----

async function example(which) {
  if (!/^[\w-]+$/.test(which)) throw new Error("no such example");
  const code = new TextDecoder().decode(await bytes(new URL(`examples/${which}.rui`, here)));
  name = which;
  // One from the docs may not be in the list.
  if (![...$("which").options].some(o => o.value === which)) {
    $("which").prepend(new Option(which.replace(/-/g, " "), which));
  }
  $("which").value = which;
  set(code);
}

// The code itself is in the link: no server has to keep it.
const pipe = async (data, through) => new Uint8Array(await new Response(new Blob([data]).stream().pipeThrough(through)).arrayBuffer());
async function pack(code) {
  const small = await pipe(code, new CompressionStream("deflate-raw"));
  return btoa(Array.from(small, b => String.fromCharCode(b)).join("")).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
}
async function unpack(link) {
  const small = Uint8Array.from(atob(link.replace(/-/g, "+").replace(/_/g, "/")), c => c.charCodeAt(0));
  return new TextDecoder().decode(await pipe(small, new DecompressionStream("deflate-raw")));
}

$("run").onclick = run;
$("which").onchange = async () => {
  history.replaceState(null, "", location.pathname);
  await example($("which").value);
  saved.set(null);
  run();
};
$("reset").onclick = async () => { await example(name); saved.set(null); run(); };
$("share").onclick = async () => {
  history.replaceState(null, "", `${location.pathname}#code=${await pack(text.value)}`);
  try { await navigator.clipboard.writeText(location.href); tell("Link copied", "good"); }
  catch { tell("The link is in the address bar"); }
};
new MutationObserver(() => frame?.contentWindow.postMessage({ dark: isDark() }, "*"))
  .observe(document.documentElement, { attributeFilter: ["class"] });

async function begin() {
  const link = location.hash.match(/^#code=([\w-]+)$/);
  const asked = new URLSearchParams(location.search).get("example");
  const last = saved.get();
  try {
    // Somebody else's code waits for a click.
    if (link) { set(await unpack(link[1])); return tell("Press Run to start this shared page"); }
    if (asked) await example(asked);
    else if (last?.code) { await example(last.name).catch(() => example(FIRST)); set(last.code); }
    else await example(FIRST);
  } catch (e) {
    console.error(e);
    await example(FIRST);
  }
  run();
}
begin();
