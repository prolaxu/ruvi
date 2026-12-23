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
const VARIANTS = ['hover', 'press', 'active', 'focus', '*', ...Object.keys(BREAKPOINTS)];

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
    if (BREAKPOINTS[variant]) {
      note = ` when the window is at least ${BREAKPOINTS[variant]} px wide`;
      const inner = expand(body, t);
      return inner && { attrs: inner.attrs, note: inner.note + note };
    }
  }
  const one = (k, v) => (v === undefined ? undefined : { attrs: [[k, v]], note });
  if (variant === 'hover') {
    let m;
    if ((m = /^bg-(.+)$/.exec(body))) return one('hover-bg', color(m[1], t, true));
    if ((m = /^border-(.+)$/.exec(body))) return one('hover-border', color(m[1], t, false));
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
  if (variant === '*') {
    const r = /^rounded(?:-|$)/.test(body) && expand(body, t);
    return r ? { attrs: [['child-radius', r.attrs[0][1]]], note: '' } : undefined;
  }
  if (variant !== undefined) return undefined;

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
  if (head === 'animate' && ['spin', 'pulse', 'none'].includes(rest)) return one('animate', rest);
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
    if (rest === '') return { attrs: [['border', '1 (color from the class, else #ffffff1f)']], note };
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
  if (body === 'font-mono' || body === 'font-sans') return one('font', rest);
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

/** `padding="16"`, for a completion's detail or a hover. */
function describe(e) {
  return e.attrs.map(([k, v]) => `${k}="${v}"`).join(' ') + e.note;
}

/** Utility names to offer after `variant:` (or none), with the token names in scope. */
function names(variant, t) {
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
  out.push('flex-row', 'flex-col', 'flex-wrap', 'hidden', 'block');
  ['start', 'center', 'end', 'between'].forEach((j) => out.push(`justify-${j}`));
  ['start', 'center', 'end'].forEach((a) => out.push(`items-${a}`));
  Object.keys(RADII).forEach((r) => out.push(r ? `rounded-${r}` : 'rounded'));
  Object.keys(TEXT_SIZES).forEach((s) => out.push(`text-${s}`));
  Object.keys(WEIGHTS).forEach((w) => out.push(`font-${w}`));
  colors.forEach((c) => out.push(`bg-${c}`, `text-${c}`, `border-${c}`));
  [...t.gradients].forEach((g) => out.push(`bg-${g}`));
  out.push('bg-white', 'bg-black', 'bg-transparent', 'text-white', 'border', 'border-2');
  [...t.shadows].forEach((s) => out.push(`shadow-${s}`));
  out.push('shadow-none', 'transition', 'duration-300', 'ripple', 'ripple-none', 'opacity-50', 'animate-spin', 'animate-pulse', 'animate-none');
  return out;
}

module.exports = { expand, describe, names, VARIANTS, BREAKPOINTS };
