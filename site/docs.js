// What the pages of the docs do besides mdBook's own script.

// Dark or light, for the front page and the examples too.
const look = document.getElementById("look");
const icons = {
  sun: '<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="12" cy="12" r="4"/><path d="M12 3v1.5M12 19.5V21M3 12h1.5M19.5 12H21M5.6 5.6l1.1 1.1M17.3 17.3l1.1 1.1M18.4 5.6l-1.1 1.1M6.7 17.3l-1.1 1.1"/></svg>',
  moon: '<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" aria-hidden="true"><path d="M20 14.2A8 8 0 0 1 9.8 4a8 8 0 1 0 10.2 10.2Z"/></svg>',
};
const root = document.documentElement;
const isDark = () => root.classList.contains("navy");
const show = () => {
  look.innerHTML = isDark() ? icons.sun : icons.moon;
  look.title = isDark() ? "Light" : "Dark";
};
look?.addEventListener("click", () => {
  // In the docs, mdBook also changes the colors of the code.
  const own = document.getElementById(isDark() ? "mdbook-theme-light" : "mdbook-theme-navy");
  if (own) own.click();
  else {
    const to = isDark() ? "light" : "navy";
    root.classList.replace(isDark() ? "navy" : "light", to);
    try { localStorage.setItem("mdbook-theme", to); } catch {}
  }
  show();
});
if (look) show();

/** Shows of `items` what has the words, and `heads` only over some. */
function filter(field, items, heads) {
  field.addEventListener("input", () => {
    const words = field.value.toLowerCase().split(/\s+/).filter(Boolean);
    for (const i of items) i.hidden = !words.every(w => i.textContent.toLowerCase().includes(w));
    heads();
  });
  // Not the shortcuts of the page.
  field.addEventListener("keydown", e => {
    e.stopPropagation();
    if (e.key === "Enter") items.find(i => !i.hidden)?.querySelector("a")?.click();
    if (e.key === "Escape" && field.value) {
      e.preventDefault();
      field.value = "";
      field.dispatchEvent(new Event("input"));
    }
  });
}

// The list of pages.
const find = document.getElementById("find");
const pages = [...document.querySelectorAll("#mdbook-sidebar .chapter > li")];
if (find) {
  filter(find, pages.filter(p => !p.classList.contains("part-title")), () => {
    let head = null;
    for (const p of pages) {
      if (p.classList.contains("part-title")) (head = p).hidden = true;
      else if (!p.hidden && head) head.hidden = false;
    }
  });
}

// All components at a glance.
const cards = [...document.querySelectorAll(".catalog li")];
if (cards.length) {
  const box = document.createElement("div");
  box.className = "find-card";
  box.innerHTML = `<input type="search" placeholder="Find one of ${cards.length} components" aria-label="Find a component" autocomplete="off" spellcheck="false"><p role="status" hidden>No component has that name.</p>`;
  const lists = [...document.querySelectorAll(".catalog")];
  lists[0].previousElementSibling.before(box);
  filter(box.querySelector("input"), cards, () => {
    for (const l of lists) l.hidden = l.previousElementSibling.hidden = [...l.querySelectorAll("li")].every(c => c.hidden);
    box.querySelector("p").hidden = cards.some(c => !c.hidden);
  });
}

// Where on the page one is.
const links = new Map([...document.querySelectorAll(".here a")].map(a => [a.hash.slice(1), a]));
const marks = [...links.keys()].map(id => document.getElementById(id)).filter(Boolean);
if (marks.length) {
  let last;
  const mark = () => {
    // The last heading above a third of the window; at its end, the last one.
    const end = innerHeight + scrollY >= root.scrollHeight - 4;
    const now = end ? marks.at(-1) : (marks.filter(m => m.getBoundingClientRect().top < innerHeight / 3).at(-1) ?? marks[0]);
    if (now === last) return;
    if (last) links.get(last.id).removeAttribute("aria-current");
    const a = links.get(now.id);
    a.setAttribute("aria-current", "true");
    last = now;
    const list = a.closest("nav");
    const [r, l] = [a.getBoundingClientRect(), list.getBoundingClientRect()];
    if (r.top < l.top || r.bottom > l.bottom) list.scrollTop += r.top - l.top - l.height / 2;
  };
  let asked = false;
  addEventListener("scroll", () => {
    if (asked) return;
    asked = true;
    requestAnimationFrame(() => { asked = false; mark(); });
  }, { passive: true });
  mark();
}

// mdBook opens the search on an S too, which is just a letter to whoever types.
// The slash stays.
addEventListener("keydown", e => {
  const field = e.target.closest?.("input, textarea, select, .demo-stage");
  if (!field && e.key.toLowerCase() === "s" && !e.ctrlKey && !e.metaKey && !e.altKey) e.stopImmediatePropagation();
}, true);
