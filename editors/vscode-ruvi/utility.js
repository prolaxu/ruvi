// Tailwind-style utility classes, for completion and hover. A port of
// crates/ruvi-build/src/utility.rs: keep the two in step (ruvi check reports
// the real errors).
'use strict';

const BREAKPOINTS = { sm: 640, md: 768, lg: 1024, xl: 1280, '2xl': 1536 };
const UNIT = 4;
const RADII = { none: 0, sm: 2, '': 4, md: 6, lg: 8, xl: 12, '2xl': 16, '3xl': 24, full: 9999 };
const TEXT_SIZES = { xs: 12, sm: 14, base: 16, lg: 18, xl: 20, '2xl': 24, '3xl': 30, '4xl': 36, '5xl': 48, '6xl': 60, '7xl': 72 };
const WEIGHTS = { thin: '100', extralight: '200', light: '300', normal: 'normal', medium: 'medium', semibold: 'semibold', bold: 'bold', extrabold: '800', black: '900' };
const MAX_WIDTHS = { xs: 320, sm: 384, md: 448, lg: 512, xl: 576, '2xl': 672, '3xl': 768, '4xl': 896, '5xl': 1024, '6xl': 1152, '7xl': 1280 };
const MODES = ['dark', 'light'];
/** What a window has to be like: `md`, `max-md`, `min-[900px]`, `landscape`. */
function windows(v) {
  if (v === 'landscape') return 'is wider than it is tall';
  if (v === 'portrait') return 'is taller than it is wide';
  const m = /^(max-|min-)?(?:\[(\d+(?:\.\d+)?)(?:px)?\]|(\w+))$/.exec(v);
  const w = m && (m[2] !== undefined ? m[1] && +m[2] : m[1] !== 'min-' && BREAKPOINTS[m[3]]);
  if (!w) return undefined;
  return m[1] === 'max-' ? `is less than ${w} px wide` : `is at least ${w} px wide`;
}
const VARIANTS = ['hover', 'press', 'active', 'focus', 'disabled', '*', 'landscape', 'portrait', ...MODES, ...Object.keys(BREAKPOINTS), ...Object.keys(BREAKPOINTS).map((b) => `max-${b}`)];
const TRACKING = ['tighter', 'tight', 'normal', 'wide', 'wider', 'widest'];
const LEADINGS = { none: 1, tight: 1.25, snug: 1.375, normal: 1.5, relaxed: 1.625, loose: 2 };
const CORNERS = { t: 'top', r: 'right', b: 'bottom', l: 'left', tl: 'top left', tr: 'top right', br: 'bottom right', bl: 'bottom left' };
const CURSORS = ['default', 'pointer', 'text', 'wait', 'progress', 'help', 'move', 'grab', 'grabbing', 'crosshair', 'not-allowed', 'no-drop', 'copy', 'cell', 'context-menu', 'vertical-text', 'all-scroll', 'col-resize', 'row-resize', 'ew-resize', 'ns-resize', 'nesw-resize', 'nwse-resize', 'zoom-in', 'zoom-out'];

const num = (v) => String(Math.round(v * 1000) / 1000);
const arbitrary = (s) => (/^\[.*\]$/.test(s) ? s.slice(1, -1) : undefined);

/** `4` -> 16, `0.5` -> 2, `px` -> 1, `[13]` -> 13. */
function space(s) {
  if (s === 'px') return 1;
  const a = arbitrary(s);
  if (a !== undefined) return isFinite(+a) && a !== '' ? +a : undefined;
  if (s === '' || !isFinite(+s) || +s < 0) return undefined;
  return +s * UNIT;
}

/** A color utility value as an attribute value; tokens: { colors: Set, gradients: Set }. */
function color(s, t, fills) {
  if (s === 'transparent') return 'transparent';
  const a = arbitrary(s);
  if (a !== undefined) return /^#(?:[0-9a-f]{3,4}|[0-9a-f]{6}|[0-9a-f]{8})$/i.test(a) ? a : undefined;
  let [name, alpha] = s.split('/');
  if (alpha !== undefined && !(isFinite(+alpha) && +alpha >= 0 && +alpha <= 100)) return undefined;
  const builtin = name === 'white' || name === 'black';
  if (builtin || t.colors.has(name)) {
    if (alpha === undefined) return builtin ? (name === 'white' ? '#ffffffff' : '#000000ff') : `$${name}`;
    return `${builtin ? name : `$${name}`} at ${alpha}%`;
  }
  if (fills && alpha === undefined && t.gradients.has(name)) return `$${name}`;
  return undefined;
}

function shadow(s, t) {
  if (s === 'none') return 'none';
  const n = s || 'card';
  return t.shadows.has(n) ? `$${n}` : undefined;
}

const scale = (n) => {
  const v = +(arbitrary(n) ?? n);
  return v > 0 ? num(v / 100) : undefined;
};

const SIDE_NAMES = { '': '', x: ' left and right', y: ' top and bottom', t: ' top', r: ' right', b: ' bottom', l: ' left' };

/** What utility `u` sets: `{ attrs: [[name, value]], note }`, or undefined if it isn't one. */
function expand(u, t) {
  let note = '';
  let body = u;
  const i = u.indexOf(':');
  let variant;
  if (i >= 0) {
    variant = u.slice(0, i);
    body = u.slice(i + 1);
    if (windows(variant)) {
      note = ` when the window ${windows(variant)}`;
      const inner = expand(body, t);
      return inner && { attrs: inner.attrs, note: inner.note + note };
    }
  }
  if (MODES.includes(variant)) {
    // Only colors differ between the modes.
    const inner = /(?:^|:)(?:bg|text|border|shadow|ripple)(?:-|$)/.test(body) && expand(body, t);
    return inner ? { attrs: inner.attrs, note: `${inner.note} in ${variant} mode` } : undefined;
  }
  const one = (k, v) => (v === undefined ? undefined : { attrs: [[k, v]], note });
  if (variant === 'hover') {
    let m;
    if ((m = /^bg-(.+)$/.exec(body))) return one('hover-bg', color(m[1], t, true));
    if ((m = /^border-(.+)$/.exec(body))) return one('hover-border', color(m[1], t, false));
    if ((m = /^text-(.+)$/.exec(body))) return one('hover-text', color(m[1], t, false));
    if ((m = /^opacity-(\d+)$/.exec(body))) return one('hover-opacity', num(+m[1] / 100));
    if ((m = /^shadow-(.*)$/.exec(body))) return one('hover-shadow', shadow(m[1], t));
    if ((m = /^scale-(.+)$/.exec(body))) return one('hover-scale', scale(m[1]));
    if ((m = /^lift-(.+)$/.exec(body))) return one('hover-lift', isFinite(+m[1]) ? num(+m[1]) : undefined);
    if ((m = /^-translate-y-(.+)$/.exec(body))) return one('hover-lift', space(m[1]) === undefined ? undefined : num(space(m[1])));
    return undefined;
  }
  if (variant === 'press' || variant === 'active') {
    let m;
    if ((m = /^bg-(.+)$/.exec(body))) return one('press-bg', color(m[1], t, true));
    if ((m = /^scale-(.+)$/.exec(body))) return one('press-scale', scale(m[1]));
    return undefined;
  }
  if (variant === 'focus') {
    const m = /^bg-(.+)$/.exec(body);
    const c = m && color(m[1], t, true);
    return c && { attrs: [['bg', c]], note: ' while its text field has the keyboard' };
  }
  if (variant === 'disabled') {
    const inner = expand(body, t);
    return inner && { attrs: inner.attrs, note: `${inner.note} while it is disabled` };
  }
  if (variant === '*') {
    const r = /^rounded(?:-|$)/.test(body) && expand(body, t);
    return r ? { attrs: [['child-radius', r.attrs[0][1]]], note: '' } : undefined;
  }
  if (variant !== undefined) return undefined;

  const one2 = more(body, t);
  if (one2) return { attrs: one2, note };
  const dash = body.indexOf('-');
  const head = dash < 0 ? body : body.slice(0, dash);
  const rest = dash < 0 ? '' : body.slice(dash + 1);
  for (const [letter, key] of [['p', 'padding'], ['m', 'margin']]) {
    if (head[0] === letter && head.length <= 2 && rest && SIDE_NAMES[head.slice(1)] !== undefined) {
      const v = space(rest);
      return v === undefined ? undefined : { attrs: [[key, num(v)]], note: SIDE_NAMES[head.slice(1)] ? ` (${SIDE_NAMES[head.slice(1)].trim()})` : '' };
    }
  }
  const sp = (k, n) => (space(n) === undefined ? undefined : one(k, num(space(n))));
  if (head === 'gap') return sp('gap', rest);
  if (body === 'w-full') return one('width', 'fill');
  if (body === 'w-fit') return one('width', 'fit');
  if (body === 'h-full') return one('height', 'fill');
  if (body === 'h-screen') return one('height', 'screen');
  if ((head === 'w' || head === 'h') && rest.includes('/')) {
    const [a, b] = rest.split('/').map(Number);
    return b > 0 && isFinite(a) ? one(head === 'w' ? 'width' : 'height', `${num((a / b) * 100)}%`) : undefined;
  }
  if (head === 'left' || head === 'top') return sp(head, rest);
  if (head === 'w') return sp('width', rest);
  if (head === 'h') return sp('height', rest);
  if (head === 'min' || head === 'max') {
    const [axis, ...n] = rest.split('-');
    const v = n.join('-');
    const key = { 'min-w': 'min-width', 'max-w': 'max-width', 'min-h': 'min-height', 'max-h': 'max-height' }[`${head}-${axis}`];
    if (!key) return undefined;
    if (key === 'max-height' && v === 'screen') return one(key, 'screen');
    if (key === 'max-width' && MAX_WIDTHS[v] !== undefined) return one(key, num(MAX_WIDTHS[v]));
    return sp(key, v);
  }
  if (head === 'opacity') return rest !== '' && +rest >= 0 && +rest <= 100 ? one('opacity', num(+rest / 100)) : undefined;
  if (head === 'animate' && ['spin', 'pulse', 'beat', 'stretch', 'ping', 'timeout', 'none'].includes(rest)) return one('animate', rest);
  if (head === 'animate' && /^delay-\[?\d+\]?$/.test(rest)) return one('animate-delay', rest.replace(/\D/g, ''));
  if (body === 'flex-wrap') return one('wrap', 'true');
  if (head === 'justify' && ['start', 'center', 'end', 'between'].includes(rest)) return one('justify', rest);
  if (head === 'items' && ['start', 'center', 'end'].includes(rest)) return one('align', rest);
  if (head === 'rounded') {
    const r = RADII[rest] ?? (arbitrary(rest) !== undefined && isFinite(+arbitrary(rest)) ? +arbitrary(rest) : undefined);
    return r === undefined ? undefined : one('radius', num(r));
  }
  if (head === 'bg') return one('bg', color(rest, t, true));
  if (head === 'shadow') return one('shadow', shadow(rest, t));
  if (head === 'border') {
    if (rest === '') return { attrs: [['border', '1 (color from the class, else a thin line)']], note };
    const w = isFinite(+rest) && rest !== '' ? +rest : arbitrary(rest) !== undefined ? +arbitrary(rest) : NaN;
    if (isFinite(w)) return { attrs: [['border', `${num(w)} (width)`]], note };
    const c = color(rest, t, false);
    return c && { attrs: [['border', `${c} (color)`]], note };
  }
  if (head === 'overflow') return ['hidden', 'visible'].includes(rest) ? one('overflow', rest) : undefined;
  if (head === 'whitespace') return rest === 'nowrap' ? one('wrap', 'false') : rest === 'normal' ? one('wrap', 'true') : undefined;
  if (body === 'text-center' || body === 'text-left') return one('text-align', rest);
  if (head === 'text') {
    if (TEXT_SIZES[rest] !== undefined) return one('size', num(TEXT_SIZES[rest]));
    const a = arbitrary(rest);
    if (a !== undefined && isFinite(+a)) return one('size', num(+a));
    return one('color', color(rest, t, false));
  }
  if (body === 'truncate') return one('wrap', 'cut');
  if (body === 'font-mono' || body === 'font-sans' || (head === 'font' && t.fonts?.has(rest))) return one('font', rest);
  if (head === 'font') return one('weight', WEIGHTS[rest]);
  if (body === 'transition') return one('transition', '150');
  if ((head === 'duration' || head === 'transition') && rest && isFinite(+rest)) return one('transition', num(+rest));
  if (body === 'ripple') return one('ripple', 'true');
  if (body === 'ripple-none') return one('ripple', 'none');
  if (head === 'ripple') return one('ripple', color(rest, t, false));
  if (body === 'flex-row') return one('dir', 'row');
  if (body === 'flex-col') return one('dir', 'col');
  if (body === 'hidden') return one('hidden', 'true');
  if (body === 'block' || body === 'flex') return one('hidden', 'false');
  return undefined;
}

/** The grid, places, lines and text: the attributes of utility `u`. */
function more(u, t) {
  const whole = (n, from, to) => (/^\d+$/.test(n) && +n >= from && +n <= to ? String(+n) : undefined);
  const px = (n) => (space(n) === undefined ? undefined : num(space(n)));
  const width = (n) => { const w = +(arbitrary(n) ?? n); return n !== '' && w >= 0 ? num(w) : undefined; };
  const rules = [
    [/^grid$/, () => ['dir', 'grid']],
    [/^grid-cols-(\d+)$/, (n) => ['cols', whole(n, 1, 24)]],
    [/^grid-cols-\[(.+)\]$/, (v) => ['cols', v.replace(/[_,]/g, ' ')]],
    [/^grid-fit-(.+)$/, (n) => ['min-col', px(n)]],
    [/^col-span-full$/, () => ['span', 'full']],
    [/^col-span-(\d+)$/, (n) => ['span', whole(n, 1, 24)]],
    [/^col-start-(\d+)$/, (n) => ['col-start', whole(n, 1, 24)]],
    [/^(?:col-)?offset-(\d+)$/, (n) => ['col-offset', whole(n, 0, 24)]],
    [/^row-span-(\d+)$/, (n) => ['row-span', whole(n, 1, 24)]],
    [/^order-(first|last|none)$/, (n) => ['order', { first: '-999', last: '999', none: '0' }[n]]],
    [/^(-?)order-(\d+)$/, (s, n) => ['order', whole(n, 0, 999) && s + n]],
    [/^flex-(row|col)-reverse$/, (d) => ['dir', `${d}-reverse`]],
    [/^(?:flex-(?:1|auto|grow)|grow)$/, () => ['grow', 'true']],
    [/^grow-0$/, () => ['grow', 'false']],
    [/^shrink$/, () => ['shrink', 'true']],
    [/^(?:shrink-0|flex-none)$/, () => ['shrink', 'false']],
    [/^basis-(.+)$/, (n) => ['width', px(n)]],
    [/^m([xytrbl]?)-auto$/, (s) => ['margin-auto', SIDE_NAMES[s].trim() || 'all']],
    [/^-m([xytrbl]?)-(.+)$/, (s, n) => ['margin', px(n) && `-${px(n)}${SIDE_NAMES[s] && ` (${SIDE_NAMES[s].trim()})`}`]],
    [/^gap-([xy])-(.+)$/, (a, n) => [`gap-${a}`, px(n)]],
    [/^self-(start|center|end)$/, (a) => ['align-self', a]],
    [/^items-(baseline|stretch)$/, (a) => ['align', a]],
    [/^justify-(around|evenly)$/, (a) => ['justify', a]],
    [/^(absolute|sticky|fixed)$/, (p) => ['position', p]],
    [/^inset-(.+)$/, (n) => ['left, right, top, bottom', px(n.replace(/^[xy]-/, ''))]],
    [/^(-?)(right|bottom|left|top)-(.+)$/, (s, side, n) => [side, px(n) && s + px(n)]],
    [/^z-(.+)$/, (n) => ['z', whole(arbitrary(n) ?? n, 0, 999)]],
    [/^(-?)translate-([xy])-(.+)$/, (s, a, n) => [`translate-${a}`, px(n) && s + px(n)]],
    [/^scale-(.+)$/, (n) => ['scale', scale(n)]],
    [/^size-full$/, () => ['width, height', 'fill']],
    [/^size-(.+)$/, (n) => ['width, height', px(n)]],
    [/^aspect-(square|video)$/, (a) => ['aspect', a === 'square' ? '1' : '1.778']],
    [/^aspect-\[(.+)\]$/, (a) => ['aspect', a]],
    [/^rounded-(tl|tr|br|bl|t|r|b|l)(?:-(.+))?$/, (c, n = '') => [`radius (${CORNERS[c]})`, RADII[n] !== undefined ? num(RADII[n]) : arbitrary(n)]],
    [/^border-(solid|dashed|dotted)$/, (s) => ['border-style', s]],
    [/^border-([xytrbl])(?:-(.+))?$/, (s, n = '1') => [`border (${SIDE_NAMES[s].trim()})`, width(n)]],
    [/^divide-([xy])(?:-(.+))?$/, (a, n = '1') => [`divide-${a}`, width(n)]],
    [/^divide-(.+)$/, (c) => ['divide (color)', color(c, t, false)]],
    [/^ring-offset-(.+)$/, (n) => ['ring-offset', width(n)]],
    [/^ring$/, () => ['ring', '3']],
    [/^ring-(.+)$/, (n) => (width(n) ? ['ring', width(n)] : ['ring (color)', color(n, t, false)])],
    [/^bg-gradient-to-(tl|tr|bl|br|t|b|l|r)$/, (w) => ['bg', `linear(to ${w}, from-…, to-…)`]],
    [/^(from|to)-(.+)$/, (e, c) => [`bg (${e})`, color(c, t, false)]],
    [/^cursor-(.+)$/, (c) => ['cursor', CURSORS.includes(c) ? c : undefined]],
    [/^tracking-(.+)$/, (s) => ['tracking', TRACKING.includes(s) ? s : undefined]],
    [/^leading-(.+)$/, (n) => ['leading', LEADINGS[n] !== undefined ? num(LEADINGS[n]) : arbitrary(n) ?? (px(n) && `${px(n)}px`)]],
    [/^text-(right|justify)$/, (a) => ['text-align', a]],
    [/^line-clamp-(\d+)$/, (n) => ['lines', whole(n, 1, 255)]],
    [/^(underline|italic)$/, (k) => [k, 'true']],
    [/^line-through$/, () => ['strike', 'true']],
    [/^(uppercase|lowercase|capitalize)$/, (c) => ['case', c]],
  ];
  for (const [is, what] of rules) {
    const m = is.exec(u);
    if (!m) continue;
    const [k, v] = what(...m.slice(1));
    if (v !== undefined && v !== '') return [[k, v]];
  }
  return undefined;
}

/** `padding="16"`, for a completion's detail or a hover. */
function describe(e) {
  return e.attrs.map(([k, v]) => `${k}="${v}"`).join(' ') + e.note;
}

/** Utility names to offer after `variant:` (or none), with the token names in scope. */
function names(variant, t, mode) {
  if (mode) return names(variant, t).filter((n) => /^(?:bg|text|border|shadow|ripple)(?:-|$)/.test(n) && !/^text-(?:center|left|\d?xs|sm|base|lg|\d?xl)$/.test(n));
  const out = [];
  const colors = [...t.colors];
  if (variant === 'hover') {
    colors.forEach((c) => out.push(`bg-${c}`, `border-${c}`));
    [...t.gradients].forEach((g) => out.push(`bg-${g}`));
    [...t.shadows].forEach((s) => out.push(`shadow-${s}`));
    ['scale-102', 'scale-105', 'lift-1', 'lift-2', 'shadow-none'].forEach((x) => out.push(x));
    return out;
  }
  if (variant === 'press' || variant === 'active') {
    colors.forEach((c) => out.push(`bg-${c}`));
    ['scale-95', 'scale-97', 'scale-98'].forEach((x) => out.push(x));
    return out;
  }
  if (variant === 'focus') return colors.map((c) => `bg-${c}`);
  if (variant === '*') return Object.keys(RADII).map((r) => (r ? `rounded-${r}` : 'rounded'));
  for (const p of ['p', 'px', 'py', 'pt', 'pr', 'pb', 'pl', 'm', 'mx', 'my', 'mt', 'mr', 'mb', 'ml', 'gap', 'left', 'top', 'w', 'h', 'min-w', 'min-h']) {
    for (const n of ['0', '0.5', '1', '1.5', '2', '3', '4', '5', '6', '8', '10', '12', '16']) out.push(`${p}-${n}`);
  }
  out.push('w-full', 'w-fit', 'h-full', 'h-screen', 'w-1/2', 'w-1/3', 'w-2/3', 'w-1/4');
  Object.keys(MAX_WIDTHS).forEach((w) => out.push(`max-w-${w}`));
  out.push('max-h-40', 'max-h-60', 'max-h-80', 'max-h-96', 'max-h-screen', 'overflow-hidden', 'text-center', 'whitespace-nowrap', 'truncate', 'font-mono');
  out.push('flex-row', 'flex-col', 'flex-wrap', 'hidden', 'block', 'flex-row-reverse', 'flex-col-reverse', 'flex-1', 'shrink', 'shrink-0');
  out.push('grid', 'grid-cols-2', 'grid-cols-3', 'grid-cols-4', 'grid-cols-12', 'grid-cols-[200px_1fr]', 'grid-fit-60', 'row-span-2', 'col-span-full');
  for (let n = 1; n <= 12; n++) out.push(`col-span-${n}`, `col-start-${n}`, `offset-${n}`);
  out.push('order-first', 'order-last', 'order-1', 'm-auto', 'mx-auto', 'my-auto', 'mt-auto', 'mr-auto', 'mb-auto', 'ml-auto', 'items-baseline', 'items-stretch', 'justify-around', 'justify-evenly', 'self-start', 'self-center', 'self-end');
  out.push('absolute', 'sticky', 'fixed', 'inset-0', 'z-10', 'translate-x-1', 'translate-y-1', 'scale-95', 'size-4', 'size-full', 'aspect-square', 'aspect-video');
  Object.keys(CORNERS).forEach((c) => out.push(`rounded-${c}-lg`));
  out.push('border-dashed', 'border-dotted', 'border-t', 'border-r', 'border-b', 'border-l', 'divide-x', 'divide-y', 'ring-2', 'ring-offset-2');
  TRACKING.forEach((x) => out.push(`tracking-${x}`));
  Object.keys(LEADINGS).forEach((x) => out.push(`leading-${x}`));
  out.push('text-right', 'text-justify', 'underline', 'line-through', 'italic', 'uppercase', 'lowercase', 'capitalize', 'line-clamp-2');
  CURSORS.forEach((c) => out.push(`cursor-${c}`));
  ['start', 'center', 'end', 'between'].forEach((j) => out.push(`justify-${j}`));
  ['start', 'center', 'end'].forEach((a) => out.push(`items-${a}`));
  Object.keys(RADII).forEach((r) => out.push(r ? `rounded-${r}` : 'rounded'));
  Object.keys(TEXT_SIZES).forEach((s) => out.push(`text-${s}`));
  Object.keys(WEIGHTS).forEach((w) => out.push(`font-${w}`));
  [...(t.fonts || [])].filter((f) => f !== 'mono').forEach((f) => out.push(`font-${f}`));
  colors.forEach((c) => out.push(`bg-${c}`, `text-${c}`, `border-${c}`));
  [...t.gradients].forEach((g) => out.push(`bg-${g}`));
  out.push('bg-white', 'bg-black', 'bg-transparent', 'text-white', 'border', 'border-2');
  [...t.shadows].forEach((s) => out.push(`shadow-${s}`));
  out.push('shadow-none', 'transition', 'duration-300', 'ripple', 'ripple-none', 'opacity-50', 'animate-spin', 'animate-pulse', 'animate-beat', 'animate-stretch', 'animate-ping', 'animate-delay-200', 'animate-none');
  return out;
}

module.exports = { expand, describe, names, VARIANTS, MODES, BREAKPOINTS };
