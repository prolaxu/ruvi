// Runs the examples of the page: each `[data-demo]` gets a canvas that ruvi,
// compiled to WebAssembly (live/), draws on. A page without one loads nothing.

const FONTS = ["Inter-Regular", "Inter-SemiBold", "Inter-Bold", "JetBrainsMono-Regular"];
// Browsers drop the oldest of more than 16 WebGL canvases. The ones farthest
// away stop before that, and start anew when they are seen again.
const MOST = 8;

const live = path => new URL(`live/${path}`, import.meta.url);

let loading;
function load() {
  return (loading ??= (async () => {
    const [ruvi, ...fonts] = await Promise.all([
      import(live("ruvi_live.js")).then(async m => (await m.default(), m)),
      ...FONTS.map(async name => {
        const answer = await fetch(live(`${name}.ttf`));
        if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
        return new Uint8Array(await answer.arrayBuffer());
      }),
    ]);
    fonts.forEach(f => ruvi.add_font(f));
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

/** The bar over the source: its tabs, and what one can do with it. */
function bar(root, demo) {
  const codes = [...root.querySelectorAll(".demo-code")];
  if (!codes.length) return;
  const top = document.createElement("div");
  top.className = "demo-bar";
  const tabs = document.createElement("div");
  tabs.className = "demo-tabs";
  const show = tab => {
    codes.forEach(c => (c.hidden = c.dataset.tab !== tab));
    for (const b of tabs.children) b.setAttribute("aria-pressed", b.textContent === tab);
  };
  codes.forEach(c => tabs.append(button(c.dataset.tab, `Show the ${c.dataset.tab.toLowerCase()}`, () => show(c.dataset.tab))));
  show(codes[0].dataset.tab);
  const file = root.querySelector(".demo-file");
  const copy = button("Copy file", "Copy the whole .rui file", async b => {
    await navigator.clipboard.writeText(file.textContent);
    b.textContent = "Copied";
    setTimeout(() => (b.textContent = "Copy file"), 1500);
  });
  const source = document.createElement("a");
  source.href = root.dataset.source;
  source.textContent = "GitHub";
  top.append(tabs, button("Restart", "Start the example again", () => demo.restart()), copy, source);
  codes[0].before(top);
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

// The name over the docs leads back to the front page.
const title = document.querySelector(".menu-title");
if (title) {
  const home = document.createElement("a");
  home.href = new URL(".", import.meta.url);
  home.textContent = title.textContent;
  title.replaceChildren(home);
}
