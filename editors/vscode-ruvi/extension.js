// ruvi language support: diagnostics (via ruvi check), completion, hover,
// go to definition, color swatches and an outline for .rui files.
'use strict';

const vscode = require('vscode');
const cp = require('child_process');
const fs = require('fs');
const path = require('path');
const schema = require('./schema');
const utility = require('./utility');


// ---------------------------------------------------------------- index

const TAG_RE = () => /<!--[\s\S]*?-->|<(\/?)([A-Za-z][\w-]*)((?:[^>"]|"[^"]*")*?)(\/?)>/g;

/** Text with every `<rscript>` body blanked (same offsets), and the bodies. */
function splitScripts(text) {
  const bodies = [];
  const re = /<rscript\b((?:[^>"]|"[^"]*")*?)(\/?)>/g;
  let out = '';
  let last = 0;
  let m;
  while ((m = re.exec(text))) {
    if (m[2]) continue;
    const start = m.index + m[0].length;
    const close = text.indexOf('</rscript', start);
    const end = close < 0 ? text.length : close;
    bodies.push({ code: text.slice(start, end), start, end });
    out += text.slice(last, start) + text.slice(start, end).replace(/[^\n]/g, ' ');
    last = end;
    re.lastIndex = end;
  }
  return { text: out + text.slice(last), bodies };
}

/** `SystemStats` -> `system_stats`, as ruvi names stores. */
function snake(name) {
  return name.replace(/[A-Z]/g, (c, i) => (i ? '_' : '') + c.toLowerCase());
}

/** What a Rust type is in an expression: f32, bool, string, color, a list, or nothing. */
function rustType(t) {
  t = (t || '').trim().replace(/\s+/g, ' ');
  const v = /^(?:(?:::)?std::vec::)?Vec ?< ?(?:[\w:]*::)?(\w+) ?>$/.exec(t);
  if (v) return { list: v[1] };
  if (/^(f32|f64|[iu](8|16|32|64|128|size))$/.test(t)) return 'f32';
  if (t === 'bool') return 'bool';
  if (/(^|::)String$|^&(?:'\w+ )?str$|Cow\b/.test(t)) return 'string';
  if (/(^|::)Color$|^\[ ?f32 ?; ?4 ?\]$/.test(t)) return 'color';
  return undefined;
}

/** The `}` that closes the `{` at `open` (strings and comments not considered). */
function closeBrace(code, open) {
  let depth = 0;
  for (let i = open; i < code.length; i++) {
    if (code[i] === '{') depth++;
    else if (code[i] === '}' && --depth === 0) return i;
  }
  return code.length;
}

/** Stores, their fields, getters and actions, and list items, from Rust `code`
 * (at offset `base` of `file`). A light scan: rustc and ruvi check have the
 * last word. */
function rustIndex(code, file, base, out) {
  const structs = [];
  const sre = /\bpub(?:\([^)]*\))?\s+struct\s+(\w+)[^{;]*\{/g;
  let m;
  while ((m = sre.exec(code))) {
    const from = Math.max(code.lastIndexOf('}', m.index), code.lastIndexOf(';', m.index)) + 1;
    const head = code.slice(from, m.index);
    const kind = /derive\s*\([^)]*\bStore\b/.test(head) ? 'store' : /derive\s*\([^)]*\bItem\b/.test(head) ? 'item' : undefined;
    const rename = /#\[\s*ruvi\s*\(\s*name\s*=\s*"([^"]*)"/.exec(head);
    const open = m.index + m[0].length - 1;
    const close = closeBrace(code, open);
    const body = code.slice(open + 1, close);
    const fields = [];
    const fre = /((?:#\[[^\]]*\]\s*|\/\/\/[^\n]*\n\s*)*)\bpub(?:\([^)]*\))?\s+(\w+)\s*:\s*([^,]+?)\s*(?:,|$)/g;
    let f;
    while ((f = fre.exec(body))) {
      const max = /\bmax\s*=\s*(\d+)/.exec(f[1]);
      const at = base + open + 1 + f.index + f[0].indexOf(f[2], f[1].length + 3);
      fields.push({ name: f[2], rtype: f[3].trim(), type: rustType(f[3]), max: max ? max[1] : '100', at, file });
    }
    structs.push({ name: m[1], kind, store: kind === 'store' ? (rename ? rename[1] : snake(m[1])) : undefined, fields, at: base + m.index + m[0].indexOf(m[1], 3), methods: [] });
    sre.lastIndex = close;
  }
  const ire = /\bimpl\s+(\w+)\s*\{/g;
  while ((m = ire.exec(code))) {
    const open = m.index + m[0].length - 1;
    const close = closeBrace(code, open);
    const st = structs.find((s) => s.name === m[1]) || (out.pending[m[1]] ||= { methods: [] });
    const body = code.slice(open, close);
    const mre = /\bpub(?:\([^)]*\))?\s+fn\s+(\w+)\s*(?:<[^>]*>)?\s*\(\s*(&\s*mut\s+self|&\s*(?:'\w+\s+)?self|mut\s+self|self)\s*(?:,([^)]*))?\)\s*(?:->\s*([^{]+?))?\s*(?:where[^{]*)?\{/g;
    let f;
    while ((f = mre.exec(body))) {
      st.methods.push({ name: f[1], mutable: /mut/.test(f[2]), args: (f[3] || '').trim(), ret: f[4] && f[4].trim(), at: base + open + f.index + f[0].indexOf(f[1], 6), file });
    }
    ire.lastIndex = close;
  }
  for (const st of structs) {
    if (out.pending[st.name]) {
      st.methods.push(...out.pending[st.name].methods);
      delete out.pending[st.name];
    }
    if (st.kind) out.structs.push(st);
    if (st.kind === 'item') out.items.push({ name: st.name, fields: st.fields, methods: st.methods, at: st.at, file });
    if (st.kind !== 'store') continue;
    addStore(out, st, st.store, st.at, file);
  }
  return out;
}

/** `st` as a store that templates call `store`. */
function addStore(out, st, store, at, file) {
  out.stores.push({ name: store, ty: st.name, at, file, methods: st.methods });
  for (const f of st.fields) {
    const path = `${store}.${f.name}`;
    if (f.type && f.type.list) out.lists.push({ name: f.name, path, store, max: f.max, item: f.type.list, fields: [], at: f.at, file: f.file });
    else if (f.type) out.vars.push({ name: f.name, path, store, type: f.type, rtype: f.rtype, editable: /^(?:(?:::)?std::string::)?String$/.test(f.rtype), at: f.at, file: f.file });
  }
}

/** How deep structs can be in each other, as in ruvi-build. */
const MAX_PARTS = 8;

/** The struct that field `f` is, if it is one: `pub player: Player`. */
function partOf(out, f) {
  return f.type ? undefined : out.structs.find((s) => s.name === f.rtype.split('::').pop());
}

/** Stores that are fields of others: `app.player` instead of `player`. */
function addParts(out) {
  const parts = new Set(out.structs.flatMap((s) => s.fields.map((f) => partOf(out, f))).filter(Boolean).map((s) => s.name));
  const gone = new Set(out.stores.filter((s) => parts.has(s.ty)).map((s) => s.name));
  for (const kind of ['vars', 'lists']) out[kind] = out[kind].filter((x) => !gone.has(x.store));
  out.stores = out.stores.filter((s) => !gone.has(s.name));
  for (let i = 0; i < out.stores.length; i++) {
    const s = out.stores[i];
    const st = out.structs.find((x) => x.name === s.ty);
    if (!st || s.name.split('.').length > MAX_PARTS) continue;
    for (const f of st.fields) {
      const part = partOf(out, f);
      if (part) addStore(out, part, `${s.name}.${f.name}`, f.at, f.file);
    }
  }
}

/** What an item offers, each after `path`: fields, getters, and those of the
 * structs in it. */
function itemFields(out, it, path = '', depth = 0) {
  return [
    ...it.fields.filter((f) => f.type && !f.type.list).map((f) => ({ name: path + f.name, type: f.type, at: f.at, file: f.file })),
    ...it.methods.filter((f) => !f.mutable && !f.args && rustType(f.ret)).map((f) => ({ name: path + f.name, type: rustType(f.ret), at: f.at, file: f.file })),
    ...it.fields.flatMap((f) => {
      const part = depth < MAX_PARTS && partOf(out, f);
      return part ? itemFields(out, part, `${path}${f.name}.`, depth + 1) : [];
    }),
  ];
}

/** Every store method, sorted into getters and actions (after all Rust is read,
 * since an `impl` may come before or after its struct). */
function sortMethods(out) {
  addParts(out);
  for (const s of out.stores) {
    for (const f of s.methods) {
      const path = `${s.name}.${f.name}`;
      const fields = [...out.vars, ...out.lists];
      if (fields.some((x) => x.path === path)) continue;
      if (!f.mutable && !f.args && rustType(f.ret)) {
        out.getters.push({ name: f.name, path, store: s.name, type: rustType(f.ret), value: `fn ${f.name}(&self) -> ${f.ret}`, at: f.at, file: f.file });
      } else if (f.mutable && f.name !== 'on_error') {
        out.actions.push({ name: f.name, path, store: s.name, index: /usize/.test(f.args), fallible: /Result/.test(f.ret || ''), value: `fn ${f.name}(&mut self${f.args ? `, ${f.args}` : ''})${f.ret ? ` -> ${f.ret}` : ''}`, at: f.at, file: f.file });
      }
    }
  }
  for (const l of out.lists) {
    const it = out.items.find((i) => i.name === l.item);
    if (it) l.fields = itemFields(out, it);
  }
  return out;
}

function emptyIndex() {
  return { colors: [], gradients: [], shadows: [], fonts: [], classes: [], vars: [], getters: [], actions: [], lists: [], stores: [], structs: [], items: [], components: [], ids: [], imports: [], links: [], pending: {} };
}

const attrOf = (attrs, name) => {
  const m = new RegExp(`(?:^|\\s)${name.replace(/[-:@]/g, '\\$&')}\\s*=\\s*"([^"]*)"`).exec(attrs);
  return m ? m[1] : undefined;
};

/** Props of a `props="a b=1"` attribute. */
function parseProps(p) {
  return (p || '').split(/\s+/).filter(Boolean).map((x) => {
    const [n, d] = x.split('=');
    return { name: n.replace(/-/g, '_'), def: d };
  });
}

/** A component's `#[derive(ruvi::Props)]` struct and `#[derive(ruvi::Emits)]`
 * enum in `code`, like Vue's defineProps / defineEmits; undefined if neither. */
function declaredApi(code) {
  let api;
  const re = /\b(struct|enum)\s+(\w+)[^{;]*\{/g;
  let m;
  while ((m = re.exec(code))) {
    const from = Math.max(code.lastIndexOf('}', m.index), code.lastIndexOf(';', m.index)) + 1;
    const head = code.slice(from, m.index);
    const open = m.index + m[0].length - 1;
    const close = closeBrace(code, open);
    const body = code.slice(open + 1, close);
    re.lastIndex = close;
    if (m[1] === 'struct' && /derive\s*\([^)]*\bProps\b/.test(head)) {
      const props = [];
      const fre = /((?:#\[[^\]]*\]\s*|\/\/\/[^\n]*\n\s*)*)\bpub(?:\([^)]*\))?\s+(?:r#)?(\w+)\s*:\s*([^,]+?)\s*(?:,|$)/g;
      let f;
      while ((f = fre.exec(body))) {
        const d = /\bdefault\s*=\s*(?:"([^"]*)"|([^,)\]]+))/.exec(f[1]);
        const def = d ? (d[1] ?? d[2].trim()) : f[3].trim() === 'bool' ? 'false' : /^Option\s*</.test(f[3]) ? 'None' : undefined;
        props.push({ name: f[2], def, type: f[3].trim() });
      }
      (api ||= { props: [], emits: [] }).props = props;
    } else if (m[1] === 'enum' && /derive\s*\([^)]*\bEmits\b/.test(head)) {
      // `Saved`, or `Picked(i32)` with a value.
      const variants = [...body.matchAll(/(?:^|[,{\s])([A-Z]\w*)\s*(?:\(\s*([^)]*?)\s*\))?\s*(?=,|$)/g)];
      const named = variants.map((v) => [snake(v[1]).replace(/_/g, '-'), v[2]]);
      api ||= { props: [], emits: [] };
      api.emits = named.map((v) => v[0]);
      api.values = Object.fromEntries(named.filter((v) => v[1]));
    }
  }
  return api;
}

/** The declared props and events of the file component in `raw` (its
 * top-level `<rscript>`s), or of the `<component>` spanning `range`. */
function apiOf(raw, bodies, range) {
  const comps = [...raw.matchAll(/<component\b[\s\S]*?<\/component>/g)].map((c) => [c.index, c.index + c[0].length]);
  const inside = (b, [a, z]) => b.start > a && b.end < z;
  const mine = bodies.filter((b) => (range ? inside(b, range) : !comps.some((c) => inside(b, c))));
  const apis = mine.map((b) => declaredApi(b.code)).filter(Boolean);
  if (!apis.length) return undefined;
  return {
    props: apis.flatMap((x) => x.props),
    emits: apis.flatMap((x) => x.emits),
    values: Object.assign({}, ...apis.map((x) => x.values)),
  };
}

/** The `<rscript>` bodies that belong to a component: inside a
 * `<component>`, or at the top of a file whose `<template>` is a component
 * (any imported file's; the main file's when it declares props or events). */
function componentBodies(raw, bodies, main) {
  const comps = [...raw.matchAll(/<component\b[\s\S]*?<\/component>/g)].map((c) => [c.index, c.index + c[0].length]);
  const inComp = (b) => comps.some(([a, z]) => b.start > a && b.end < z);
  const t = /<template\b((?:[^>"]|"[^"]*")*)>/.exec(raw.replace(/<!--[\s\S]*?-->/g, (c) => ' '.repeat(c.length)));
  const fileComponent = !!t && (!main || attrOf(t[1], 'props') !== undefined || attrOf(t[1], 'emits') !== undefined || !!apiOf(raw, bodies));
  return bodies.filter((b) => inComp(b) || fileComponent);
}

/** The own state of the component around the cursor, as bare names. */
function ownState(code) {
  const out = emptyIndex();
  rustIndex(code, '', 0, out);
  addParts(out);
  return out.vars.map((v) => ({ name: v.path.slice(v.path.indexOf('.') + 1), state: true, type: v.type }));
}

/** The names of the `<slot name="...">`s in `text`, a component. */
function slotsIn(text) {
  const names = [...text.replace(/<!--[\s\S]*?-->/g, '').matchAll(/<slot\b[^>]*?\sname\s*=\s*"([\w-]+)"/g)].map((s) => s[1]);
  return [...new Set(names)].filter((n) => n !== 'default');
}

/** Declarations in one file, with their positions (offsets) and file. */
function index(raw, file, out = emptyIndex(), main = true) {
  const { text, bodies } = splitScripts(raw);
  // A component's own store is its state, used by bare name inside it; it
  // is not one of the app's stores.
  const owned = componentBodies(raw, bodies, main);
  for (const b of bodies) if (!owned.includes(b)) rustIndex(b.code, file, b.start, out);
  const tagRe = TAG_RE();
  const nameOffset = (m) => {
    const i = m[0].indexOf('name="');
    return m.index + (i >= 0 ? i + 6 : 0);
  };
  const stack = [];
  let m;
  while ((m = tagRe.exec(text))) {
    if (m[0].startsWith('<!--')) continue;
    const [, closing, tag, attrs, selfClose] = m;
    if (closing) {
      stack.pop();
      continue;
    }
    const parent = stack[stack.length - 1];
    const name = attrOf(attrs, 'name');
    const at = nameOffset(m);
    if (parent === 'style' && name) {
      if (tag === 'color') out.colors.push({ name, at, file, value: [attrOf(attrs, 'value'), attrOf(attrs, 'light')].filter(Boolean).join(', light ') });
      if (tag === 'gradient') out.gradients.push({ name, at, file, value: `${attrOf(attrs, 'from')} → ${attrOf(attrs, 'to')}` });
      if (tag === 'shadow') out.shadows.push({ name, at, file, value: ['x', 'y', 'blur', 'color'].map((k) => attrOf(attrs, k) ?? '0').join(' ') });
      if (tag === 'font' && !out.fonts.some((f) => f.name === name)) out.fonts.push({ name, at, file, value: attrOf(attrs, 'src') });
      if (tag === 'class') out.classes.push({ name, at, file, value: attrs.replace(/\s*name\s*=\s*"[^"]*"/, '').trim().replace(/\s+/g, ' ') });
    } else if (!parent && tag === 'component' && name) {
      const end = raw.indexOf('</component', m.index);
      const api = apiOf(raw, bodies, [m.index, end < 0 ? raw.length : end]);
      out.components.push({ name, props: api ? api.props : parseProps(attrOf(attrs, 'props')), values: api?.values, emits: api ? api.emits : (attrOf(attrs, 'emits') || '').split(/\s+/).filter(Boolean), slots: slotsIn(raw.slice(m.index, end < 0 ? raw.length : end)), at, file });
    } else if (!parent && tag === 'template' && (attrOf(attrs, 'props') !== undefined || apiOf(raw, bodies))) {
      // A file component: named after its file.
      const api = apiOf(raw, bodies);
      out.components.push({ name: path.basename(file, '.rui'), props: api ? api.props : parseProps(attrOf(attrs, 'props')), values: api?.values, emits: api ? api.emits : (attrOf(attrs, 'emits') || '').split(/\s+/).filter(Boolean), slots: slotsIn(raw.replace(/<component\b[\s\S]*?<\/component>/g, '')), at: m.index + 1, file });
    } else if (!parent && tag === 'import') {
      const src = attrOf(attrs, 'src');
      if (src) out.imports.push({ src, at: m.index + m[0].indexOf(src), file });
    } else if (!parent && tag === 'rscript') {
      const src = attrOf(attrs, 'src');
      if (src) out.links.push({ src, at: m.index + m[0].indexOf(src), file });
      const start = m.index + m[0].length;
      const end = raw.indexOf('</rscript', start);
      if (!selfClose) scriptImports(raw.slice(start, end < 0 ? raw.length : end), start, file, out);
    }
    const id = attrOf(attrs, 'id');
    if (id) out.ids.push({ name: id, at: m.index + m[0].indexOf(`"${id}"`) + 1, tag, file });
    if (!selfClose && tag !== 'rscript') stack.push(tag);
  }
  return out;
}

/** What `import { btn } from "ruvi:kit";` at the top of an `<rscript>` imports. */
const SCRIPT_IMPORT = /^[ \t]*import\s+(?:(\{[^}]*\}|[\w-]+)\s+from\s*)?(["'])([^"'\n]+)\2/gm;

/** `TodoItem` is `<todo-item>`. */
const tagName = (n) => n.replace(/(?!^)([A-Z])/g, '-$1').toLowerCase();

/** The imports of a script's `code`, which starts at `base` in its file. */
function scriptImports(code, base, file, out) {
  for (const m of code.matchAll(SCRIPT_IMPORT)) {
    const [, names, , src] = m;
    const at = base + m.index + m[0].lastIndexOf(src);
    if (src.endsWith('.rs')) {
      out.links.push({ src, at, file });
      continue;
    }
    const braces = names && names.startsWith('{');
    const list = (names || '').replace(/[{}]/g, '').split(',').map((n) => n.trim()).filter(Boolean).map(tagName);
    if (braces && !src.endsWith('.rui')) {
      for (const n of list) out.imports.push({ src: src.startsWith('ruvi:') ? kitModule(src, n) : `${src}/${n}.rui`, at, file });
    } else {
      out.imports.push({ src: src.startsWith('ruvi:') || src.endsWith('.rui') ? src : `${src}.rui`, at, file });
    }
  }
}

/** The kit's folder: shipped with the extension, or in the ruvi checkout. */
function kitDir() {
  const bundled = path.join(__dirname, 'kit');
  return fs.existsSync(bundled) ? bundled : path.join(__dirname, '..', '..', 'crates', 'ruvi-build', 'kit');
}

/** Every component of the kit, as [name, its module]. */
function kitComponents() {
  const dir = kitDir();
  const out = [];
  try {
    for (const section of fs.readdirSync(dir, { withFileTypes: true })) {
      if (!section.isDirectory()) continue;
      for (const f of fs.readdirSync(path.join(dir, section.name))) {
        if (f.endsWith('.rui')) out.push([f.slice(0, -4), `ruvi:kit/${section.name}/${f.slice(0, -4)}`]);
      }
    }
  } catch { /* no kit here */ }
  return out;
}

/** `btn` in `ruvi:kit` is the module `ruvi:kit/buttons/btn`. */
function kitModule(from, name) {
  const found = kitComponents().find(([n, m]) => n === name && (m === from || m.startsWith(`${from}/`)));
  return found ? found[1] : from;
}

/** The root of the project around `file`: the folder of the nearest
 * Cargo.toml with a `[package]`. */
function projectRoot(file) {
  for (let dir = path.dirname(path.resolve(file)); ; dir = path.dirname(dir)) {
    if (/^\s*\[package\]\s*$/m.test(read(path.join(dir, 'Cargo.toml')) || '')) return dir;
    if (path.dirname(dir) === dir) return undefined;
  }
}

/** `@/components/card.rui`: in the project's `ui/`, or else in it. */
function projectFile(from, src) {
  const root = projectRoot(from) || path.dirname(from);
  const ui = path.join(root, 'ui', src.slice(2));
  const top = path.join(root, src.slice(2));
  return !fs.existsSync(ui) && fs.existsSync(top) ? top : ui;
}

/** What can be written at the end of `line`, in an import of a script:
 * `names` to import, or the `src` they are from. */
function importAt(line, after) {
  if (/^\s*import\s*\{[^}]*$/.test(line)) {
    const from = /^[^}\n]*\}\s*from\s*["']([^"']+)["']/.exec(after);
    return { names: true, from: from ? from[1] : 'ruvi:kit' };
  }
  return /^\s*import\s+(?:.*from\s*)?["'][^"']*$/.test(line) ? { src: true } : undefined;
}

/** The file an `<import src>` names: a path relative to `from`, or a built-in
 * `ruvi:` module shipped with the extension (or found in the ruvi checkout). */
function resolveImport(from, src) {
  if (src.startsWith('@/')) return projectFile(from, src);
  if (!src.startsWith('ruvi:')) return path.resolve(path.dirname(from), src);
  // ruvi:kit, ruvi:theme, and the kit's parts: ruvi:kit/buttons -> buttons.rui.
  const name = `${src.slice('ruvi:'.length).replace(/^kit\//, '')}.rui`;
  const bundled = path.join(__dirname, 'kit', name);
  return fs.existsSync(bundled) ? bundled : path.join(__dirname, '..', '..', 'crates', 'ruvi-build', 'kit', name);
}

function read(file) {
  try {
    return fs.readFileSync(file, 'utf8');
  } catch {
    return undefined;
  }
}

/** Declarations of a document, of the Rust it links and of everything it imports (read from disk). */
function indexAll(doc) {
  const out = emptyIndex();
  const main = doc.uri.fsPath;
  const seen = new Set();
  const queue = [{ file: path.resolve(main), text: doc.getText() }];
  while (queue.length) {
    const { file, text } = queue.shift();
    if (seen.has(file)) continue;
    seen.add(file);
    const src = text ?? read(file);
    if (src === undefined) continue;
    const before = { imports: out.imports.length, links: out.links.length, ids: out.ids.length };
    index(src, file, out, file === path.resolve(main));
    if (file !== path.resolve(main)) out.ids.length = before.ids; // ids: this file's only
    for (const l of out.links.slice(before.links)) {
      const rs = resolveImport(file, l.src);
      if (seen.has(rs)) continue;
      seen.add(rs);
      const code = read(rs);
      if (code !== undefined) rustIndex(code, rs, 0, out);
    }
    for (const i of out.imports.slice(before.imports)) queue.push({ file: resolveImport(file, i.src) });
  }
  out.imports = out.imports.filter((i) => i.file === main || path.resolve(i.file) === path.resolve(main));
  return sortMethods(out);
}

/** `v-for="(item, i) in store.list"`: alias, index name and list path. */
function parseFor(v) {
  const m = /^\s*\(?\s*([A-Za-z_]\w*)\s*(?:,\s*([A-Za-z_]\w*)\s*)?\)?\s+in\s+([\w.]+)\s*$/.exec(v || '');
  return m && { item: m[1], index: m[2], list: m[3] };
}

/** Where the cursor is: inside Rust, inside a tag (and which attribute value), or in text. */
function context(raw, offset) {
  const { text, bodies } = splitScripts(raw);
  const ctx = { stack: [], frames: [], inTag: false };
  if (bodies.some((b) => offset >= b.start && offset <= b.end)) return { ...ctx, inRust: true };
  const before = text.slice(0, offset);
  const frames = [];
  const tagRe = TAG_RE();
  let m;
  let lastEnd = 0;
  while ((m = tagRe.exec(before))) {
    lastEnd = m.index + m[0].length;
    if (m[0].startsWith('<!--')) continue;
    if (m[1]) frames.pop();
    else if (!m[4] && m[2] !== 'rscript') frames.push({ tag: m[2], attrs: m[3] });
  }
  const rest = before.slice(lastEnd);
  ctx.inComment = /<!--(?![\s\S]*-->)/.test(rest);
  ctx.frames = frames;
  ctx.stack = frames.map((f) => f.tag);
  const open = rest.lastIndexOf('<');
  if (!ctx.inComment && open >= 0) {
    const tagText = rest.slice(open);
    const tm = /^<(\/?)([A-Za-z][\w-]*)?/.exec(tagText);
    ctx.inTag = true;
    ctx.closing = !!tm[1];
    ctx.tag = tm[2] || '';
    ctx.tagAttrs = tagText.slice(tm[0].length);
    ctx.typingTagName = /^<\/?[A-Za-z][\w-]*$|^<\/?$/.test(tagText);
    const quotes = (tagText.match(/"/g) || []).length;
    if (quotes % 2 === 1) {
      const vm = /([:@]?[A-Za-z][\w:-]*)\s*=\s*"([^"]*)$/.exec(tagText);
      if (vm) {
        ctx.attr = vm[1];
        ctx.value = vm[2];
      }
    }
    const names = tagText.slice(tm[0].length).replace(/"[^"]*"?/g, '""');
    ctx.present = [...names.matchAll(/(?:^|\s)([:@#]?[A-Za-z][\w-]*)/g)].map((a) => a[1]);
  } else {
    // In text: inside `{{ ... }}`?
    const line = before.slice(before.lastIndexOf('\n') + 1);
    ctx.inMustache = before.lastIndexOf('{{') > before.lastIndexOf('}}') && line.length >= 0;
  }
  ctx.parent = ctx.stack[ctx.stack.length - 1];
  ctx.grandparent = ctx.stack[ctx.stack.length - 2];
  // v-for aliases in scope: enclosing elements, and the one being written.
  const scope = [...frames];
  if (ctx.inTag && !ctx.closing) scope.push({ tag: ctx.tag, attrs: ctx.tagAttrs });
  ctx.aliases = scope.map((f) => parseFor(attrOf(f.attrs, 'v-for'))).filter(Boolean);
  // Props in scope: of the enclosing <component>, or of a file's <template props>.
  const fileApi = apiOf(raw, bodies);
  const comp = frames.find((f) => f.tag === 'component') || frames.find((f, i) => i === 0 && f.tag === 'template' && (attrOf(f.attrs, 'props') !== undefined || fileApi));
  if (comp) {
    ctx.component = attrOf(comp.attrs, 'name');
    ctx.slots = slotsIn(raw);
    let api = fileApi;
    if (comp.tag === 'component') {
      const at = before.lastIndexOf('<component');
      const end = raw.indexOf('</component', at);
      api = apiOf(raw, bodies, [at, end < 0 ? raw.length : end]);
    }
    ctx.props = api ? api.props : parseProps(attrOf(comp.attrs, 'props'));
    // Its own store's fields, used by bare name too.
    const range = comp.tag === 'component' ? [before.lastIndexOf('<component'), raw.indexOf('</component', before.lastIndexOf('<component'))] : undefined;
    const mine = componentBodies(raw, bodies, true).filter((b) => (range ? b.start > range[0] && (range[1] < 0 || b.end < range[1]) : true));
    ctx.props = [...ctx.props, ...mine.flatMap((b) => ownState(b.code))];
  }
  return ctx;
}

// ---------------------------------------------------------------- completion

function md(s) {
  return new vscode.MarkdownString(s);
}

function item(label, kind, doc, detail) {
  const it = new vscode.CompletionItem(label, kind);
  if (doc) it.documentation = md(doc);
  if (detail) it.detail = detail;
  return it;
}

/** The value type an attribute wants, to rank expression suggestions. */
const TYPE_FOR_KIND = { color: 'color', fill: 'color', border: 'color', size: 'f32', number: 'f32', bool: 'bool' };

/** Attributes of the tag at `ctx`: an element's, or a component's props and fallthrough. */
function attrsOf(ctx, idx) {
  const comp = idx && idx.components.find((c) => c.name === ctx.tag);
  if (comp) {
    const props = Object.fromEntries(comp.props.map((p) => [p.name, { doc: `Prop of \`<${comp.name}>\`${p.def !== undefined ? `, default \`${p.def}\`` : ', required'}.`, prop: true }]));
    const events = Object.fromEntries((comp.emits || []).map((e) => [`@${e}`, { doc: `Event of \`<${comp.name}>\`: sent with \`$emit('${e}'${comp.values?.[e] ? ', value' : ''})\`.${comp.values?.[e] ? ` \`$event\` is its \`${comp.values[e]}\`.` : ''}` }]));
    return { ...props, ...events, ...schema.fallthrough };
  }
  if (ctx.tag === 'template' && ctx.parent) return slotAttrs(ctx, idx);
  const el = schema.element(ctx.tag, ctx.parent);
  return el && el.attrs;
}

/** What a `<template>` in a component takes: the slot it is for. */
function slotAttrs(ctx, idx) {
  const around = idx && idx.components.find((c) => c.name === ctx.parent);
  const slots = ((around && around.slots) || []).map((s) => [`#${s}`, { doc: `What goes in the slot \`${s}\` of \`<${around.name}>\`.`, bare: true }]);
  return { ...Object.fromEntries(slots), 'v-if': schema.directives['v-if'] };
}

function attrDef(ctx, idx) {
  return schema.attr(attrsOf(ctx, idx), ctx.attr);
}

/** The list an alias's path names. */
function aliasList(idx, a) {
  return idx.lists.find((l) => l.path === a.list);
}

/** Store paths, item fields, props, keywords and functions; the wanted type sorts first. */
function bindingItems(idx, ctx, want) {
  const out = [];
  const add = (label, kind, doc, type) => {
    const it = item(label, kind, doc, type);
    it.sortText = `${type === want ? 0 : 1}${label}`;
    out.push(it);
  };
  for (const v of idx.vars) add(v.path, vscode.CompletionItemKind.Variable, `\`${v.rtype}\` field of \`${v.store}\``, v.type);
  for (const g of idx.getters) add(g.path, vscode.CompletionItemKind.Function, `Getter: \`${g.value}\``, g.type);
  for (const l of idx.lists) add(`${l.path}.len`, vscode.CompletionItemKind.Value, `Number of items in \`${l.path}\``, 'f32');
  for (const s of idx.stores) add(s.name, vscode.CompletionItemKind.Module, `Store \`${s.ty}\``, 'store');
  for (const a of ctx.aliases || []) {
    const l = aliasList(idx, a);
    for (const f of (l && l.fields) || []) add(`${a.item}.${f.name}`, vscode.CompletionItemKind.Field, `\`${f.type}\` of each \`${a.list}\` item`, f.type);
    if (a.index) add(a.index, vscode.CompletionItemKind.Variable, `Index of \`${a.item}\` in \`${a.list}\``, 'f32');
  }
  for (const p of ctx.props || []) add(p.name, vscode.CompletionItemKind.Property, p.state ? 'Its own state' : `Prop${p.def !== undefined ? `, default \`${p.def}\`` : ''}`, 'prop');
  for (const k of ['and', 'or', 'not', 'true', 'false', 'match', 'focused']) {
    const it = item(k, vscode.CompletionItemKind.Keyword, schema.keywords[k]);
    it.sortText = `2${k}`;
    out.push(it);
  }
  for (const [name, f] of Object.entries(schema.functions)) {
    const it = item(name, vscode.CompletionItemKind.Function, `\`${f.sig}\`: ${f.doc}`);
    it.insertText = new vscode.SnippetString(`${name}($1)`);
    it.sortText = `${f.sig.endsWith(want || '?') ? 1 : 3}${name}`;
    out.push(it);
  }
  return out;
}

function tokenItems(idx, kind) {
  const out = [];
  const add = (arr, ck, what) => arr.forEach((t) => out.push(item(t.name, ck, `${what}: \`${t.value}\``, t.value)));
  if (['color', 'fill', 'border', 'expr'].includes(kind)) add(idx.colors, vscode.CompletionItemKind.Color, 'Color');
  if (kind === 'fill') add(idx.gradients, vscode.CompletionItemKind.Constant, 'Gradient');
  if (kind === 'shadow') add(idx.shadows, vscode.CompletionItemKind.Constant, 'Shadow');
  out.forEach((it) => {
    const hex = it.kind === vscode.CompletionItemKind.Color && /^#[0-9a-f]{3,8}\b/i.exec(it.detail);
    if (hex) it.documentation = hex[0];
  });
  return out;
}

/** Files near `dir` ending in `ext`, as paths relative to it. */
function nearFiles(dir, ext) {
  const out = [];
  const walk = (d, rel, depth) => {
    let entries = [];
    try {
      entries = fs.readdirSync(d, { withFileTypes: true });
    } catch {
      return;
    }
    for (const e of entries) {
      if (e.name.startsWith('.') || e.name === 'target' || e.name === 'node_modules') continue;
      const r = rel ? `${rel}/${e.name}` : e.name;
      if (e.isDirectory() && depth < 3) walk(path.join(d, e.name), r, depth + 1);
      else if (e.isFile() && e.name.endsWith(ext)) out.push(r);
    }
  };
  walk(dir, '', 0);
  return out;
}

const SELF_CLOSING = ['color', 'gradient', 'shadow', 'class', 'theme', 'font', 'icons', 'defaults', 'import', 'slot'];

function elementItems(ctx, idx, range) {
  const names = schema.children(ctx.parent, ctx.grandparent);
  const items = names.map((name) => {
    const el = schema.element(name, ctx.parent);
    return { name, doc: el && el.doc, kind: vscode.CompletionItemKind.Class, attrs: '' };
  });
  if (names.includes('row')) {
    for (const c of idx.components) {
      const req = c.props.filter((p) => p.def === undefined).map((p, i) => ` ${p.name}="$${i + 1}"`).join('');
      items.push({ name: c.name, doc: `Component. Props: ${c.props.map((p) => `\`${p.name}\``).join(', ') || 'none'}`, kind: vscode.CompletionItemKind.Struct, attrs: req, component: true });
    }
  }
  const around = idx.components.find((c) => c.name === ctx.parent);
  if (around) {
    items.push(...schema.LAYOUT.map((name) => ({ name, doc: schema.elements[name].doc, kind: vscode.CompletionItemKind.Class, attrs: '' })));
    for (const s of around.slots || []) {
      items.push({ name: 'template', label: `template #${s}`, doc: `What goes in the slot \`${s}\` of \`<${around.name}>\`.`, kind: vscode.CompletionItemKind.Struct, attrs: ` #${s}` });
    }
  }
  return items.map((e) => {
    if (e.label) {
      const it = item(range ? `<${e.label}>` : e.label, e.kind, e.doc);
      it.filterText = e.label;
      if (range) it.range = range;
      it.insertText = new vscode.SnippetString(`${range ? '<' : ''}${e.label}>$0</template>`);
      return it;
    }
    const it = item(range ? `<${e.name}>` : e.name, e.kind, e.doc);
    if (range) {
      it.filterText = e.name;
      it.range = range;
      const self = SELF_CLOSING.includes(e.name) || e.component;
      it.insertText = new vscode.SnippetString(self ? `<${e.name}${e.attrs}$0 />` : `<${e.name}${e.attrs}$1>$0</${e.name}>`);
    } else if (e.attrs) {
      it.insertText = new vscode.SnippetString(`${e.name}${e.attrs}`);
    }
    return it;
  });
}

/** Attribute names for the tag at `ctx`: plain, `:bound` or `@event`, by what was typed. */
function attrNameItems(ctx, idx, word, range) {
  const attrs = attrsOf(ctx, idx);
  if (!attrs) return [];
  const present = new Set(ctx.present);
  const out = [];
  const add = (label, def) => {
    if (present.has(label)) return;
    const it = item(label, vscode.CompletionItemKind.Property, def.doc);
    it.range = range;
    it.filterText = label;
    if (def.bare) {
      it.insertText = label;
    } else {
      it.insertText = new vscode.SnippetString(`${label}="$1"`);
      it.command = { command: 'editor.action.triggerSuggest', title: 'values' };
    }
    out.push(it);
  };
  const bindable = ([n, d]) => !n.startsWith('@') && !n.startsWith('v-') && !['id', 'class', 'props', 'name', 'maxlength'].includes(n) && !d.bare;
  if (word.startsWith(':')) {
    Object.entries(attrs).filter(bindable).forEach(([n, d]) => add(`:${n}`, d));
  } else if (word.startsWith('@')) {
    Object.entries(attrs).filter(([n]) => n.startsWith('@')).forEach(([n, d]) => add(n, d));
  } else if (word.startsWith('#')) {
    Object.entries(attrs).filter(([n]) => n.startsWith('#')).forEach(([n, d]) => add(n, d));
  } else {
    Object.entries(attrs).forEach(([n, d]) => add(n, d));
  }
  return out;
}

/** The token names utilities can use. */
function utilityTokens(idx) {
  return {
    colors: new Set(idx.colors.map((c) => c.name)),
    gradients: new Set(idx.gradients.map((g) => g.name)),
    shadows: new Set(idx.shadows.map((s) => s.name)),
    fonts: new Set(idx.fonts.map((f) => f.name)),
  };
}

/** In `class="..."` / `apply="..."`: named classes, variants and utilities
 * (after `hover:`, `md:`, ... the ones that variant takes), each showing
 * what it sets. */
function classItems(ctx, idx, pos) {
  const word = /[^\s"]*$/.exec(ctx.value)[0];
  const range = new vscode.Range(pos.translate(0, -word.length), pos);
  const t = utilityTokens(idx);
  const parts = word.split(':');
  const prefix = parts.slice(0, -1);
  const last = prefix[prefix.length - 1];
  const variant = last && !utility.BREAKPOINTS[last] && !utility.MODES.includes(last) ? last : undefined;
  const lead = prefix.length ? `${prefix.join(':')}:` : '';
  const out = [];
  const add = (label, kind, detail, doc, sort) => {
    const it = item(label, kind, doc, detail);
    it.range = range;
    it.filterText = label;
    it.sortText = `${sort}${label}`;
    out.push(it);
  };
  if (!prefix.length && ctx.attr === 'class') {
    idx.classes.forEach((c) => add(c.name, vscode.CompletionItemKind.Class, c.value, `class \`${c.name}\`: \`${c.value}\``, 0));
  }
  if (!variant) {
    for (const v of utility.VARIANTS) {
      if (prefix.includes(v)) continue;
      const doc = utility.BREAKPOINTS[v] ? `When the window is at least ${utility.BREAKPOINTS[v]} px wide.` : utility.MODES.includes(v) ? `In ${v} mode. For colors.` : v === '*' ? 'The corners of its children: `*:rounded-none`.' : v === 'focus' ? 'While the text field (`v-model` box) has the keyboard.' : `While ${v === 'hover' ? 'hovered' : 'pressed'}.`;
      const it = item(`${lead}${v}:`, vscode.CompletionItemKind.Keyword, doc, 'variant');
      it.range = range;
      it.filterText = it.label;
      it.sortText = `2${v}`;
      it.command = { command: 'editor.action.triggerSuggest', title: 'utilities' };
      out.push(it);
    }
  }
  const mode = prefix.some((p) => utility.MODES.includes(p));
  for (const n of utility.names(variant, t, mode)) {
    const label = `${lead}${n}`;
    const e = utility.expand(label, t);
    if (e) add(label, vscode.CompletionItemKind.Value, utility.describe(e), undefined, 1);
  }
  return out;
}

/** Actions for an event: `store.action`, with `(i)` for ones that take an index. */
function actionItems(ctx, idx) {
  const index = (ctx.aliases || []).map((a) => a.index).filter(Boolean).pop();
  return idx.actions
    .filter((a) => a.name !== 'init')
    .map((a) => {
      const label = a.index ? `${a.path}(${index || 'i'})` : a.path;
      return item(label, vscode.CompletionItemKind.Method, `\`${a.value}\`${a.fallible ? '\n\nErrors go to the store\'s `on_error`.' : ''}`);
    });
}

/** Completion for an `import` in a script. */
function importItems(doc, line, after) {
  const at = importAt(line, after);
  if (!at) return [];
  const K = vscode.CompletionItemKind;
  const dir = path.dirname(doc.uri.fsPath);
  if (at.src) {
    const files = [...nearFiles(dir, '.rui'), ...nearFiles(dir, '.rs')].filter((f) => path.resolve(dir, f) !== path.resolve(doc.uri.fsPath));
    const root = projectRoot(doc.uri.fsPath);
    const ui = root && path.join(root, 'ui');
    const named = ui && fs.existsSync(ui) ? [...nearFiles(ui, '.rui'), ...nearFiles(ui, '.rs')].filter((f) => !f.startsWith('..')).map((f) => `@/${f}`) : [];
    return [item('ruvi:kit', K.Module, 'The built-in components'), ...files.map((f) => item(f, K.File)), ...named.map((f) => item(f, K.File, 'From the project\'s `ui` folder'))];
  }
  if (at.from.startsWith('ruvi:')) return kitComponents().map(([n, m]) => item(n, K.Class, `\`${m}\``));
  const from = resolveImport(doc.uri.fsPath, at.from);
  if (at.from.endsWith('.rui')) {
    const text = read(from);
    return text === undefined ? [] : index(text, from, emptyIndex(), false).components.map((c) => item(c.name, K.Class));
  }
  try {
    return fs.readdirSync(from).filter((f) => f.endsWith('.rui')).map((f) => item(f.slice(0, -4), K.Class));
  } catch {
    return [];
  }
}

function provideCompletion(doc, pos) {
  const text = doc.getText();
  const offset = doc.offsetAt(pos);
  const ctx = context(text, offset);
  const line = doc.lineAt(pos.line).text.slice(0, pos.character);
  if (ctx.inRust && !ctx.inComment) return importItems(doc, line, text.slice(offset));
  if (ctx.inComment || ctx.inRust) return [];
  const idx = indexAll(doc);

  // An expression: `{{ ... }}` in text, or a `:bound` / `v-if` value.
  const exprAttr = ctx.inTag && ctx.attr !== undefined && schema.isExpr(ctx.attr);
  if (ctx.inMustache || exprAttr) {
    const word = /\$?[\w.]*$/.exec(line)[0];
    const range = new vscode.Range(pos.translate(0, -word.length), pos);
    if (word.startsWith('$')) {
      const slots = (ctx.slots || []).map((s) => {
        const name = /-/.test(s) ? `$slots['${s}']` : `$slots.${s}`;
        const it = item(name, vscode.CompletionItemKind.Field, `Whether the slot \`${s}\` was given. Known when the app is built, so what isn't there costs nothing.`);
        it.range = range;
        return it;
      });
      const tokens = tokenItems(idx, 'expr').map((it) => {
        it.label = `$${it.label}`;
        it.range = range;
        return it;
      });
      return [...slots, ...tokens];
    }
    const def = exprAttr ? attrDef(ctx, idx) : undefined;
    const items = bindingItems(idx, ctx, def ? TYPE_FOR_KIND[def.kind] : undefined);
    items.forEach((it) => (it.range = range));
    return items;
  }

  if (ctx.inTag && ctx.typingTagName) {
    if (ctx.closing) return ctx.parent ? [item(ctx.parent, vscode.CompletionItemKind.Property, 'Close the open element')] : [];
    return elementItems(ctx, idx);
  }

  if (ctx.inTag && ctx.attr !== undefined) {
    const def = attrDef(ctx, idx);
    const items = [];
    const tok = /\$([\w-]*)$/.exec(ctx.value);
    if (tok && def) {
      const start = pos.translate(0, -tok[1].length);
      return tokenItems(idx, def.kind || 'fill').map((it) => ((it.range = new vscode.Range(start, pos)), it));
    }
    if (ctx.attr.startsWith('@')) return actionItems(ctx, idx);
    if (ctx.attr === 'v-model') {
      const row = (ctx.aliases || []).flatMap((a) => (aliasList(idx, a)?.fields || []).filter((f) => !f.getter).map((f) => item(`${a.alias}.${f.name}`, vscode.CompletionItemKind.Variable, 'Field of this row')));
      return [...row, ...idx.vars.filter((v) => v.editable).map((v) => item(v.path, vscode.CompletionItemKind.Variable, `\`String\` field this text field edits`))];
    }
    if (ctx.attr.startsWith('v-model:')) {
      return idx.vars.map((v) => item(v.path, vscode.CompletionItemKind.Variable, 'Field this prop reads and writes'));
    }
    if (ctx.attr === 'v-for') {
      const m = /\bin\s+([\w.]*)$/.exec(ctx.value);
      if (m) {
        const range = new vscode.Range(pos.translate(0, -m[1].length), pos);
        return idx.lists.map((l) => Object.assign(item(l.path, vscode.CompletionItemKind.Module, `List of up to ${l.max} \`${l.item}\`: ${l.fields.map((f) => `\`${f.name}\``).join(', ')}`), { range }));
      }
      if (!ctx.value.trim()) {
        return idx.lists.map((l) => {
          const one = l.name.replace(/s$/, '') || 'item';
          const it = item(`(${one}, i) in ${l.path}`, vscode.CompletionItemKind.Snippet, `Repeat for each \`${l.item}\` of \`${l.path}\``);
          it.insertText = new vscode.SnippetString(`(\${1:${one}}, \${2:i}) in ${l.path}`);
          return it;
        });
      }
      return [];
    }
    if (ctx.attr === 'class' || ctx.attr === 'apply') return classItems(ctx, idx, pos);
    if (false) {
      // (classes are handled above)
    } else if (ctx.attr === 'src' && ctx.tag === 'import') {
      const dir = path.dirname(doc.uri.fsPath);
      items.push(item('ruvi:kit', vscode.CompletionItemKind.Module, 'Built-in: the theme plus ready-made parts (page, card, btn, chip, input, item, badge, banner, ...).'));
      items.push(item('ruvi:theme', vscode.CompletionItemKind.Module, 'Built-in: just the kit\'s colors and style classes.'));
      nearFiles(dir, '.rui')
        .filter((f) => path.resolve(dir, f) !== path.resolve(doc.uri.fsPath))
        .forEach((f) => items.push(item(f, vscode.CompletionItemKind.File)));
    } else if (ctx.attr === 'src' && ctx.tag === 'rscript') {
      nearFiles(path.dirname(doc.uri.fsPath), '.rs').forEach((f) => items.push(item(f, vscode.CompletionItemKind.File)));
    }
    if (def && def.values) def.values.forEach((v) => items.push(item(v, vscode.CompletionItemKind.EnumMember)));
    if (def && ['color', 'fill', 'border', 'shadow'].includes(def.kind)) {
      tokenItems(idx, def.kind).forEach((it) => {
        it.insertText = `$${it.label}`;
        it.filterText = `$${it.label}`;
        it.label = `$${it.label}`;
        items.push(it);
      });
    }
    return items;
  }

  if (ctx.inTag && ctx.tag) {
    const word = /[:@#]?[\w-]*$/.exec(line)[0];
    return attrNameItems(ctx, idx, word, new vscode.Range(pos.translate(0, -word.length), pos));
  }

  // In text between tags: offer an element (it inserts the '<').
  if (!ctx.inTag && /(^|>)\s*[A-Za-z-]*$/.test(line)) {
    const word = /[A-Za-z-]*$/.exec(line)[0];
    return elementItems(ctx, idx, new vscode.Range(pos.translate(0, -word.length), pos));
  }
  return [];
}

// ---------------------------------------------------------------- hover and definition

/** The thing under the cursor: a path in an expression, a token, a class/src value, an attribute or a tag. */
function symbolAt(doc, pos) {
  const line = doc.lineAt(pos.line).text;
  const at = (re) => {
    for (const m of line.matchAll(re)) {
      if (pos.character >= m.index && pos.character <= m.index + m[0].length) return m;
    }
    return undefined;
  };
  let m;
  if ((m = at(/\$([A-Za-z][\w-]*)/g))) return { kind: 'token', name: m[1] };
  if ((m = at(/(?<![:\w-])(class|apply)\s*=\s*"([^"]*)"/g))) {
    // The one class or utility under the cursor.
    let from = m.index + m[0].indexOf('"') + 1;
    for (const w of m[2].split(/(\s+)/)) {
      if (w.trim() && pos.character >= from && pos.character <= from + w.length) return { kind: 'class', name: w };
      from += w.length;
    }
    return undefined;
  }
  if ((m = at(/\bsrc\s*=\s*"([^"]*)"/g))) return { kind: 'file', name: m[1] };
  if ((m = at(/^\s*import\b.*?["']([^"'\n]+)["']/g))) {
    // On a component's name: that one's file. Else the file it is from.
    const word = [...line.matchAll(/[\w-]+/g)].find((w) => pos.character >= w.index && pos.character <= w.index + w[0].length);
    const out = emptyIndex();
    scriptImports(line, 0, '', out);
    const one = word && out.imports.find((i) => path.basename(i.src, '.rui') === tagName(word[0]));
    return { kind: 'file', name: (one || out.imports[0] || { src: m[1] }).src };
  }
  if ((m = at(/<\/?([A-Za-z][\w-]*)/g))) return { kind: 'tag', name: m[1] };
  // In an expression: `{{ }}`, or the value of a bound attribute, an event, v-for or v-model.
  const before = line.slice(0, pos.character);
  const valueOf = at(/([:@]?[A-Za-z][\w:-]*)\s*=\s*"([^"]*)"/g);
  const inValue = valueOf && pos.character > valueOf.index + valueOf[0].indexOf('"');
  const exprValue = inValue && (schema.isExpr(valueOf[1]) || /^(@|v-for$|v-model(:|$))/.test(valueOf[1]));
  if (exprValue || before.lastIndexOf('{{') > before.lastIndexOf('}}')) {
    if ((m = at(/(?<![$#\w.'])[A-Za-z_]\w*(?:\.\w+)*/g))) return { kind: 'path', name: m[0] };
    return undefined;
  }
  if ((m = at(/([:@]?[A-Za-z][\w-]*)(?=\s*=\s*"|[\s/>]|$)/g)) && !inValue) return { kind: 'attr', name: m[1] };
  return undefined;
}

function lookup(sym, idx, ctx) {
  const found = (x, doc) => x && { at: x.at, file: x.file, doc };
  switch (sym.kind) {
    case 'path': {
      const p = sym.name;
      const [head, ...rest] = p.split('.');
      for (const a of (ctx && ctx.aliases) || []) {
        const l = aliasList(idx, a);
        if (head === a.index) return { doc: `**${p}**: index of \`${a.item}\` in \`${a.list}\`` };
        if (head === a.item) {
          if (!rest.length) return found(l, `**${p}**: one item of \`${a.list}\`${l ? ` (\`${l.item}\`)` : ''}`);
          const f = l && l.fields.find((x) => x.name === rest[0]);
          return found(f, f && `**${p}**: \`${f.type}\` of each \`${a.list}\` item (\`${l.item}::${f.name}\`)`);
        }
      }
      const prop = ((ctx && ctx.props) || []).find((x) => x.name === p);
      if (prop) return { doc: `**${p}**: prop${ctx.component ? ` of \`<${ctx.component}>\`` : ''}${prop.def !== undefined ? `, default \`${prop.def}\`` : ''}` };
      if (schema.keywords[p]) return { doc: `**${p}**: ${schema.keywords[p]}` };
      const fn = schema.functions[p];
      if (fn) return { doc: `**${fn.sig}**\n\n${fn.doc}` };
      const v = idx.vars.find((x) => x.path === p);
      if (v) return found(v, `**${v.path}**: \`${v.rtype}\` field of store \`${v.store}\``);
      const g = idx.getters.find((x) => x.path === p);
      if (g) return found(g, `**${g.path}**: getter \`${g.value}\``);
      const act = idx.actions.find((x) => x.path === p);
      if (act) return found(act, `**${act.path}**: action \`${act.value}\``);
      const l = idx.lists.find((x) => x.path === p || `${x.path}.len` === p);
      if (l) return found(l, `**${l.path}**: list of up to ${l.max} \`${l.item}\`\n\n${l.fields.map((f) => `- \`${f.name}\`: ${f.type}`).join('\n')}`);
      const s = idx.stores.find((x) => x.name === p);
      if (s) return found(s, `**${s.name}**: store \`${s.ty}\``);
      return undefined;
    }
    case 'token': {
      for (const [arr, what] of [[idx.colors, 'color'], [idx.gradients, 'gradient'], [idx.shadows, 'shadow']]) {
        const t = arr.find((x) => x.name === sym.name);
        if (t) return found(t, `**$${t.name}**: ${what} \`${t.value}\``);
      }
      return undefined;
    }
    case 'class': {
      const c = idx.classes.find((x) => x.name === sym.name);
      if (c) return found(c, `**class ${c.name}**\n\n\`${c.value}\``);
      const e = utility.expand(sym.name, utilityTokens(idx));
      return e && { doc: `**${sym.name}**: utility, sets \`${e.attrs.map(([k, v]) => `${k}="${v}"`).join(' ')}\`${e.note}` };
    }
    case 'tag': {
      const c = idx.components.find((x) => x.name === sym.name);
      return found(c, c && `**<${c.name}>** component\n\nProps: ${c.props.map((p) => `\`${p.name}${p.def !== undefined ? `=${p.def}` : ''}\``).join(', ') || 'none'}${c.slots && c.slots.length ? `\n\nSlots: ${c.slots.map((s) => `\`#${s}\``).join(', ')}` : ''}`);
    }
    default:
      return undefined;
  }
}

function provideHover(doc, pos) {
  const sym = symbolAt(doc, pos);
  if (!sym) return undefined;
  const ctx = context(doc.getText(), doc.offsetAt(pos));
  if (ctx.inRust) return undefined;
  const idx = indexAll(doc);
  if (sym.kind === 'tag') {
    const found = lookup(sym, idx, ctx);
    if (found) return new vscode.Hover(md(found.doc));
    const el = schema.element(sym.name, ctx.inTag ? ctx.parent : ctx.grandparent) || schema.elements[sym.name];
    return el && new vscode.Hover(md(`**<${sym.name}>** ${el.doc}`));
  }
  if (sym.kind === 'attr') {
    const def = ctx.tag && attrDef({ ...ctx, attr: sym.name }, idx);
    return def && new vscode.Hover(md(`**${sym.name}**: ${def.doc}`));
  }
  const found = lookup(sym, idx, ctx);
  return found && new vscode.Hover(md(found.doc));
}

function provideDefinition(doc, pos) {
  const sym = symbolAt(doc, pos);
  if (!sym || sym.kind === 'attr') return undefined;
  if (sym.kind === 'file') {
    const file = resolveImport(doc.uri.fsPath, sym.name);
    return fs.existsSync(file) ? new vscode.Location(vscode.Uri.file(file), new vscode.Position(0, 0)) : undefined;
  }
  const idx = indexAll(doc);
  const ctx = context(doc.getText(), doc.offsetAt(pos));
  const found = lookup({ ...sym, name: sym.name.replace(/\.len$/, '') }, idx, ctx);
  if (!found || found.at === undefined) return undefined;
  if (path.resolve(found.file) === path.resolve(doc.uri.fsPath)) return new vscode.Location(doc.uri, doc.positionAt(found.at));
  return vscode.workspace.openTextDocument(found.file).then((d) => new vscode.Location(d.uri, d.positionAt(found.at)));
}

// ---------------------------------------------------------------- colors

function provideColors(doc) {
  const text = doc.getText();
  const out = [];
  for (const m of text.matchAll(/#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{4}|[0-9a-fA-F]{3})\b/g)) {
    const h = m[0].slice(1);
    const nib = (i) => parseInt(h[i] + h[i], 16) / 255;
    const byte = (i) => parseInt(h.slice(i, i + 2), 16) / 255;
    const c =
      h.length <= 4
        ? [nib(0), nib(1), nib(2), h.length === 4 ? nib(3) : 1]
        : [byte(0), byte(2), byte(4), h.length === 8 ? byte(6) : 1];
    const range = new vscode.Range(doc.positionAt(m.index), doc.positionAt(m.index + m[0].length));
    out.push(new vscode.ColorInformation(range, new vscode.Color(...c)));
  }
  return out;
}

function presentColor(color) {
  const hex = (v) => Math.round(v * 255).toString(16).padStart(2, '0');
  const rgb = `#${hex(color.red)}${hex(color.green)}${hex(color.blue)}`;
  return [new vscode.ColorPresentation(color.alpha < 1 ? rgb + hex(color.alpha) : rgb)];
}

// ---------------------------------------------------------------- outline

function provideSymbols(doc) {
  const idx = sortMethods(index(doc.getText(), doc.uri.fsPath));
  const S = vscode.SymbolKind;
  const sym = (name, detail, kind, at) => {
    const p = doc.positionAt(at);
    const r = new vscode.Range(p, p.translate(0, name.length));
    return new vscode.DocumentSymbol(name, detail || '', kind, r, r);
  };
  const group = (name, kind, children, at) => {
    if (!children.length) return [];
    const r = at === undefined ? children[0].range.union(children[children.length - 1].range) : sym(name, '', kind, at).range;
    const g = new vscode.DocumentSymbol(name, '', kind, r, at === undefined ? children[0].range : r);
    g.children = children;
    return [g];
  };
  const store = (s) => [
    ...idx.vars.filter((v) => v.store === s).map((v) => sym(v.name, v.rtype, S.Field, v.at)),
    ...idx.lists.filter((l) => l.store === s).map((l) => sym(l.name, `Vec<${l.item}> (max ${l.max})`, S.Array, l.at)),
    ...idx.getters.filter((g) => g.store === s).map((g) => sym(g.name, g.value, S.Function, g.at)),
    ...idx.actions.filter((a) => a.store === s).map((a) => sym(a.name, a.value, S.Method, a.at)),
  ];
  return [
    ...idx.imports.map((i) => sym(i.src, 'import', S.File, i.at)),
    ...idx.links.map((i) => sym(i.src, 'rscript', S.File, i.at)),
    ...idx.stores.flatMap((st) => group(`store ${st.name}`, S.Module, store(st.name), st.at)),
    ...group('style', S.Namespace, [
      ...idx.colors.map((t) => sym(`$${t.name}`, t.value, S.Constant, t.at)),
      ...idx.gradients.map((t) => sym(`$${t.name}`, t.value, S.Constant, t.at)),
      ...idx.shadows.map((t) => sym(`$${t.name}`, t.value, S.Constant, t.at)),
      ...idx.classes.map((c) => sym(c.name, 'class', S.Class, c.at)),
    ]),
    ...idx.components.map((c) => sym(`<${c.name}>`, c.props.map((p) => p.name).join(' '), S.Struct, c.at)),
    ...group('ids', S.Namespace, idx.ids.map((i) => sym(i.name, `<${i.tag}>`, S.Key, i.at))),
  ];
}

// ---------------------------------------------------------------- diagnostics

let output;
let warnedMissing = false;

/** The ruvi command: the setting, then the workspace's target/ build, then PATH. */
function command(doc) {
  const configured = vscode.workspace.getConfiguration('ruvi').get('path');
  if (configured) return configured;
  const dirs = new Set();
  const folder = vscode.workspace.getWorkspaceFolder(doc.uri);
  if (folder) dirs.add(folder.uri.fsPath);
  // Walk up from the file, for a .rui inside a crate of a larger workspace.
  let dir = path.dirname(doc.uri.fsPath);
  for (let i = 0; i < 8 && dir !== path.dirname(dir); i++, dir = path.dirname(dir)) dirs.add(dir);
  for (const d of dirs) {
    for (const profile of ['release', 'debug']) {
      const p = path.join(d, 'target', profile, process.platform === 'win32' ? 'ruvi.exe' : 'ruvi');
      if (fs.existsSync(p)) return p;
    }
  }
  return 'ruvi';
}

function check(doc, diagnostics) {
  if (doc.languageId !== 'rui' || !vscode.workspace.getConfiguration('ruvi').get('check', true)) return;
  const version = doc.version;
  const cmd = command(doc);
  const child = cp.spawn(cmd, ['check', '--stdin', doc.uri.fsPath], { stdio: ['pipe', 'pipe', 'pipe'] });
  let out = '';
  child.stdout.on('data', (d) => (out += d));
  child.on('error', (e) => {
    if (e.code === 'ENOENT' && !warnedMissing) {
      warnedMissing = true;
      output.appendLine(
        'The ruvi command is not found, so .rui errors are not shown in the editor. Install it with `cargo install ruvi-cli`, or set "ruvi.path".'
      );
    }
  });
  child.on('close', () => {
    if (doc.version !== version) return; // a newer check is on its way
    const list = [];
    for (const line of out.split('\n')) {
      const m = /^(.*):(\d+):(\d+): (error|warning): (.*)$/.exec(line);
      if (!m) continue;
      if (path.resolve(m[1]) !== path.resolve(doc.uri.fsPath)) {
        // In an imported file: report it on this file's imports.
        const imp = /<import\b|^[ \t]*import\s/m.exec(doc.getText());
        const at = imp ? doc.positionAt(imp.index + 1) : new vscode.Position(0, 0);
        const d = new vscode.Diagnostic(doc.getWordRangeAtPosition(at) || new vscode.Range(at, at), `${path.relative(path.dirname(doc.uri.fsPath), m[1])}:${m[2]}:${m[3]}: ${m[5]}`, vscode.DiagnosticSeverity.Error);
        d.source = 'ruvi';
        list.push(d);
        continue;
      }
      const pos = new vscode.Position(Math.max(0, +m[2] - 1), Math.max(0, +m[3] - 1));
      // Underline the element's name, or the word at the position.
      const range =
        doc.getWordRangeAtPosition(pos.translate(0, 1), /[A-Za-z][\w-]*/) ||
        doc.getWordRangeAtPosition(pos) ||
        new vscode.Range(pos, pos.translate(0, 1));
      const d = new vscode.Diagnostic(range, m[5], m[4] === 'error' ? vscode.DiagnosticSeverity.Error : vscode.DiagnosticSeverity.Warning);
      d.source = 'ruvi';
      list.push(d);
    }
    diagnostics.set(doc.uri, list);
  });
  child.stdin.on('error', () => {});
  child.stdin.end(doc.getText());
}

// ---------------------------------------------------------------- activation

function activate(context) {
  output = vscode.window.createOutputChannel('ruvi');
  const diagnostics = vscode.languages.createDiagnosticCollection('ruvi');
  const selector = { language: 'rui' };
  const timers = new Map();
  const schedule = (doc, delay) => {
    clearTimeout(timers.get(doc.uri.toString()));
    timers.set(doc.uri.toString(), setTimeout(() => check(doc, diagnostics), delay));
  };

  context.subscriptions.push(
    output,
    diagnostics,
    vscode.languages.registerCompletionItemProvider(selector, { provideCompletionItems: provideCompletion }, '<', ' ', '"', '$', '{', '.', '/', '@', ':', '('),
    vscode.languages.registerHoverProvider(selector, { provideHover }),
    vscode.languages.registerDefinitionProvider(selector, { provideDefinition }),
    vscode.languages.registerColorProvider(selector, {
      provideDocumentColors: provideColors,
      provideColorPresentations: presentColor,
    }),
    vscode.languages.registerDocumentSymbolProvider(selector, { provideDocumentSymbols: provideSymbols }),
    vscode.workspace.onDidOpenTextDocument((d) => schedule(d, 0)),
    vscode.workspace.onDidChangeTextDocument((e) => schedule(e.document, 300)),
    // A saved file may be imported by others: check every open .rui file.
    vscode.workspace.onDidSaveTextDocument(() => vscode.workspace.textDocuments.forEach((d) => schedule(d, 0))),
    vscode.workspace.onDidCloseTextDocument((d) => diagnostics.delete(d.uri))
  );
  vscode.workspace.textDocuments.forEach((d) => schedule(d, 0));
}

function deactivate() {}

module.exports = { activate, deactivate, index, indexAll, context, rustIndex };
