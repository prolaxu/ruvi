const M = (process.argv[2] || '/usr/share/cursor/resources/app/node_modules') + '/';
const fs = require('fs');
const tm = require(M + 'vscode-textmate');
const onig = require(M + 'vscode-oniguruma');
// Tokenizes sample lines with the TextMate engine VS Code and Cursor use: node test/grammar.js [node_modules dir]
const grammarPath = require('path').join(__dirname, '..', 'syntaxes', 'rui.tmLanguage.json');
(async () => {
  await onig.loadWASM(fs.readFileSync(M + 'vscode-oniguruma/release/onig.wasm').buffer);
  const reg = new tm.Registry({
    onigLib: Promise.resolve({ createOnigScanner: (s) => new onig.OnigScanner(s), createOnigString: (s) => new onig.OnigString(s) }),
    loadGrammar: async (scope) => {
      if (scope === 'source.rui') return tm.parseRawGrammar(fs.readFileSync(grammarPath, 'utf8'), grammarPath);
      // Embedded Rust: the editor's own grammar, if it is there.
      const rust = M + '../extensions/rust/syntaxes/rust.tmLanguage.json';
      return scope === 'source.rust' && fs.existsSync(rust) ? tm.parseRawGrammar(fs.readFileSync(rust, 'utf8'), rust) : null;
    },
  });
  const g = await reg.loadGrammar('source.rui');
  const lines = [
    `<rscript>`,
    `pub fn open(&mut self, index: usize) { self.all.len(); }`,
    `import { btn, todo-item } from "ruvi:kit";`,
    `pub fn open(&mut self) {}`,
    `</rscript>`,
    `<box @click="notes.open(i)" v-if="count != 0 and not busy" :bg="x > 80 ? $danger : #ffffff0a" v-else autofocus>`,
    `<text>Load {{ fixed(sys.cpu, 1) }}% {{ p.name }} {{ notes.all.len }}</text>`,
    `<row v-for="(p, i) in table.procs" v-model="notes.title" class="card" />`,
    `<picker v-model:title="notes.title" @picked="notes.open($event)" />`,
    `<chip label="All" :on="!table.only_mine" />`,
    `<template #row="{ item }">`,
    `<text v-if="$slots.foot" />`,
    `<text :color="n % 2 == 0 ? 'even' : 'odd'" />`,
    `<rscript src="stores.rs" />`,
    `<template title="x">`,
    `<box class="card p-4 md:flex-row hover:bg-surface h-[18]" :class="{ 'bg-accent': on }" />`,
  ];
  let state = tm.INITIAL;
  for (const line of lines) {
    const r = g.tokenizeLine(line, state);
    state = r.ruleStack;
    const want = (needle, scope) => {
      const all = r.tokens.filter((t) => line.slice(t.startIndex, t.endIndex).trim() === needle);
      const t = all.find((t) => t.scopes.some((s) => s.startsWith(scope))) || all[0];
      const ok = t && t.scopes.some((s) => s.startsWith(scope));
      console.log(`${ok ? 'ok  ' : 'FAIL'} ${JSON.stringify(needle)} -> ${t ? t.scopes[t.scopes.length - 1] : 'not a token'}`);
      if (!ok) process.exitCode = 1;
    };
    if (line === '<rscript>') {
      want('rscript', 'entity.name.tag.structure');
    } else if (line.startsWith('import')) {
      want('import', 'keyword.control.import'); want('from', 'keyword.control.from'); want('todo-item', 'support.class.component'); want('"ruvi:kit"', 'string.quoted');
    } else if (line.startsWith('pub fn')) {
      want('fn', 'source.rust'); want('self', 'source.rust');
    } else if (line === '</rscript>') {
      want('rscript', 'entity.name.tag.structure');
    } else if (line.startsWith('<box @')) {
      want('click', 'entity.other.attribute-name.event'); want('open', 'entity.name.function'); want('v-if', 'keyword.control.conditional');
      want('and', 'keyword.operator.logical'); want('not', 'keyword.operator.logical'); want('danger', 'support.constant.token');
      want('#ffffff0a', 'constant.other.color'); want('?', 'keyword.operator.ternary'); want('count', 'variable.other');
      want('bg', 'entity.other.attribute-name.bound'); want('v-else', 'keyword.control.conditional'); want('autofocus', 'entity.other.attribute-name');
    } else if (line.startsWith('<text>')) {
      want('{{', 'punctuation.section.embedded'); want('fixed', 'support.function.builtin'); want('len', 'support.function'); want('name', 'variable.other.property');
    } else if (line.startsWith('<row')) {
      want('v-for', 'keyword.control.loop'); want('in', 'keyword.control.in'); want('v-model', 'keyword.other.model'); want('card', 'entity.name.type');
    } else if (line.startsWith('<picker')) {
      want('v-model:title', 'keyword.other.model'); want('picked', 'entity.other.attribute-name.event');
    } else if (line.startsWith('<chip')) {
      want('chip', 'support.class.component'); want('on', 'entity.other.attribute-name.bound');
    } else if (line.startsWith('<template #')) {
      want('#row', 'entity.other.attribute-name.slot'); want('item', 'variable.other');
    } else if (line.startsWith('<text v-if')) {
      want('$slots', 'variable.language.slots');
    } else if (line.startsWith('<text :color')) {
      want("'even'", 'string.quoted.single'); want('%', 'keyword.operator.arithmetic');
    } else if (line.startsWith('<rscript src')) {
      want('rscript', 'entity.name.tag.structure'); want('src', 'entity.other.attribute-name');
    } else if (line.startsWith('<box class')) {
      want('md', 'keyword.other.variant'); want('hover', 'keyword.other.variant'); want('card p-4', 'entity.name.type.class'); want('[18]', 'constant.numeric.arbitrary');
    } else {
      want('template', 'entity.name.tag.structure');
    }
  }
})();
