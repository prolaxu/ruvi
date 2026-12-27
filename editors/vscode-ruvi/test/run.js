// Tests the providers with a minimal stand-in for the VS Code API: node test/run.js
const Module = require('module');
const path = require('path');
const ext = path.join(__dirname, "..", "extension.js");
// Minimal vscode stand-in: just enough for the providers.
class Position { constructor(l, c) { this.line = l; this.character = c; } translate(dl, dc) { return new Position(this.line + dl, this.character + dc); } }
class Range { constructor(a, b) { this.start = a; this.end = b; } union(o) { return this; } }
const vscode = {
  Position, Range,
  Uri: { file: (f) => ({ fsPath: f }) },
  CompletionItem: class { constructor(label, kind) { this.label = label; this.kind = kind; } },
  CompletionItemKind: new Proxy({}, { get: (_, k) => k }),
  SymbolKind: new Proxy({}, { get: (_, k) => k }),
  MarkdownString: class { constructor(v) { this.value = v; } },
  SnippetString: class { constructor(v) { this.value = v; } },
  Hover: class { constructor(c) { this.contents = c; } },
  Location: class { constructor(u, p) { this.uri = u; this.pos = p; } },
  Color: class { constructor(r, g, b, a) { Object.assign(this, { red: r, green: g, blue: b, alpha: a }); } },
  ColorInformation: class { constructor(r, c) { this.range = r; this.color = c; } },
  ColorPresentation: class { constructor(l) { this.label = l; } },
  DocumentSymbol: class { constructor(n, d, k, r) { Object.assign(this, { name: n, detail: d, kind: k, range: r }); } },
};
const orig = Module._load;
Module._load = function (req, ...a) { return req === 'vscode' ? vscode : orig.call(this, req, ...a); };
const e = require(ext);
// expose internals via a second load trick: re-require file content
const src = require('fs').readFileSync(ext, 'utf8');
const m = new Module(ext); m.paths = Module._nodeModulePaths(path.dirname(ext)); m.filename = ext;
m._compile(src + '\nmodule.exports.__t = { provideCompletion, provideHover, provideDefinition, provideColors, provideSymbols, indexAll };', ext);
const t = m.exports.__t;

function doc(text) {
  const lines = text.split('\n');
  return {
    getText: () => text,
    uri: { fsPath: "/x/app.rui" },
    offsetAt: (p) => lines.slice(0, p.line).reduce((s, l) => s + l.length + 1, 0) + p.character,
    positionAt: (o) => { let l = 0; while (o > lines[l].length) { o -= lines[l].length + 1; l++; } return new Position(l, o); },
    lineAt: (l) => ({ text: lines[l] }),
  };
}
function at(text) { const i = text.indexOf('|'); const s = text.replace('|', ''); const d = doc(s); return [d, d.positionAt(i)]; }
const labels = (r) => (r || []).map((i) => i.label);
const first = (r) => [...(r || [])].sort((a, b) => (a.sortText || a.label).localeCompare(b.sortText || b.label))[0].label;

const base = `<rscript>
#[derive(ruvi::Store)]
pub struct Sys {
    pub status: String,
    pub load: f32,
    pub count: usize,
    pub accent: ruvi::Color,
    pub mode: &'static str,
    #[ruvi(max = 5)]
    pub procs: Vec<Proc>,
    secret: u8,
}

#[derive(ruvi::Item)]
pub struct Proc {
    pub name: String,
    pub cpu: f32,
}

impl Sys {
    pub fn hot(&self) -> bool { self.load > 80.0 }
    pub fn reset(&mut self) {}
    pub fn open(&mut self, index: usize) -> Result<(), String> { Ok(()) }
    pub fn on_error(&mut self, error: String) {}
}
</rscript>
<style>
<color name="surface" value="#1e293b"/>
<gradient name="brand" from="#000" to="#fff"/>
<shadow name="card" x="0" y="8" blur="24" color="#0006"/>
<class name="card" padding="16" bg="$surface"/>
</style>
`;
const comp = '<component name="stat-card" props="label value=0"><box/></component>';
// Props and events declared in Rust, like Vue's defineProps / defineEmits.
const sfcScript = `<rscript>
#[derive(ruvi::Props)]
pub struct Props {
    pub label: String,
    #[ruvi(default = "2")]
    pub size: f32,
}

#[derive(ruvi::Emits)]
pub enum Emits {
    Removed,
    ValueChanged,
}

#[derive(ruvi::Store)]
pub struct Chip {
    pub open: bool,
}
</rscript>
`;
const sfc = `<component name="chip">${sfcScript}<row/></component>`;
const sfcFile = sfcScript;
const cases = [
  ['top-level sections', '|', (r) => labels(r).join() === '<import>,<rscript>,<style>,<component>,<template>'],
  ['no completion in Rust', base.replace('pub load', 'pub l|oad'), (r) => r.length === 0],
  ['element in template', base + '<template><|', (r) => labels(r).includes('row') && !labels(r).includes('class')],
  ['element in style', '<style><|', (r) => labels(r).join() === 'color,gradient,shadow,class,theme,font,icons,defaults'],
  ['prefix of icons', '<style><icons |', (r) => ['src', 'prefix'].every((l) => labels(r).includes(l))],
  ['a font of the app', '<style><font name="title" src="a.ttf" /><font name="title" src="b.ttf" /></style><template><text class="font-|', (r) => labels(r).filter((l) => l === 'font-title').length === 1],
  ['modes of a theme', '<style><theme mode="|', (r) => ['dark', 'light', 'auto'].every((l) => labels(r).includes(l))],
  ['light of a color', '<style><color |', (r) => labels(r).includes('light')],
  ['after dark:', base + '<template><box class="dark:|', (r) => labels(r).includes('dark:bg-surface') && labels(r).includes('dark:hover:') && !labels(r).includes('dark:p-4') && !labels(r).includes('dark:text-sm')],
  ['after dark:hover:', base + '<template><box class="dark:hover:|', (r) => labels(r).includes('dark:hover:bg-surface') && !labels(r).includes('dark:hover:scale-105')],
  ['functions of the theme', base + '<template><text>{{ |', (r) => labels(r).includes('is_dark') && labels(r).includes('light-dark')],
  ['components offered', base + comp + '<template><col><|', (r) => labels(r).includes('stat-card') && labels(r).includes('row')],
  ['component props and fallthrough', base + comp + '<template><stat-card |', (r) => ['label', 'value', 'v-if', '@click', 'id'].every((l) => labels(r).includes(l))],
  ['props in expressions', base + '<component name="c" props="title tone"><text>{{ |', (r) => labels(r).includes('title') && labels(r).includes('tone')],
  ['file component props', '<template props="label"><text>{{ |', (r) => labels(r).includes('label')],
  ['store paths in {{ }}', base + '<template><text>{{ |', (r) => ['sys.status', 'sys.hot', 'sys.procs.len', 'sys', 'fixed', 'match'].every((l) => labels(r).includes(l)) && !labels(r).includes('sys.secret')],
  ['bound attr', base + '<template><box :bg="sys.hot ? $|', (r) => labels(r).includes('$surface')],
  ['bound colors rank colors first', base + '<template><text :color="|', (r) => first(r) === 'sys.accent'],
  ['bound width ranks numbers first', base + '<template><box :width="|', (r) => ['sys.count', 'sys.load', 'sys.procs.len'].includes(first(r))],
  ['v-if values', base + '<template><box v-if="|', (r) => first(r) === 'sys.hot'],
  [':attr names', base + '<template><box :|', (r) => labels(r).includes(':bg') && labels(r).includes(':width') && !labels(r).includes(':id')],
  ['@event names', base + '<template><box @|', (r) => ['@click', '@submit', '@change', '@drag', '@drag.parent', '@contextmenu', '@keydown.enter'].every((l) => labels(r).includes(l)) && labels(r).every((l) => l.startsWith('@'))],
  ['attrs of box', base + '<template><box pad|', (r) => ['padding', 'hover-bg', 'v-if', 'v-for', '@click', 'v-model'].every((l) => labels(r).includes(l)) && !labels(r).includes('size')],
  ['present attrs left out', base + '<template><box v-if="x" |', (r) => !labels(r).includes('v-if')],
  ['attrs of text', base + '<template><text |', (r) => labels(r).includes('weight') && !labels(r).includes('padding')],
  ['window attrs', '<template |', (r) => ['title', 'width', 'focus-color', 'props'].every((l) => labels(r).includes(l))],
  ['actions', base + '<template><box @click="|', (r) => labels(r).join() === 'sys.reset,sys.open(i)'],
  ['index action uses the alias index', base + '<template><row v-for="(p, n) in sys.procs" @click="|', (r) => labels(r).includes('sys.open(n)')],
  ['v-model offers String fields', base + '<template><box v-model="|', (r) => labels(r).join() === 'sys.status'],
  ['v-model with a name offers every field', base + '<template><stat-card v-model:label="|', (r) => ['sys.status', 'sys.load'].every((l) => labels(r).includes(l))],
  ['events with a value', '<component name="pick"><rscript>\n#[derive(ruvi::Emits)]\npub enum Emits { Picked(i32), Closed }\n</rscript><row/></component>' + base + '<template><pick |', (r) => labels(r).includes('@picked') && labels(r).includes('@closed')],
  ['v-for lists', base + '<template><row v-for="p in |', (r) => labels(r).join() === 'sys.procs'],
  ['v-for snippet', base + '<template><row v-for="|', (r) => labels(r).join() === '(proc, i) in sys.procs'],
  ['v-for alias fields', base + '<template><row v-for="(p, i) in sys.procs"><text>{{ |', (r) => ['p.name', 'p.cpu', 'i'].every((l) => labels(r).includes(l))],
  ['alias on its own element', base + '<template><row v-for="p in sys.procs" :bg="|', (r) => labels(r).includes('p.cpu')],
  ['no alias outside', base + '<template><row v-for="p in sys.procs"/><text>{{ p|', (r) => !labels(r).some((l) => l.startsWith('p.'))],
  ['align values', base + '<template><row align="|', (r) => labels(r).join() === 'start,center,end,stretch,baseline'],
  ['bg tokens', base + '<template><box bg="$|', (r) => labels(r).join() === 'surface,brand'],
  ['shadow tokens', base + '<template><box shadow="$|', (r) => labels(r).join() === 'card'],
  ['class names first', base + '<template><box class="|', (r) => first(r) === 'card'],
  ['built-in imports', '<import src="|', (r) => labels(r).includes('ruvi:kit') && labels(r).includes('ruvi:theme')],
  ['class: named and utilities', base + '<template><box class="|', (r) => labels(r).includes('card') && labels(r).includes('p-4') && labels(r).includes('bg-surface') && labels(r).includes('hover:') && labels(r).includes('md:')],
  ['utility detail', base + '<template><box class="p|', (r) => (r.find((i) => i.label === 'p-4') || {}).detail === 'padding="16"'],
  ['token-aware utilities', base + '<template><box class="card bg-|', (r) => ['bg-surface', 'bg-brand', 'text-surface', 'border-surface', 'shadow-card'].every((l) => labels(r).includes(l))],
  ['after hover:', base + '<template><box class="hover:|', (r) => labels(r).includes('hover:bg-surface') && labels(r).includes('hover:scale-105') && !labels(r).includes('hover:p-4')],
  ['after md:', base + '<template><box class="md:|', (r) => labels(r).includes('md:flex-row') && labels(r).includes('md:hover:') && !labels(r).includes('md:card')],
  ['after md:hover:', base + '<template><box class="md:hover:|', (r) => labels(r).includes('md:hover:bg-surface')],
  ['focus: in a text field', base + '<template><box v-model="sys.status" class="focus:|', (r) => labels(r).includes('focus:bg-surface')],
  ['apply on a class', '<style><color name="line" value="#fff"/><class name="c" apply="border-|', (r) => labels(r).includes('border-line') && !labels(r).includes('c')],
  ['kit tokens in utilities', '<import src="ruvi:kit"/><template><box class="bg-|', (r) => labels(r).includes('bg-accent') && labels(r).includes('bg-surface-2')],
  ['kit components', '<import src="ruvi:kit"/><template><col><|', (r) => ['input', 'btn', 'card', 'item', 'scroll', 'img'].every((l) => labels(r).includes(l))],
  ['props and events from Rust', sfc + '<template><col><chip |', (r) => ['label', 'size', '@removed', '@value-changed'].every((l) => labels(r).includes(l))],
  ['props and own state inside', sfcFile + '<template><text>{{ |', (r) => ['label', 'size', 'open'].every((l) => labels(r).includes(l)) && !labels(r).includes('chip')],
  ['kit names in an import', '<rscript>\nimport { b| } from "ruvi:kit";\n</rscript>', (r) => labels(r).includes('btn') && labels(r).includes('checkbox') && !labels(r).includes('buttons')],
  ['files in an import', '<rscript>\nimport "|', (r) => labels(r).includes('ruvi:kit')],
  ['nothing in other Rust', '<rscript>\nlet a = |', (r) => labels(r).length === 0],
  ['a component imported in a script', '<rscript>\nimport { btn } from "ruvi:kit";\n</rscript>\n<template><|', (r) => labels(r).includes('btn') && !labels(r).includes('checkbox')],
  ['several lines, Vue names', '<rscript>\nimport {\n  Checkbox,\n  btn,\n} from "ruvi:kit"\n</rscript>\n<template><|', (r) => labels(r).includes('btn') && labels(r).includes('checkbox')],
];
let fail = 0;
for (const [name, text, ok] of cases) {
  const [d, p] = at(text);
  const r = t.provideCompletion(d, p);
  const pass = ok(r);
  if (!pass) fail++;
  console.log(`${pass ? 'ok  ' : 'FAIL'} completion: ${name}${pass ? '' : ' -> ' + JSON.stringify(labels(r))}`);
}
const hov = (text) => { const [d, p] = at(text); const h = t.provideHover(d, p); return h && h.contents.value; };
const hc = [
  ['token', base + '<template><box bg="$surf|ace"/>', /color `#1e293b`/],
  ['field', base + '<template><text>{{ sys.sta|tus }}</text>', /`String` field of store `sys`/],
  ['getter in a bound attr', base + '<template><box v-if="sys.h|ot"/>', /getter `fn hot\(&self\) -> bool`/],
  ['action', base + '<template><box @click="sys.re|set"/>', /action `fn reset\(&mut self\)`/],
  ['keyword', base + '<template><box v-if="no|t x"/>', /opposite/],
  ['component tag', base + '<component name="chip" props="label on=x"><box/></component><template><ch|ip label="a"/>', /component.*label.*on=x/s],
  ['attr', base + '<template><box radi|us="4"/>', /Corner radius/],
  ['directive', base + '<template><box v-f|or="p in sys.procs"/>', /Repeats/],
  ['event attr', base + '<template><box @cli|ck="sys.reset"/>', /store action/],
  ['bound attr name', base + '<template><box :b|g="x"/>', /Background/],
  ['tag', base + '<templ|ate>', /layout/],
  ['alias field', base + '<template><row v-for="p in sys.procs"><text>{{ p.cp|u }}</text>', /`f32` of each `sys.procs` item/],
  ['function', base + '<template><text>{{ byt|es(sys.load) }}</text>', /bytes\(n\) -> string/],
  ['utility', base + '<template><box class="card p|x-4 rounded-xl"/>', /padding="16"`.*left and right/],
  ['utility of the grid', base + '<template><box class="max-md:col-s|pan-6"/>', /span="6"`.*less than 768/],
  ['utility of a corner', base + '<template><box class="rounded-|tl-xl"/>', /top left.*12/],
  ['utility with variants', base + '<template><box class="md:hover:bg-sur|face"/>', /hover-bg="\$surface"`.*768/],
  ['named class in a list', base + '<template><box class="p-4 ca|rd"/>', /class card/],
  ['opacity', base + '<template><box class="bg-surface/5|0"/>', /\$surface at 50%/],
];
for (const [name, text, re] of hc) { const v = hov(text); const pass = re.test(v || ''); if (!pass) fail++; console.log(`${pass ? 'ok  ' : 'FAIL'} hover: ${name}${pass ? '' : ' -> ' + v}`); }
{
  const [d, p] = at(base + '<template><box class="ca|rd"/>');
  const loc = t.provideDefinition(d, p);
  const pass = loc && loc.pos.line === base.split('\n').findIndex((l) => l.includes('class name="card"'));
  if (!pass) fail++;
  console.log(`${pass ? 'ok  ' : 'FAIL'} definition: class -> line ${loc && loc.pos.line}`);
}
{
  const [d, p] = at(base + '<template><text>{{ sys.lo|ad }}</text>');
  const loc = t.provideDefinition(d, p);
  const pass = loc && loc.pos.line === 4;
  if (!pass) fail++;
  console.log(`${pass ? 'ok  ' : 'FAIL'} definition: store field -> line ${loc && loc.pos.line}`);
}
for (const [name, text, file] of [
  ['an imported component', '<rscript>\nimport { btn, check|box } from "ruvi:kit";\n</rscript>', 'inputs/checkbox.rui'],
  ['where it is from', '<rscript>\nimport btn from "ruvi:kit/butt|ons/btn";\n</rscript>', 'buttons/btn.rui'],
]) {
  const [d, p] = at(text);
  const loc = t.provideDefinition(d, p);
  const pass = loc && String(loc.uri.fsPath).endsWith(path.join(...file.split('/')));
  if (!pass) fail++;
  console.log(`${pass ? 'ok  ' : 'FAIL'} definition: ${name} -> ${loc && loc.uri.fsPath}`);
}
{ const c = t.provideColors(doc(base)); const pass = c.length === 4 && Math.abs(c[3].color.alpha - 0.4) < 0.01; if (!pass) fail++; console.log(`${pass ? 'ok  ' : 'FAIL'} colors: ${c.length} found`); }
{
  const s = t.provideSymbols(doc(base + comp + '<template><box id="save"/></template>'));
  const names = s.map((g) => g.name).join();
  const store = s.find((g) => g.name === 'store sys');
  const kids = store ? store.children.map((c) => c.name).join() : '';
  const pass = names === 'store sys,style,<stat-card>,ids' && kids === 'status,load,count,accent,mode,procs,hot,reset,open';
  if (!pass) fail++;
  console.log(`${pass ? 'ok  ' : 'FAIL'} outline: ${names} / ${kids}`);
}
// Real files: the index must find everything, across imports and linked Rust.
const ex = (...p) => path.join(__dirname, '..', '..', '..', 'examples', ...p);
for (const [file, check] of [
  [ex('rs-process-manager', 'ui', 'app.rui'), (a) => a.stores.length === 3 && a.components.length >= 8 && a.colors.length === 14 && a.lists.some((l) => l.path === 'table.procs' && l.fields.some((f) => f.name === 'cpu')) && a.getters.some((g) => g.path === 'table.count')],
  [ex('notes', 'ui', 'app.rui'), (a) => a.stores.some((s) => s.name === 'notes') && a.actions.some((x) => x.path === 'notes.open' && x.index && x.fallible) && a.components.some((c) => c.name === 'input')],
  [ex('counter', 'ui', 'app.rui'), (a) => a.stores.length === 1 && a.components.some((c) => c.name === 'action-button') && a.lists.some((l) => l.path === 'counter.steps')],
]) {
  const d = doc(require('fs').readFileSync(file, 'utf8'));
  d.uri = { fsPath: file };
  const all = t.indexAll(d);
  const pass = check(all);
  if (!pass) fail++;
  console.log(`${pass ? 'ok  ' : 'FAIL'} index ${path.basename(path.dirname(path.dirname(file)))}: ${all.stores.length} stores, ${all.components.length} components, ${all.colors.length} colors, ${all.vars.length} fields, ${all.getters.length} getters, ${all.actions.length} actions`);
}
{
  // `@/...` is the project's ui folder, from any file in it.
  const file = ex('counter', 'tests', 'ui', 'x.rui');
  const at2 = (text) => { const [d, p] = at(text); d.uri = { fsPath: file }; return [d, p]; };
  const [d] = at2('<rscript>\nimport stat from "@/components/stat.rui";\n</rscript>|');
  const [c, p] = at2('<rscript>\nimport "|');
  const [n, q] = at2('<rscript>\nimport { | } from "@/components";\n</rscript>');
  const [g, r] = at2('<rscript>\nimport st|at from "@/components/stat.rui";');
  const loc = t.provideDefinition(g, r);
  const pass = t.indexAll(d).components.some((x) => x.name === 'stat')
    && labels(t.provideCompletion(c, p)).includes('@/components/stat.rui')
    && labels(t.provideCompletion(n, q)).includes('panel')
    && loc && loc.uri.fsPath === ex('counter', 'ui', 'components', 'stat.rui');
  if (!pass) fail++;
  console.log(`${pass ? 'ok  ' : 'FAIL'} imports from @/`);
}
{
  // Stores in stores, and structs in items.
  const src = `<rscript>
#[derive(ruvi::Store)]
pub struct App { pub title: String, pub player: Player }
#[derive(ruvi::Store)]
pub struct Player { pub volume: i32, pub queue: Vec<Song> }
impl Player { pub fn next(&mut self) {} pub fn loud(&self) -> bool { true } }
#[derive(ruvi::Item)]
pub struct Song { pub name: String, pub by: Person }
#[derive(ruvi::Item)]
pub struct Person { pub name: String }
</rscript>`;
  const a = t.indexAll(doc(src));
  const paths = (k) => a[k].map((x) => x.path || x.name).join();
  const pass = paths('stores') === 'app,app.player' && paths('vars') === 'app.title,app.player.volume'
    && paths('lists') === 'app.player.queue' && a.lists[0].fields.map((f) => f.name).join() === 'name,by.name'
    && paths('getters') === 'app.player.loud' && paths('actions') === 'app.player.next';
  if (!pass) fail++;
  console.log(`${pass ? 'ok  ' : 'FAIL'} stores in stores: ${paths('stores')} / ${paths('vars')} / ${paths('lists')}`);
}
{
  // Named slots: in a component, and where it is used.
  const part = '<component name="frame" props="title"><box><slot name="top-bar"/><slot name="foot"/><slot/></box></component>';
  const has = (text, ...want) => { const [d, p] = at(text); const got = labels(t.provideCompletion(d, p)); return want.every((w) => got.includes(w)); };
  const none = (text, not) => { const [d, p] = at(text); return !labels(t.provideCompletion(d, p)).includes(not); };
  const use = `${part}<template><col><frame title="a">`;
  const pass = has(`${use}<|`, 'template #top-bar', 'template #foot', 'row')
    && has(`${use}<template #|`, '#top-bar', '#foot')
    && none(`${use}<template #|`, '#default')
    && has('<component name="frame"><box><text v-if="$|" /><slot name="top-bar"/><slot name="foot"/></box></component>', '$slots.foot', "$slots['top-bar']")
    && has('<component name="frame"><box><slot |', 'name');
  if (!pass) fail++;
  console.log(`${pass ? 'ok  ' : 'FAIL'} named slots`);
}
process.exit(fail ? 1 : 0);
