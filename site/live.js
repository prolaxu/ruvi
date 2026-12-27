// Runs the examples of the page: each `[data-demo]` gets a canvas that ruvi,
// compiled to WebAssembly (live/), draws on. A page without one loads nothing.

const FONTS = ["Inter-Regular", "Inter-SemiBold", "Inter-Bold", "JetBrainsMono-Regular"];
// Browsers drop the oldest of more than 16 WebGL canvases. The ones farthest
// away stop before that, and start anew when they are seen again.
const MOST = 8;
// Lines of source to show at first; demo.css has the height.
const SHOWN = 14;

// With the same `?v=` as this file, see stamp.py.
const live = path => new URL(`live/${path}${new URL(import.meta.url).search}`, import.meta.url);

const isDark = () => document.documentElement.classList.contains("navy");

let loading, program;
function load() {
  return (loading ??= (async () => {
    const [ruvi, ...fonts] = await Promise.all([
      import(live("ruvi_live.js")).then(async m => {
        await m.default({ module_or_path: live("ruvi_live_bg.wasm") });
        return m;
      }),
      ...FONTS.map(async name => {
        const answer = await fetch(live(`${name}.ttf`));
        if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
        return new Uint8Array(await answer.arrayBuffer());
      }),
    ]);
    fonts.forEach(f => ruvi.add_font(f));
    ruvi.set_dark(isDark());
    program = ruvi;
    // The page's own switch.
    new MutationObserver(() => ruvi.set_dark(isDark())).observe(document.documentElement, {
      attributeFilter: ["class"],
    });
    return ruvi;
  })());
}

const hasWebGL = (() => {
  let known;
  return () => (known ??= !!document.createElement("canvas").getContext("webgl2"));
})();

class Demo {
  constructor(root) {
    this.root = root;
    this.stage = root.querySelector(".demo-stage");
    this.name = root.dataset.demo;
    this.stage.dataset.state = "waiting";
    // Before ruvi sees them.
    this.stage.addEventListener("keydown", e => this.key(e), true);
    this.stage.addEventListener("wheel", e => this.wheel(e), { capture: true, passive: true });
    // After it: an example with nothing to scroll leaves it to the page. One
    // that scrolled keeps it, also at its end, or the page would jump away.
    this.stage.addEventListener("wheel", e => {
      if (program?.wheel_used()) this.stage.dataset.scrolls = "";
      if ("scrolls" in this.stage.dataset || this.root.classList.contains("big")) e.preventDefault();
    }, { passive: false });
    // After ruvi saw it, it is not for the page: the docs turn the page on an
    // arrow and search on an S.
    this.stage.addEventListener("keydown", e => e.stopPropagation());
    // Room for what opens, once someone is about to open it. A finger may
    // only want to scroll past.
    const use = () => root.classList.add("used");
    this.stage.addEventListener("pointerdown", e => {
      if (e.pointerType === "mouse") use();
      this.stage.dataset.inside = "";
    });
    this.stage.addEventListener("pointerleave", () => {
      delete this.stage.dataset.inside;
      delete this.stage.dataset.scrolls;
    });
    this.stage.addEventListener("focusin", use);
    this.stage.addEventListener("click", use);
  }

  // The wheel scrolls the page, also over an example. Only one that was
  // clicked gets it, until the pointer leaves. Never both.
  wheel(e) {
    // Over all of the window there is no page to scroll.
    const inside = "inside" in this.stage.dataset || this.root.classList.contains("big");
    if (!inside || e.ctrlKey || e.metaKey) e.stopPropagation();
  }

  async start() {
    if (this.running || this.failed) return;
    this.running = true;
    this.stage.dataset.state = "loading";
    try {
      if (!hasWebGL()) throw new Error("this browser has no WebGL 2");
      const ruvi = await load();
      // Scrolled past while it loaded.
      if (!this.running) return;
      const canvas = document.createElement("canvas");
      canvas.setAttribute("role", "application");
      canvas.setAttribute(
        "aria-label",
        `${this.root.dataset.title ?? this.name}: a running example. Esc, then Tab, leaves it.`,
      );
      // Browsers take typing after a click for coming with the keyboard.
      canvas.addEventListener("pointerdown", () => (canvas.dataset.clicked = ""));
      canvas.addEventListener("blur", () => delete canvas.dataset.clicked);
      this.stage.replaceChildren(canvas);
      this.app = ruvi.open(this.name, canvas);
      this.stage.dataset.state = "running";
    } catch (e) {
      console.error(e);
      this.running = false;
      this.failed = true;
      this.stage.dataset.state = "failed";
      this.stage.textContent = `The example can't run here: ${e.message ?? e}`;
    }
  }

  stop() {
    if (!this.running) return;
    this.running = false;
    this.stage.dataset.state = "waiting";
    const canvas = this.stage.querySelector("canvas");
    this.app?.close();
    this.app = null;
    // Once ruvi let go of it.
    setTimeout(() => {
      canvas?.getContext("webgl2")?.getExtension("WEBGL_lose_context")?.loseContext();
      canvas?.remove();
    }, 100);
  }

  restart() {
    this.stop();
    setTimeout(() => this.start(), 150);
  }

  // What the page would do with a key too, like scroll, it does not do while
  // an example has it. The browser's own shortcuts still work.
  key(e) {
    if (e.key === "Tab" && this.leaving) {
      e.stopImmediatePropagation();
      return;
    }
    // The first one may be for a menu in the example.
    if (e.key === "Escape" && this.leaving && this.root.classList.contains("big")) {
      e.stopImmediatePropagation();
      this.small();
      return;
    }
    this.leaving = e.key === "Escape";
    const shortcut = (e.ctrlKey || e.metaKey) && !/^[acvxyz]$/i.test(e.key);
    if (!shortcut && !/^F\d+$/.test(e.key)) e.preventDefault();
  }

  distance() {
    const r = this.stage.getBoundingClientRect();
    return Math.abs((r.top + r.bottom) / 2 - innerHeight / 2);
  }
}

const demos = new Map();
const watch = new IntersectionObserver(
  seen => {
    for (const s of seen) if (s.isIntersecting) demos.get(s.target)?.start();
    const running = [...demos.values()].filter(d => d.running);
    running.sort((a, b) => a.distance() - b.distance());
    running.slice(MOST).forEach(d => d.stop());
  },
  { rootMargin: "240px" },
);

const button = (text, label, act) => {
  const b = document.createElement("button");
  b.type = "button";
  b.textContent = text;
  b.title = label;
  b.addEventListener("click", () => act(b));
  return b;
};

const icon = path =>
  `<svg viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${path}"/></svg>`;
const EXPAND = icon("M14 4h6v6M20 4l-7 7M10 20H4v-6M4 20l7-7");
const CLOSE = icon("M6 6l12 12M18 6L6 18");

/** The button that shows an example over all of the window, and there how wide
 *  it is. The example goes on as it is: its canvas stays where it was. */
function expand(root, demo) {
  const b = button("", "", () => (root.classList.contains("big") ? demo.small() : big()));
  b.className = "demo-expand";
  const say = (path, words) => {
    b.innerHTML = path;
    b.title = words;
    b.setAttribute("aria-label", words);
  };
  say(EXPAND, "Expand");
  const widths = document.createElement("div");
  widths.className = "demo-widths";
  widths.setAttribute("role", "group");
  widths.setAttribute("aria-label", "Width");
  const wide = to => {
    root.style.setProperty("--wide", to.dataset.wide);
    for (const w of widths.children) w.setAttribute("aria-pressed", w === to);
  };
  for (const [name, width] of [["Phone", "390px"], ["Tablet", "768px"], ["Full", "100%"]]) {
    const w = button(name, `As wide as ${name === "Full" ? "the window" : `a ${name.toLowerCase()}`}`, wide);
    w.dataset.wide = width;
    widths.append(w);
  }
  // Keeps its room in the page.
  const room = document.createElement("div");
  const escape = e => {
    // In the example, the first one is for what is open there.
    if (e.key !== "Escape" || demo.stage.contains(e.target)) return;
    e.stopPropagation();
    demo.small();
  };
  const big = () => {
    const margin = getComputedStyle(root).margin;
    room.style.cssText = `height:${root.offsetHeight}px;margin:${margin}`;
    root.before(room);
    root.classList.add("big");
    // Over everything, whatever is around it in the page.
    root.popover = "manual";
    root.showPopover();
    document.documentElement.classList.add("demo-open");
    document.addEventListener("keydown", escape, true);
    say(CLOSE, "Close (Esc)");
    wide(widths.lastElementChild);
    b.focus();
  };
  demo.small = () => {
    if (!root.classList.contains("big")) return;
    root.hidePopover();
    root.removeAttribute("popover");
    root.classList.remove("big");
    room.remove();
    document.documentElement.classList.remove("demo-open");
    document.removeEventListener("keydown", escape, true);
    say(EXPAND, "Expand");
    b.focus({ preventScroll: true });
  };
  return [widths, b];
}

// Only there if the site has a playground, see playground.py.
const playground = document.querySelector("meta[name=ruvi-playground]")?.content;

/** Opens the example in the playground, unless it needs pictures or such. */
function edit(root) {
  const file = root.querySelector(".demo-file")?.textContent ?? "";
  if (!playground || /src="(?!ruvi:)/.test(file)) return [];
  const a = document.createElement("a");
  a.href = `${playground}?example=${root.dataset.demo}`;
  a.textContent = "Edit";
  a.title = "Change it and run it, here in the browser";
  return [a];
}

/** The bar over the source: its tabs, and what one can do with it. */
function bar(root, demo) {
  const codes = [...root.querySelectorAll(".demo-code")];
  const large = expand(root, demo);
  if (!codes.length) {
    const top = document.createElement("div");
    top.className = "demo-bar alone";
    top.append(...edit(root), ...large);
    root.append(top);
    return;
  }
  const top = document.createElement("div");
  top.className = "demo-bar";
  const tabs = document.createElement("div");
  tabs.className = "demo-tabs";
  let more;
  const lines = c => c.querySelector("code").textContent.trimEnd().split("\n").length;
  const show = tab => {
    codes.forEach(c => (c.hidden = c.dataset.tab !== tab));
    for (const b of tabs.children) b.setAttribute("aria-pressed", b.textContent === tab);
    if (more) more.hidden = !codes.some(c => !c.hidden && lines(c) > SHOWN);
  };
  for (const name of new Set(codes.map(c => c.dataset.tab))) {
    tabs.append(button(name, `Show ${name}`, () => show(name)));
  }
  const file = root.querySelector(".demo-file");
  const copy = button("Copy file", "Copy the whole .rui file", async b => {
    await navigator.clipboard.writeText(file.textContent);
    b.textContent = "Copied";
    setTimeout(() => (b.textContent = "Copy file"), 1500);
  });
  const source = document.createElement("a");
  source.href = root.dataset.source;
  source.textContent = "GitHub";
  top.append(tabs, button("Restart", "Start the example again", () => demo.restart()), ...edit(root), copy, source, ...large);
  codes[0].before(top);
  // Of a whole file one wants to see all. Else long code would push the next example far away, and in a box of its own
  // it would catch the wheel.
  if (!root.classList.contains("whole") && codes.some(c => lines(c) > SHOWN)) {
    root.classList.add("cut");
    more = button("Show all of it", "Show all of the source", () => {
      const cut = root.classList.toggle("cut");
      more.textContent = cut ? "Show all of it" : "Show less";
      if (cut) top.scrollIntoView({ block: "nearest" });
    });
    more.className = "demo-more";
    root.append(more);
  }
  show(codes[0].dataset.tab);
}

for (const root of document.querySelectorAll("[data-demo]")) {
  const demo = new Demo(root);
  demos.set(root, demo);
  bar(root, demo);
  watch.observe(root);
}

// Further down than the first screen: have the program ready all the same, once
// the page is done, unless the visitor asked to save data.
if (demos.size && !navigator.connection?.saveData) {
  const idle = window.requestIdleCallback ?? (f => setTimeout(f, 500));
  addEventListener("load", () => idle(() => hasWebGL() && load().catch(() => {})));
}
