'use strict';
/* PULSE mockup viewer. Reads the bundled model (mockup.json, state, data, templates)
   and draws it with the prototype's CSS. Every component type is a small function in R.
   Unknown types and broken paths draw a red box naming the node; nothing fails silently. */

const MODEL = JSON.parse(document.getElementById('model').textContent);
const M = MODEL['mockup.json'];
const NS = 'http://www.w3.org/2000/svg';
const DATA_META = new Set(['$schema', 'id', 'doc', 'origin', 'source']);

const TPL = {}, DATA = {};
const TOK = MODEL['tokens.json'] || {};
const ICONS = (MODEL['icons.json'] || {}).icons || {};
const STATE_DEFS = (MODEL['state.json'] || {}).variables || {};
for (const rel of M.files) {
  const d = MODEL[rel];
  if (!d) continue;
  if (/^(screens|documents)\//.test(rel)) {
    for (const [k, v] of Object.entries(d.templates || {})) TPL[d.id + '.' + k] = { node: v, file: d };
  } else if (/^data\//.test(rel)) {
    for (const k of Object.keys(d)) if (!DATA_META.has(k)) DATA[k] = d[k];
  }
}

/* ---------- paths, text, conditions (the same rules as tools/mockup.py) ---------- */

class PathError extends Error {}
const MISSING = Symbol('missing');
const IDENT = /[\p{L}_][\p{L}\p{N}_]*/uy;
const FIELD = /[\p{L}\p{N}_]+/uy;
const INTRX = /-?\d+/y;
const pathCache = new Map();

function parsePath(src) {
  let hit = pathCache.get(src);
  if (hit) return hit;
  const s = String(src).trim();
  let i = 0;
  const peek = () => s[i] || '';
  const grab = (rx) => { rx.lastIndex = i; const m = rx.exec(s); if (!m) throw new PathError('expected a name at ' + i + ' in path "' + s + '"'); i = rx.lastIndex; return m[0]; };
  function path() {
    let head;
    const c = peek();
    if (c === '$') { i++; head = ['state', grab(IDENT)]; }
    else if (c === '@') { i++; head = ['scope', grab(IDENT)]; }
    else head = ['data', grab(IDENT)];
    const steps = [];
    for (;;) {
      const d = peek();
      if (d === '.') { i++; steps.push(['key', grab(FIELD)]); }
      else if (d === '[') {
        i++;
        const q = peek();
        let idx;
        if (q === "'" || q === '"') { const j = s.indexOf(q, i + 1); if (j < 0) throw new PathError('unclosed quote in "' + s + '"'); idx = ['lit', s.slice(i + 1, j)]; i = j + 1; }
        else { INTRX.lastIndex = i; const m = INTRX.exec(s); if (m) { idx = ['lit', parseInt(m[0], 10)]; i = INTRX.lastIndex; } else idx = ['path', path()]; }
        if (peek() !== ']') throw new PathError("expected ']' in \"" + s + '"');
        i++;
        steps.push(['index', idx]);
      } else break;
    }
    return { head, steps };
  }
  if (!s) throw new PathError('empty path');
  const ast = path();
  if (i !== s.length) throw new PathError('unexpected "' + s.slice(i) + '" in path "' + s + '"');
  pathCache.set(src, ast);
  return ast;
}

function getIn(v, key) {
  if (v === MISSING || v === null || v === undefined) return MISSING;
  if (Array.isArray(v)) {
    if (typeof key === 'string' && /^-?\d+$/.test(key)) key = parseInt(key, 10);
    if (Number.isInteger(key) && key >= -v.length && key < v.length) return v[key < 0 ? v.length + key : key];
    return MISSING;
  }
  if (typeof v === 'object') {
    if (Object.prototype.hasOwnProperty.call(v, key)) return v[key];
    if (Object.prototype.hasOwnProperty.call(v, String(key))) return v[String(key)];
  }
  return MISSING;
}

const ST = {}; // the state store

function resolveAst(ast, scope) {
  const [kind, name] = ast.head;
  let v;
  if (kind === 'state') {
    if (!(name in ST)) throw new PathError('unknown state variable $' + name);
    v = ST[name];
  } else if (kind === 'scope') {
    if (!scope || !(name in scope)) throw new PathError('@' + name + ' is not in scope');
    v = scope[name];
  } else {
    if (!(name in DATA)) throw new PathError('unknown data root ' + name);
    v = DATA[name];
  }
  for (const [typ, step] of ast.steps) {
    if (typ === 'key') v = getIn(v, step);
    else {
      const idx = step[0] === 'lit' ? step[1] : resolveAst(step[1], scope);
      if (idx === MISSING) return MISSING;
      v = getIn(v, idx);
    }
  }
  return v;
}
function readPath(src, scope, strict) {
  const v = resolveAst(parsePath(src), scope);
  if (v === MISSING) { if (strict) throw new PathError('"' + src + '" has no value'); return null; }
  return v;
}
function truthy(v) {
  if (v === MISSING || v === null || v === undefined || v === false) return false;
  if ((typeof v === 'string' || Array.isArray(v)) && v.length === 0) return false;
  if (typeof v === 'object' && !Array.isArray(v) && Object.keys(v).length === 0) return false;
  return true;
}
function toText(v) {
  if (v === MISSING || v === null || v === undefined) return '';
  if (v === true) return 'true';
  if (v === false) return 'false';
  if (typeof v === 'object') return JSON.stringify(v);
  return String(v);
}
const textCache = new Map();
function parseText(s) {
  let hit = textCache.get(s);
  if (hit) return hit;
  const parts = [];
  let buf = '', i = 0;
  while (i < s.length) {
    const c = s[i];
    if (c === '{') {
      if (s[i + 1] === '{') { buf += '{'; i += 2; continue; }
      const j = s.indexOf('}', i + 1);
      if (j < 0) throw new PathError("unclosed '{' in text \"" + s + '"');
      if (buf) { parts.push(buf); buf = ''; }
      const pieces = s.slice(i + 1, j).split('|');
      const src = pieces[0].trim();
      const filters = pieces.slice(1).map((f) => { const k = f.indexOf(':'); return k < 0 ? [f.trim(), ''] : [f.slice(0, k).trim(), f.slice(k + 1)]; });
      parts.push({ ref: parsePath(src), filters, src });
      i = j + 1;
    } else if (c === '}') {
      if (s[i + 1] === '}') { buf += '}'; i += 2; continue; }
      throw new PathError("stray '}' in text \"" + s + '"');
    } else { buf += c; i++; }
  }
  if (buf) parts.push(buf);
  textCache.set(s, parts);
  return parts;
}
function applyFilter(name, arg, v) {
  switch (name) {
    case 'count': {
      const items = Array.isArray(v) ? v : (v && typeof v === 'object' ? Object.values(v) : []);
      if (!arg) return items.length;
      const m = /^(\w+)(!=|=)(.*)$/.exec(arg);
      if (!m) throw new PathError('bad count filter "' + arg + '"');
      return items.filter((it) => (toText(getIn(it, m[1])) === m[3]) === (m[2] === '=')).length;
    }
    case 'fixed': return Number(v).toFixed(parseInt(arg, 10));
    case 'pct': return Number(v).toFixed(1) + '%';
    case 'on_off': return truthy(v) ? 'on' : 'off';
    case 'upper': return toText(v).toUpperCase();
    case 'lower': return toText(v).toLowerCase();
    case 'join': return (Array.isArray(v) ? v : []).map(toText).join(arg === '' ? ', ' : arg);
    default: throw new PathError('unknown filter ' + name);
  }
}
function interpolate(s, scope, raw) {
  const parts = parseText(String(s));
  if (raw && parts.length === 1 && typeof parts[0] === 'object' && !parts[0].filters.length) {
    const v = resolveAst(parts[0].ref, scope);
    return v === MISSING ? null : v;
  }
  let out = '';
  for (const p of parts) {
    if (typeof p === 'string') { out += p; continue; }
    let v = resolveAst(p.ref, scope);
    if (v === MISSING && !p.filters.length) throw new PathError('{' + p.src + '} has no value');
    if (v === MISSING) v = null;
    for (const [n, a] of p.filters) v = applyFilter(n, a, v);
    out += toText(v);
  }
  return out;
}
const same = (a, b) => a === b;
function evalCond(c, scope) {
  if (typeof c === 'boolean') return c;
  if (!c || typeof c !== 'object') throw new PathError('bad condition ' + JSON.stringify(c));
  let ok = true;
  if (c.all) ok = ok && c.all.every((x) => evalCond(x, scope));
  if (c.any) ok = ok && c.any.some((x) => evalCond(x, scope));
  if (c.not) ok = ok && !evalCond(c.not, scope);
  if (c.path !== undefined) {
    const v = readPath(c.path, scope);
    const op = (x) => (typeof x === 'string' && (x[0] === '$' || x[0] === '@')) ? readPath(x, scope) : x;
    if ('eq' in c) ok = ok && same(v, op(c.eq));
    if ('ne' in c) ok = ok && !same(v, op(c.ne));
    if ('in' in c) ok = ok && c.in.some((x) => same(v, op(x)));
    if ('gt' in c) ok = ok && typeof v === 'number' && v > op(c.gt);
    if ('lt' in c) ok = ok && typeof v === 'number' && v < op(c.lt);
    if ('truthy' in c) ok = ok && truthy(v) === !!c.truthy;
  }
  return ok;
}
const switchKey = (v) => (v === MISSING || v === null || v === undefined) ? 'null' : toText(v);
const txt = (s, scope) => (typeof s === 'string') ? interpolate(s, scope) : (s == null ? '' : String(s));

/* ---------- state store ---------- */

const clone = (v) => JSON.parse(JSON.stringify(v));
function initState() {
  for (const [k, d] of Object.entries(STATE_DEFS)) ST[k] = clone(d.default === undefined ? null : d.default);
  const params = new URLSearchParams(location.hash.replace(/^#/, ''));
  const shot = params.get('shot');
  if (shot) {
    const over = (M.shots || {})[shot];
    if (!over) console.error('unknown shot', shot);
    else for (const [k, v] of Object.entries(over)) ST[k] = clone(v);
  }
  if (params.get('state')) {
    try { for (const [k, v] of Object.entries(JSON.parse(params.get('state')))) ST[k] = v; }
    catch (e) { console.error('bad #state', e); }
  }
}
function stepKey(step, scope) {
  return step[0] === 'lit' ? step[1] : resolveAst(step[1], scope);
}
function setPath(src, value, scope) {
  const ast = parsePath(String(src).startsWith('$') ? src : '$' + src);
  const name = ast.head[1];
  if (!(name in ST)) throw new PathError('unknown state variable ' + name);
  if (!ast.steps.length) { ST[name] = value; return; }
  let cur = ST[name];
  for (let i = 0; i < ast.steps.length - 1; i++) {
    const [t, s] = ast.steps[i];
    cur = getIn(cur, t === 'key' ? s : stepKey(s, scope));
    if (cur === MISSING || cur === null || typeof cur !== 'object') throw new PathError('cannot set into ' + src);
  }
  const [t, s] = ast.steps[ast.steps.length - 1];
  cur[t === 'key' ? s : stepKey(s, scope)] = value;
}

/* ---------- small DOM helpers ---------- */

function el(tag, attrs, ...kids) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v === null || v === undefined || v === false) continue;
    if (k === 'class') e.className = v;
    else if (k === 'style') e.style.cssText = v;
    else if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
    else e.setAttribute(k, v === true ? '' : v);
  }
  put(e, kids);
  return e;
}
function put(e, kids) {
  for (const k of kids.flat(Infinity)) {
    if (k === null || k === undefined || k === false) continue;
    e.append(k.nodeType ? k : String(k));
  }
}
function html(tag, attrs, markup) { const e = el(tag, attrs); e.innerHTML = markup; return e; }
function ico(name, cls) {
  const s = document.createElementNS(NS, 'svg');
  s.setAttribute('class', 'i ' + (cls || ''));
  s.setAttribute('viewBox', '0 0 24 24');
  s.setAttribute('aria-hidden', 'true');
  const p = document.createElementNS(NS, 'path');
  if (!ICONS[name]) console.error('missing icon', name);
  p.setAttribute('d', (ICONS[name] || {}).path || '');
  s.append(p);
  return s;
}
const iconPath = (name) => (ICONS[name] || {}).path || '';
const esc = (v) => String(v).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

function tok(name, depth) {
  if (name === null || name === undefined || name === '' || (depth || 0) > 3) return null;
  name = String(name);
  if (/^(#|rgb|hsl|var\()/.test(name)) return name;
  const C = TOK.colors || {};
  if (C[name]) return C[name].value;
  if (TOK.tones && TOK.tones[name] && TOK.tones[name] !== name) return tok(TOK.tones[name], (depth || 0) + 1);
  if (TOK.kinds && TOK.kinds[name]) return TOK.kinds[name];
  return null;
}
const TONE_CLASS = new Set(['green', 'amber', 'blue', 'mut']);
/** class and inline style for a tone on text or a dot */
function toneAttrs(tone) {
  if (!tone) return {};
  if (TONE_CLASS.has(tone)) return { class: tone };
  const c = tok(tone);
  return c ? { style: 'color:' + c } : {};
}

/* ---------- running actions ---------- */

let toastTimer = null;
function argv(v, scope) {
  if (typeof v === 'string') {
    if (v[0] === '$' || v[0] === '@') return readPath(v, scope);
    if (v.includes('{') || v.includes('}')) return interpolate(v, scope, true);
    return v;
  }
  if (Array.isArray(v)) return v.map((x) => argv(x, scope));
  if (v && typeof v === 'object') { const o = {}; for (const [k, x] of Object.entries(v)) o[k] = argv(x, scope); return o; }
  return v;
}
function hideDialog() { ST.dialog = null; ST.dialogArgs = null; }
function showToast(text) {
  ST.toast = text;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { ST.toast = null; render(); }, 3200);
}
let pendingFocus = null;
function doAction(a, scope) {
  switch (a.do) {
    case 'go': {
      const v = Number(argv(a.view, scope));
      ST.view = v;
      if (v === 2) ST.tab = 2;
      if (v < 2) ST.tab = 0;
      hideDialog();
      break;
    }
    case 'set': setPath(a.state, argv(a.value, scope), scope); break;
    case 'toggle': setPath(a.state, !truthy(readPath(String(a.state).startsWith('$') ? a.state : '$' + a.state, scope)), scope); break;
    case 'open': {
      let k = String(argv(a.doc, scope));
      if (k === 'D-031') k = 'Data';
      if (['M-01', 's', 'a', 'α'].includes(k)) k = 'Formula';
      if (ST.lab !== 0) break;
      if (!ST.docs.includes(k)) ST.docs.push(k);
      ST.doc = k;
      hideDialog();
      ST.view = 4;
      break;
    }
    case 'close': {
      const k = String(argv(a.doc, scope));
      const n = ST.docs.indexOf(k);
      if (n >= 0) ST.docs.splice(n, 1);
      if (ST.doc === k) ST.doc = ST.docs[n - 1] || 'Graph';
      break;
    }
    case 'dialog': ST.dialog = txt(a.id, scope); ST.dialogArgs = a.args ? argv(a.args, scope) : {}; break;
    case 'hide': hideDialog(); break;
    case 'toast': showToast(txt(a.text, scope)); break;
    case 'simulate': showToast('Simulated: ' + txt(a.effect, scope)); break;
    case 'focus': pendingFocus = txt(a.id, scope); break;
    default: throw new PathError('unknown action ' + a.do);
  }
}
function runActions(list, scope) {
  for (const a of list || []) {
    try {
      if (a.when && !evalCond(a.when, scope)) continue;
      doAction(a, scope);
    } catch (e) {
      console.error('action failed', a, e);
      showToast('Action failed: ' + e.message);
    }
  }
  render();
}
/** attach on.<event> actions of a node to an element */
function bind(e, n, c, extra) {
  const on = n.on || {};
  const sc = (more) => Object.assign({}, c.scope, extra || {}, more || {});
  if (on.click) e.addEventListener('click', (ev) => { ev.preventDefault(); ev.stopPropagation(); runActions(on.click, sc()); });
  if (on.dblclick) e.addEventListener('dblclick', (ev) => { ev.preventDefault(); runActions(on.dblclick, sc()); });
  if (on.click || on.dblclick) e.style.cursor = e.style.cursor || 'pointer';
  return e;
}

/* ---------- rendering core ---------- */

function errBox(n, msg) {
  const id = (n && (n.id || n.type)) || '?';
  console.error('[mockup] ' + id + ': ' + msg, n);
  const e = el('div', { class: 'mockup-error', 'data-mockup-error': id + ': ' + msg }, id + ': ' + msg);
  return e;
}
function renderNodes(list, c) {
  const out = [];
  for (const n of list || []) out.push(...renderNode(n, c));
  return out;
}
const slotOf = (n, name, c) => renderNodes((n.slots || {})[name], c);
function renderNode(n, c) {
  try {
    if (n.when && !evalCond(n.when, c.scope)) return [];
    const c2 = (n.origin || n.plan) ? Object.assign({}, c, { origin: n.origin || c.origin, plan: n.plan || c.plan }) : c;
    const f = R[n.type];
    if (!f) return [errBox(n, 'unknown component type ' + n.type)];
    let out = f(n, c2);
    out = (Array.isArray(out) ? out : [out]).filter((x) => x !== null && x !== undefined && x !== false);
    if (out.length && out[0].nodeType === 1) {
      const first = out[0];
      if (n.id && !first.hasAttribute('data-nid')) first.setAttribute('data-nid', n.id);
      if (n.origin || n.plan) {
        const p = c2.plan || {};
        first.setAttribute('data-ov-origin', c2.origin || 'none');
        first.setAttribute('data-ov-badge', [c2.origin || 'none', p.status || '-', p.phase || '-'].join(' · '));
        if (n.origin) first.setAttribute('data-ov-own', '1');
      }
    }
    return out;
  } catch (e) {
    return [errBox(n, e.message)];
  }
}
function useTemplate(name, args, c, n) {
  const t = TPL[name];
  if (!t) return [errBox(n, 'template ' + name + ' does not exist')];
  if ((c.depth || 0) > 40) return [errBox(n, 'templates nest too deep at ' + name)];
  let scope = args || {};
  if (t.file.id === 'dialogs') scope = Object.assign({}, ST.dialogArgs || {}, scope);
  return renderNode(t.node, { scope, origin: t.file.origin, plan: t.file.plan, depth: (c.depth || 0) + 1, tabKind: null });
}

/* ---------- catalog types ---------- */

const R = {};
const P = (n) => n.props || {};
/** text prop, interpolated */
const T = (n, key, c) => (P(n)[key] === undefined ? '' : txt(P(n)[key], c.scope));
const COND = (n, key, c) => (P(n)[key] === undefined ? false : evalCond(P(n)[key], c.scope));
const kids = (n, c) => renderNodes(n.children, c);

/* logic */
R.Switch = (n, c) => {
  const key = switchKey(readPath(P(n).on, c.scope));
  const cases = n.cases || {};
  return renderNodes(key in cases ? cases[key] : n.default, c);
};
R.Repeat = (n, c) => {
  const p = P(n);
  let src = readPath(p.over, c.scope);
  if (src === null) src = [];
  let items = Array.isArray(src) ? src.map((v, i) => [v, i]) : Object.entries(src).map(([k, v], i) => [{ key: k, value: v }, i]);
  const as = p.as || 'item';
  const sc = (v, i) => Object.assign({}, c.scope, { [as]: v, [as + '_i']: i });
  if (p.where) items = items.filter(([v, i]) => evalCond(p.where, sc(v, i)));
  if (p.sortBy) {
    const f = p.sortBy.replace(/^-/, ''), dir = p.sortBy[0] === '-' ? -1 : 1;
    items = items.slice().sort(([a], [b]) => (a[f] > b[f] ? 1 : a[f] < b[f] ? -1 : 0) * dir);
  }
  if (p.reverse) items = items.slice().reverse();
  if (p.limit !== undefined) items = items.slice(0, p.limit);
  const out = [];
  for (const [v, i] of items) out.push(...renderNodes(n.template, Object.assign({}, c, { scope: sc(v, i) })));
  return out;
};
R.Use = (n, c) => {
  const p = P(n);
  const args = {};
  for (const [k, v] of Object.entries(p.args || {})) args[k] = argv(v, c.scope);
  return useTemplate(p.template, args, c, n);
};

/* frame */
R.App = (n, c) => {
  document.body.className = 'v' + ST.view + (OVERLAY ? ' ov' : '');
  return [...slotOf(n, 'header', c), ...slotOf(n, 'body', c), ...slotOf(n, 'footer', c), ...slotOf(n, 'overlays', c)];
};
R.Header = (n, c) => el('header', null, kids(n, c));
R.Logo = (n, c) => [
  el('div', { class: 'logo flex' }, logoSvg(), T(n, 'text', c)),
  el('div', { class: 'sep' }),
];
function logoSvg() {
  const s = document.createElementNS(NS, 'svg');
  s.setAttribute('viewBox', '0 0 36 28'); s.setAttribute('fill', 'none'); s.setAttribute('stroke', '#61e5b3');
  s.setAttribute('stroke-width', '2.6'); s.setAttribute('stroke-linejoin', 'round');
  const p = document.createElementNS(NS, 'path');
  p.setAttribute('d', 'M0 15H8L12 3 19 25 24 8H28L30 15H36');
  s.append(p);
  return s;
}
R.SearchBar = (n, c) => bind(el('button', { type: 'button', id: 'search', class: 'searchbar', title: 'Command palette' },
  ico('search'), el('span', { class: 'grow' }, T(n, 'placeholder', c)), el('small', null, T(n, 'hint', c))), n, c);
R.Badge = (n, c) => el('span', { class: 'badge' }, T(n, 'text', c));
R.Body = (n, c) => {
  const cls = (ST.layout || []).map((on, k) => on ? '' : ['noTree', 'noFeed', 'noQueue', 'noStats'][k]).join(' ');
  return el('div', { id: 'shell', class: cls }, kids(n, c));
};
R.Rail = (n, c) => el('aside', { id: 'rail' }, kids(n, c));
R.RailItem = (n, c) => bind(el('button', { type: 'button', class: COND(n, 'chosen', c) ? 'chosen' : '', title: T(n, 'label', c), 'aria-label': T(n, 'label', c) }, ico(T(n, 'icon', c))), n, c);
R.Explorer = (n, c) => el('aside', { id: 'tree' }, el('div', { class: 'cap' }, T(n, 'caption', c)), kids(n, c));
R.Section = (n, c) => {
  const p = P(n);
  const folded = p.folded ? truthy(readPath(p.folded, c.scope)) : false;
  const head = el('button', { type: 'button', class: 'group', title: T(n, 'caption', c) },
    ico(folded ? 'chev' : 'down'), el('span', { class: 'grow clip' }, T(n, 'caption', c)));
  head.addEventListener('click', (ev) => {
    ev.stopPropagation();
    if (p.folded) setPath(p.folded, !folded, c.scope);
    if (n.on && n.on.click) runActions(n.on.click, c.scope); else render();
  });
  return [head, folded ? null : kids(n, c)];
};
R.TreeItem = (n, c) => {
  const p = P(n);
  const label = T(n, 'label', c);
  const cls = [p.level ? 'sub' : '', p.muted ? 'mut' : '', COND(n, 'selected', c) ? 'selected' : ''].filter(Boolean).join(' ');
  return bind(el('button', { type: 'button', class: cls, title: label },
    p.icon ? ico(T(n, 'icon', c)) : null, el('span', { class: 'grow clip' }, label), slotOf(n, 'trail', c)), n, c);
};
R.Main = (n, c) => {
  const all = kids(n, c);
  if (ST.view === 4) {
    // the SEED desk is one section (#desk): the prototype's CSS styles everything below it
    const tabs = all.filter((x) => x.id === 'views');
    const rest = all.filter((x) => x.id !== 'views');
    return el('main', null, tabs, el('section', { id: 'desk' }, rest));
  }
  return el('main', null, all);
};
R.ViewTabs = (n, c) => el('nav', { id: 'views' }, kids(n, Object.assign({}, c, { tabKind: 'views' })));
R.Tab = (n, c) => {
  const p = P(n);
  const active = COND(n, 'active', c);
  const count = p.count === undefined ? '' : T(n, 'count', c);
  if (c.tabKind === 'doc') {
    const main = bind(el('button', { type: 'button' }, p.icon ? ico(T(n, 'icon', c)) : null, T(n, 'label', c)), n, c);
    let close = slotOf(n, 'close', c);
    if (!close.length && p.closable) close = [el('button', { type: 'button', title: T(n, 'closeLabel', c) || 'Close tab' }, '×')];
    return el('span', { class: active ? 'on' : '' }, main, close);
  }
  const num = count !== '' ? el('span', Object.assign({ class: 'num' + (p.countTone === 'hot' ? ' hot' : '') }), count) : null;
  const cls = c.tabKind === 'views' ? (active ? 'active' : '') : 'tab' + (active ? ' on' : '');
  return bind(el('button', { type: 'button', class: cls }, p.icon ? ico(T(n, 'icon', c)) : null, T(n, 'label', c), num ? ' ' : null, num), n, c);
};
R.PageTitle = (n, c) => el('div', { class: 'title' },
  el('div', { class: 'grow' }, el('div', { id: 'division', class: 'cap' }, T(n, 'caption', c)), el('h1', { id: 'name' }, T(n, 'title', c))),
  el('div', { class: 'flex', id: 'stats' }, slotOf(n, 'stats', c)), slotOf(n, 'actions', c));
const dotEl = (tone, extraStyle) => { const t = toneAttrs(tone); return el('i', { class: 'dot ' + (t.class || ''), style: t.style || extraStyle || null }); };
R.Stat = (n, c) => el('span', { class: 'stat' }, dotEl(T(n, 'tone', c)), el('b', null, T(n, 'value', c)), ' ' + T(n, 'label', c));
const styleClass = (p) => (p.style || '').split(/\s+/).filter(Boolean);
R.Columns = (n, c) => {
  const p = P(n);
  const studio = styleClass(p).includes('studio') || (p.template || [])[0] === '218px';
  return el('div', { class: 'cols' + (p.gap === 1 ? ' grid' : '') + (studio ? ' studio' : ''), style: 'display:grid;grid-template-columns:' + (p.template || []).join(' ') + (p.gap !== undefined ? ';gap:' + p.gap + 'px' : '') }, kids(n, c));
};
const ID_STYLES = new Set(['buffers', 'files', 'related']);
R.Stack = (n, c) => {
  const p = P(n);
  const sc = styleClass(p);
  // block flow by default (the prototype's margins collapse); a gap makes it a flex column
  let st = p.gap !== undefined ? 'display:flex;flex-direction:column;gap:' + p.gap + 'px' : '';
  if (p.pad !== undefined) st += ';padding:' + p.pad + 'px';
  if (p.scroll) st += ';overflow:auto';
  if (p.maxHeight !== undefined) st += ';max-height:' + p.maxHeight + 'px';
  return el(sc.includes('aside') ? 'aside' : 'div', { class: ['stack', ...sc.filter((x) => x !== 'aside')].join(' '), id: sc.find((x) => ID_STYLES.has(x)) || null, style: st || null }, kids(n, c));
};
R.Row = (n, c) => {
  const p = P(n);
  const sc = styleClass(p);
  let st = '';
  if (p.align) st += 'align-items:' + ({ start: 'flex-start', end: 'flex-end', stretch: 'stretch', baseline: 'baseline' }[p.align] || 'center') + ';';
  if (p.gap !== undefined) st += 'gap:' + p.gap + 'px;';
  if (p.wrap) st += 'flex-wrap:wrap;';
  if (p.pad !== undefined) st += 'padding:' + p.pad + 'px;';
  return el('div', { class: ['flex', ...sc].join(' '), id: sc.find((x) => ID_STYLES.has(x)) || null, style: st || null }, kids(n, c));
};
R.Spacer = () => el('span', { class: 'grow' });
R.Card = (n, c) => {
  const p = P(n);
  const head = (p.icon || p.title || p.count !== undefined || (n.slots || {}).actions)
    ? el('div', { class: 'top' }, p.icon ? ico(T(n, 'icon', c)) : null, el('h2', { class: 'grow' }, T(n, 'title', c)),
      p.count !== undefined ? el('span', { class: 'num' }, T(n, 'count', c)) : null, slotOf(n, 'actions', c)) : null;
  const body = slotOf(n, 'body', c);
  const cls = 'card' + (n.id && /feed/.test(n.id) ? ' feed' : '') + (n.id && /queue/.test(n.id) ? ' queue' : '');
  // the prototype's review inbox is an <aside class="card feed">; the others are <section class="card">
  return el(/feed/.test(cls) ? 'aside' : 'section', { class: cls, style: p.pad !== undefined ? 'padding:' + p.pad + 'px' : null }, head, body, kids(n, c));
};
const inspectorHead = (n, c) => ((n.slots || {}).inspector || []).some((x) => x.type === 'Inspector') ? null
  : el('div', { class: 'top' }, ico('panel'), el('b', null, 'Inspector'));
R.Split = (n, c) => {
  const p = P(n);
  const hide = p.hideInspector !== undefined && COND(n, 'hideInspector', c);
  return el('div', { class: 'xlayout' + (hide ? ' full' : '') },
    el('div', { class: 'xmain' }, slotOf(n, 'main', c)),
    el('aside', { id: 'inspect', hidden: hide }, inspectorHead(n, c), slotOf(n, 'inspector', c)));
};
R.Inspector = (n, c) => [
  el('div', { class: 'top' }, ico(T(n, 'icon', c) || 'panel'), el('b', null, T(n, 'title', c) || 'Inspector')),
  kids(n, c)];
R.Breadcrumb = (n, c) => {
  const items = kids(n, c);
  const out = [];
  items.forEach((x, i) => { if (i) out.push(' / '); out.push(x); });
  return el('div', { class: 'crumb' }, out, el('span', { class: 'grow' }), slotOf(n, 'right', c));
};
R.DocTabs = (n, c) => el('div', { id: 'docs' }, kids(n, Object.assign({}, c, { tabKind: 'doc' })));
R.StatusBar = (n, c) => el('footer', { class: 'flex' }, kids(n, c));
R.Dialog = (n, c) => {
  const d = el('dialog', { id: 'modal' },
    el('div', { class: 'top' }, el('h2', { id: 'heading', class: 'grow' }, T(n, 'title', c)),
      el('button', { type: 'button', 'aria-label': 'Close', onclick: () => runActions([{ do: 'hide' }], {}) }, '✕')),
    el('div', { id: 'content' }, kids(n, c)));
  d.addEventListener('cancel', (ev) => { ev.preventDefault(); runActions([{ do: 'hide' }], {}); });
  pendingModals.push(d);
  return d;
};
R.Toast = (n, c) => el('div', { id: 'toast', role: 'status' }, T(n, 'text', c));

/* content */
R.Text = (n, c) => {
  const p = P(n);
  const text = T(n, 'text', c);
  const style = (p.style || '').split(/\s+/).filter(Boolean);
  const attrs = Object.assign({}, toneAttrs(p.tone === undefined ? null : T(n, 'tone', c)));
  const alias = { bold: 'b', strong: 'b' };
  for (let i = 0; i < style.length; i++) if (alias[style[i]]) style[i] = alias[style[i]];
  const cls = style.filter((s) => !['small', 'b', 'h1', 'h2', 'h3', 'p'].includes(s));
  if (cls.length) attrs.class = [attrs.class, ...cls].filter(Boolean).join(' ');
  let tag = 'span';
  for (const t of ['h1', 'h2', 'h3', 'p', 'small', 'b']) if (style.includes(t)) { tag = t; break; }
  if (p.wrap && tag === 'span') tag = 'p';
  return el(tag, attrs, text);
};
R.Icon = (n, c) => {
  const i = ico(T(n, 'name', c));
  const t = toneAttrs(P(n).tone === undefined ? null : T(n, 'tone', c));
  if (t.style) i.setAttribute('style', t.style);
  if (t.class) i.setAttribute('class', 'i ' + t.class);
  return i;
};
R.Token = (n, c) => {
  const col = P(n).color ? tok(txt(P(n).color, c.scope)) : null;
  const attrs = { class: 'token', style: col ? 'color:' + col : null };
  if (n.on && n.on.click) return bind(el('button', Object.assign({ type: 'button' }, attrs), T(n, 'text', c)), n, c);
  return el('span', attrs, T(n, 'text', c));
};
R.Pill = (n, c) => {
  const tone = T(n, 'tone', c);
  const known = ['running', 'waiting', 'queued', 'idle', 'paused', 'done'].includes(tone);
  const attrs = { class: 'pill' + (known ? ' ' + tone : '') };
  if (!known) { const fg = tok(tone), bg = tok(tone + '-bg'); if (fg) attrs.style = 'color:' + fg + (bg ? ';background:' + bg : ''); }
  return el('span', attrs, T(n, 'text', c));
};
R.Count = (n, c) => el('span', { class: 'num' + (P(n).tone === 'hot' ? ' hot' : '') }, T(n, 'value', c));
R.Dot = (n, c) => dotEl(T(n, 'tone', c));
R.Button = (n, c) => {
  const p = P(n);
  const v = p.variant || '';
  const cls = ({ primary: 'primary', outline: 'outline', soft: 'soft', ghost: '', link: 'linkx', icon: 'ico', mut: 'mut', blue: 'blue', green: 'green', menu: 'menu' })[v] ?? v;
  const active = p.active !== undefined && COND(n, 'active', c);
  const activeCls = active ? (cls ? 'on' : 'soft') : '';
  const disabled = p.disabled !== undefined && COND(n, 'disabled', c);
  const label = T(n, 'label', c);
  const content = p.icon ? [ico(T(n, 'icon', c)), label ? (v === 'icon' || v === 'ghost' ? el('span', { class: 'small' }, label) : label) : null] : [label];
  const b = el('button', { type: 'button', class: [cls, p.full ? 'openx' : '', activeCls].filter(Boolean).join(' '),
    title: T(n, 'hint', c) || null, disabled }, content);
  return bind(b, n, c);
};
R.Select = (n, c) => {
  const p = P(n);
  let opts = [];
  if (p.optionsFrom) {
    const src = readPath(p.optionsFrom, c.scope) || [];
    opts = src.map((o, i) => (typeof o === 'object' ? { value: o[p.optionValue || 'value'] ?? i, label: o[p.optionLabel || 'label'] } : { value: o, label: o }));
  } else opts = (p.options || []).map((o) => (typeof o === 'object' ? { value: o.value, label: txt(o.label ?? String(o.value), c.scope) } : { value: o, label: o }));
  const cur = p.value ? readPath(p.value, c.scope) : null;
  const sel = el('select', { 'aria-label': T(n, 'label', c) || null },
    opts.map((o) => el('option', { value: String(o.value), selected: String(o.value) === String(cur) }, String(o.label))));
  sel.addEventListener('change', () => {
    const o = opts.find((x) => String(x.value) === sel.value);
    if (p.value) setPath(p.value.replace(/^\$/, ''), o ? o.value : sel.value, c.scope);
    runActions((n.on || {}).change, Object.assign({}, c.scope, { value: o ? o.value : sel.value }));
  });
  return sel;
};
R.TextInput = (n, c) => {
  const p = P(n);
  const cur = p.value ? readPath(p.value, c.scope) : '';
  const inp = el('input', { class: p.prompt ? null : 'text', type: 'text', value: cur === null ? '' : String(cur), placeholder: T(n, 'placeholder', c) || null,
    maxlength: p.maxLength || null, 'aria-label': T(n, 'label', c) || null });
  inp.value = cur === null ? '' : String(cur);
  inp.addEventListener('input', () => {
    if (p.value) setPath(p.value.replace(/^\$/, ''), inp.value, c.scope);
    if ((n.on || {}).change) runActions(n.on.change, Object.assign({}, c.scope, { value: inp.value })); else render();
  });
  inp.addEventListener('keydown', (ev) => {
    if (ev.key === 'Enter' && (n.on || {}).enter) { ev.preventDefault(); runActions(n.on.enter, Object.assign({}, c.scope, { value: inp.value })); }
  });
  if (p.prompt) return [el('span', { class: 'blue b' }, T(n, 'prompt', c)), inp];
  return inp;
};
R.TextArea = (n, c) => {
  const p = P(n);
  const cur = p.value ? readPath(p.value, c.scope) : '';
  const ta = el('textarea', { rows: p.rows || null, placeholder: T(n, 'placeholder', c) || null, maxlength: p.maxLength || null,
    class: p.mono ? 'code' : '', 'aria-label': T(n, 'label', c) || null });
  ta.value = cur === null ? '' : String(cur);
  ta.addEventListener('input', () => { if (p.value) setPath(p.value.replace(/^\$/, ''), ta.value, c.scope); });
  return ta;
};
R.Field = (n, c) => el('label', { class: 'field' }, T(n, 'label', c), kids(n, c));
R.Segmented = (n, c) => {
  const p = P(n);
  const cur = readPath(p.value, c.scope);
  return el('div', { class: 'seg' }, (p.options || []).map((o) => {
    const val = typeof o === 'object' ? o.value : o;
    const lab = typeof o === 'object' ? txt(o.label ?? String(o.value), c.scope) : o;
    return el('button', { type: 'button', class: String(cur) === String(val) ? 'on' : '', onclick: () => {
      setPath(p.value.replace(/^\$/, ''), val, c.scope);
      runActions((n.on || {}).change, Object.assign({}, c.scope, { value: val }));
    } }, lab);
  }));
};
R.Slider = (n, c) => {
  const p = P(n);
  const cur = readPath(p.value, c.scope);
  const inp = el('input', { type: 'range', min: p.min, max: p.max, step: p.step || 'any', 'aria-label': T(n, 'label', c) || null });
  inp.value = cur;
  inp.addEventListener('input', () => {
    setPath(p.value.replace(/^\$/, ''), Number(inp.value), c.scope);
    runActions((n.on || {}).change, Object.assign({}, c.scope, { value: Number(inp.value) }));
  });
  return inp;
};
R.Progress = (n, c) => {
  const v = Number(T(n, 'value', c).replace('%', '')) || 0;
  const col = { amber: '#dca044', blue: '#6681d2' }[P(n).tone] || (P(n).tone ? tok(P(n).tone) : null);
  return el('span', { class: 'flex pbar', style: 'flex:1;min-width:0;gap:9px' }, el('span', { class: 'track' }, el('span', { style: 'width:' + v + '%' + (col ? ';background:' + col : '') })), v + '%');
};
R.Table = (n, c) => {
  const p = P(n);
  const src = readPath(p.rows, c.scope) || [];
  const as = p.as || 'row';
  const sc = (r, i) => Object.assign({}, c.scope, { [as]: r, [as + '_i']: i, i, row: r });
  const cols = p.columns || [];
  const head = el('thead', null, el('tr', null, cols.map((col) => el('th', col.align ? { style: 'text-align:' + col.align } : null, txt(col.title ?? col.label ?? '', c.scope)))));
  const body = el('tbody', null);
  src.forEach((r, i) => {
    const s = sc(r, i);
    if (p.where && !evalCond(p.where, s)) return;
    const sel = p.selected !== undefined && evalCond(p.selected, s);
    const tr = el('tr', { class: sel ? 'sel' : '' }, cols.map((col) => {
      let v = col.text !== undefined ? txt(col.text, s) : (col.field !== undefined ? getIn(r, col.field) : '');
      if (v === MISSING) v = '';
      if (col.fixed !== undefined && v !== '') v = Number(v).toFixed(col.fixed);
      let color = null;
      if (col.tone) { const t = txt(col.tone, s); color = tok(t); }
      if (col.when && !evalCond(col.when, s)) color = null;
      return el('td', { style: [col.align ? 'text-align:' + col.align : '', color ? 'color:' + color : ''].filter(Boolean).join(';') || null }, String(v));
    }));
    if (n.on && n.on.click) { tr.style.cursor = 'pointer'; tr.addEventListener('click', () => runActions(n.on.click, s)); }
    body.append(tr);
  });
  return el('div', { style: 'overflow:auto' + (p.maxHeight ? ';max-height:' + p.maxHeight + 'px' : '') }, el('table', null, head, body));
};
R.KeyValue = (n, c) => el('div', { class: 'xrow' }, el('span', { class: 'grow' }, T(n, 'key', c)), P(n).value !== undefined ? T(n, 'value', c) : null, slotOf(n, 'valueNodes', c));
R.Notice = (n, c) => {
  const p = P(n);
  const tone = p.tone || 'plain';
  const capCls = { warn: '', info: 'blue', ok: 'green', plain: '' }[tone] ?? '';
  return el('div', { class: 'notice' + (tone === 'warn' ? ' warn' : '') },
    el('div', { class: 'cap ' + capCls }, p.icon ? ico(T(n, 'icon', c)) : null, p.icon ? ' ' : null, T(n, 'caption', c)),
    p.title ? el('h3', null, T(n, 'title', c)) : null,
    p.text ? el('p', null, T(n, 'text', c)) : null,
    (n.slots || {}).actions ? el('div', { class: 'tools' }, slotOf(n, 'actions', c)) : null);
};
R.Label = (n, c) => el('div', { class: 'cap labelx' }, T(n, 'text', c));
R.Shade = (n, c) => el('div', { class: 'shade' }, kids(n, c));
R.Timeline = (n, c) => el('div', { class: 'timeline' }, kids(n, c));
R.TimelineItem = (n, c) => {
  const p = P(n);
  const b = el('button', { type: 'button', class: COND(n, 'selected', c) ? 'soft' : '' },
    el('span', { class: 'token' }, T(n, 'token', c)),
    el('span', { class: 'grow' }, el('b', null, T(n, 'title', c)), el('br'), el('small', null, T(n, 'text', c))));
  return bind(b, n, c);
};
R.Diff = (n, c) => {
  const k = P(n).kind;
  // the prototype draws an unchanged line (= ...) in the plus style too
  return el('div', { class: k === 'minus' ? 'minus' : 'plus' }, T(n, 'text', c));
};
R.Formula = (n, c) => {
  const text = T(n, 'text', c);
  const d = el('div', { class: 'formula' });
  const re = /\^\(([^)]*)\)/g;
  let last = 0, m;
  while ((m = re.exec(text))) { d.append(text.slice(last, m.index)); d.append(el('sup', null, m[1])); last = re.lastIndex; }
  d.append(text.slice(last));
  return d;
};
R.Legend = (n, c) => {
  const p = P(n);
  let items = p.items || [];
  if (p.itemsFrom) items = readPath(p.itemsFrom, c.scope) || [];
  return el('div', { class: 'under' }, items.map((it) => {
    if (typeof it === 'string') return el('span', null, it);
    const col = it.color ? tok(txt(it.color, c.scope)) : null;
    return el('span', null, it.tone ? dotEl(it.tone) : dotEl(null, col ? 'color:' + col : null), ' ' + txt(it.label ?? it.text ?? '', c.scope));
  }));
};
R.CodeEditor = (n, c) => {
  const text = T(n, 'text', c);
  const lines = text.split('\n').map((_, i) => i + 1).join('\n');
  const ta = el('textarea', { id: 'source', wrap: 'off', spellcheck: 'false', 'aria-label': T(n, 'label', c) || 'Code editor' });
  ta.value = text;
  return el('div', { id: 'editor' }, el('div', { id: 'lines' }, lines), ta);
};
R.Terminal = (n, c) => {
  const p = P(n);
  const cur = p.value ? readPath(p.value, c.scope) : '';
  const inp = el('input', { id: 'command', autocomplete: 'off', placeholder: T(n, 'placeholder', c) || null, 'aria-label': 'Terminal command' });
  inp.value = cur || '';
  inp.addEventListener('input', () => { if (p.value) setPath(p.value.replace(/^\$/, ''), inp.value, c.scope); });
  inp.addEventListener('keydown', (ev) => { if (ev.key === 'Enter' && (n.on || {}).enter) { ev.preventDefault(); runActions(n.on.enter, c.scope); } });
  return [el('pre', { id: 'log' }, T(n, 'log', c)), el('form', { id: 'console', onsubmit: (e) => e.preventDefault() }, el('span', { class: 'green b' }, '❯'), ' ', inp)];
};
R.Empty = (n, c) => el('div', { class: 'empty' }, T(n, 'text', c));
R.Details = (n, c) => el('details', null, el('summary', null, T(n, 'summary', c)), kids(n, c));
R.Pre = (n, c) => el('pre', null, T(n, 'text', c));
R.Hairline = () => el('div', { class: 'hairline', style: 'height:1px;background:var(--line)' });

/* project map: the prototype's 2x2 cards joined by probe chips, or a list */
R.ProjectCard = (n, c) => {
  const p = P(n);
  const i = p.markIndex || 0;
  const [acc, wash, icon] = [['#2d62db', '#e8efff', 'cube'], ['#8345cc', '#f3eaff', 'branch'], ['#007c76', '#def6f1', 'flask'], ['#c36a20', '#fff1df', 'grid']][i % 4];
  const tone = T(n, 'tone', c);
  const known = ['running', 'waiting', 'queued', 'idle', 'paused', 'done'].includes(tone);
  const b = el('button', { type: 'button', class: 'node' },
    el('span', { class: 'flex' }, el('span', { class: 'mark', style: '--accent:' + acc + ';--wash:' + wash }, ico(icon)),
      el('span', { class: 'grow name clip' }, T(n, 'name', c)), el('span', { class: 'pill' + (known ? ' ' + tone : '') }, T(n, 'status', c))),
    el('span', { class: 'desc clip', title: T(n, 'task', c) }, T(n, 'task', c)),
    el('span', { class: 'tail' }, T(n, 'agent', c), p.progress !== undefined && T(n, 'progress', c) !== '' ? [el('span', { class: 'track' }, el('span', { style: 'width:' + T(n, 'progress', c) + '%' })), T(n, 'progress', c) + '%'] : null));
  return bind(b, n, c);
};
R.ProjectMap = (n, c) => {
  const p = P(n);
  const list = p.list ? truthy(readPath(p.list, c.scope)) : false;
  const projects = readPath(p.projects, c.scope) || [];
  const probes = p.probes ? readPath(p.probes, c.scope) || [] : [];
  const cards = projects.slice(0, list ? projects.length : 4).map((pr, i) => {
    const b = R.ProjectCard({ props: {
      name: pr.n, status: pr.statusLabel, tone: pr.status, task: pr.task, agent: pr.hasJob ? pr.agent : 'Ready for a new task',
      progress: pr.hasJob ? String(pr.pct) : '', markIndex: pr.markIndex }, on: (n.on || {}).select ? { click: n.on.select } : null }, Object.assign({}, c, { scope: Object.assign({}, c.scope, { p: pr, p_i: i, i }) }));
    if (!list) b.style.gridArea = (i < 2 ? 1 : 3) + ' / ' + (i % 2 ? 3 : 1);
    return b;
  });
  if (list) return el('div', { class: 'listmap' }, cards);
  const areas = ['1/2', '2/1', '2/3', '3/2'];
  const chips = probes.slice(0, 4).map((e, i) => {
    const b = el('button', { type: 'button', class: 'probe ' + (i === 1 || i === 2 ? 'vert ' : '') + (i === 3 ? 'rev ' : '') + (e.on ? '' : 'off'),
      title: e.tip || '', style: 'grid-area:' + areas[i] }, el('i'), el('span', null, ico('target'), e.label));
    const onProbe = (n.on || {}).probe || (n.on || {}).change;
    if (onProbe) b.addEventListener('click', () => runActions(onProbe, Object.assign({}, c.scope, { e, e_i: i, i })));
    return b;
  });
  const center = el('button', { type: 'button', class: 'mapcenter', style: 'grid-area:2/2' }, 'LINKZ');
  const onCenter = (n.on || {}).center || (n.on || {}).click;
  if (onCenter) center.addEventListener('click', () => runActions(onCenter, c.scope));
  return el('div', { class: 'map' }, cards, chips, center);
};

/* ---------- plot (port of plotX) ---------- */

const SERIES_COLORS = ['#56d6b7', '#ab99ff', '#ffbf6a'];
R.Plot = (n, c) => {
  const p = P(n);
  const rows = readPath(p.rows, c.scope) || [];
  const xf = p.x;
  let series = (p.series || []).filter((s) => !s.when || evalCond(s.when, c.scope));
  const fmt = (x) => Number(Number(x).toPrecision(4));
  const val = (r, f) => { const v = getIn(r, f); return v === MISSING ? NaN : Number(v); };
  const sel = p.selected ? readPath(p.selected, c.scope) : null;
  const xs = rows.map((r) => val(r, xf));
  const data = series.map((s) => {
    if (s.fn) {
      // a computed series: fn is a small formula of x (the row's x) and a (the series' own 'a')
      if (!/^[xa0-9.+\-*\/() ]*(exp\([xa0-9.+\-*\/() ]*\)[xa0-9.+\-*\/() ]*)*$/.test(s.fn)) throw new PathError('series fn "' + s.fn + '" is not a plain formula of x and a');
      const f = new Function('x', 'a', 'exp', 'return ' + s.fn);
      const a = s.a !== undefined ? Number(argv(s.a, c.scope)) : 0;
      return xs.map((x) => f(x, a, Math.exp));
    }
    return rows.map((r, i) => (s.every && i % s.every ? NaN : val(r, s.field)));
  });
  const ys = data.flat().filter(Number.isFinite);
  const lo = Math.min(...xs), hi = Math.max(...xs);
  let low = Math.min(...ys), high = Math.max(...ys);
  if (p.limit) { low = Math.min(-p.limit * 1.2, low); high = Math.max(p.limit * 1.2, high); }
  const pad = (high - low || 1) * 0.12; low -= pad; high += pad;
  const Xp = (x) => 78 + 625 * (x - lo) / (hi - lo || 1), Yp = (y) => 22 + 255 * (high - y) / (high - low);
  const parts = [];
  for (let i = 0; i < 5; i++) {
    const y = low + (high - low) * i / 4, x = lo + (hi - lo) * i / 4;
    parts.push('<path d="M78 ' + Yp(y) + 'H703" stroke="#313441"/><text x="66" y="' + (Yp(y) + 4) + '" text-anchor="end">' + fmt(y) + '</text><text x="' + Xp(x) + '" y="300" text-anchor="middle">' + fmt(x) + '</text>');
  }
  if (p.limit) for (const y of [-p.limit, p.limit]) parts.push('<path d="M78 ' + Yp(y) + 'H703" stroke="#f3b363" stroke-dasharray="5 4"/><text fill="#f3b363" x="655" y="' + (Yp(y) - 6) + '">' + y + '%</text>');
  const si = (sel !== null && sel !== undefined && sel !== '' && typeof sel === 'number' && sel >= 0 && sel < rows.length) ? sel : -1;
  if (si >= 0 && Number.isFinite(xs[si])) parts.push('<path d="M' + Xp(xs[si]) + ' 20V278" stroke="#b09af8" stroke-dasharray="4 4"/>');
  series.forEach((s, k) => {
    const col = (s.color ? tok(s.color) : null) || SERIES_COLORS[k % 3];
    const pts = data[k].map((v, i) => [Xp(xs[i]), Yp(v), i, v]).filter((q) => Number.isFinite(q[1]));
    parts.push('<polyline points="' + pts.map(([x, y]) => x + ',' + y).join(' ') + '" fill="none" stroke="' + col + '" stroke-width="2.3" opacity=".92"/>');
    const name = txt(s.name || s.field, c.scope);
    pts.forEach(([x, y, i, v]) => parts.push('<circle cx="' + x + '" cy="' + y + '" r="' + (i === si ? 7 : rows.length > 80 ? 2.5 : 4.7) + '" fill="' + (p.limit && Math.abs(v) > p.limit ? '#ff839b' : col) + '" stroke="' + (i === si ? 'white' : '#161821') + '" stroke-width="1.5" data-pt="' + i + '"><title>' + esc(name) + ' · ' + xs[i] + ' → ' + fmt(v) + '</title></circle>'));
    parts.push('<text x="' + (80 + k * 212) + '" y="330" fill="' + col + '">● ' + esc(name.slice(0, 24)) + '</text>');
  });
  const wrap = html('div', { class: 'chartwrap' }, '<svg class="plot" viewBox="0 0 740 350" fill="#aeb6ce" font-size="12">' + parts.join('') + '</svg>');
  wrap.querySelectorAll('[data-pt]').forEach((pt) => pt.addEventListener('click', () => {
    const i = Number(pt.getAttribute('data-pt'));
    runActions(p.pointAction, Object.assign({}, c.scope, { i, row: rows[i] }));
  }));
  return wrap;
};

/* ---------- graph (port of graphX, dragX, transformX) ---------- */

const KIND_ICON = { Dataset: 'grid', Claim: 'target', Hypothesis: 'branch', Run: 'play', Experiment: 'flask', Conflict: 'alert', Finding: 'check', Project: 'cube', Model: 'code', Parameter: 'gear' };
let panLocal = { dx: 0, dy: 0 };
R.Graph = (n, c) => {
  const p = P(n);
  const g = readPath(p.graph, c.scope);
  if (!g) throw new PathError('graph has no value');
  const records = p.records ? readPath(p.records, c.scope) || {} : {};
  const focus = p.focus ? readPath(p.focus, c.scope) : null;
  const edgeSel = p.edge ? readPath(p.edge, c.scope) : -1;
  const isolated = p.isolated ? truthy(readPath(p.isolated, c.scope)) : false;
  const zoom = p.zoom ? Number(readPath(p.zoom, c.scope)) || 1 : 1;
  const pos = {};
  for (const nd of g.nodes) pos[nd.id] = [nd.x, nd.y];
  const shown = new Set([focus]);
  for (const e of g.edges) if (e.a === focus || e.b === focus) { shown.add(e.a); shown.add(e.b); }
  let svg = '<defs><marker id="arr" markerWidth="7" markerHeight="7" refX="6" refY="3" orient="auto"><path d="M0 0L6 3L0 6Z" fill="#9ca2bc"/></marker></defs>';
  g.edges.forEach((e, k) => {
    if (isolated && e.a !== focus && e.b !== focus) return;
    const [x, y] = pos[e.a], [u, v] = pos[e.b];
    const d = Math.hypot(u - x, v - y), cx = (u - x) / d, cy = (v - y) / d;
    let m = (x + u) / 2, nn = (y + v) / 2;
    if (Math.abs(cx) < 0.15) { m += 43; nn += 12; }
    m += e.labelDx || 0; nn += e.labelDy || 0;
    const t = e.t, i = e.i === undefined ? k : e.i;
    const col = i === edgeSel ? '#eee' : t === 'supports' ? '#54d7b4' : t === 'challenges' ? '#ff8b9b' : '#838ca9';
    const line = 'M' + (x + cx * 31) + ' ' + (y + cy * 31) + ' L' + (u - cx * 34) + ' ' + (v - cy * 34);
    svg += '<g role="button" tabindex="0" data-edge="' + i + '"><title>' + esc(e.a + ' → ' + e.b + ' · ' + t) + '</title><path d="' + line + '" stroke="transparent" stroke-width="16"/><path d="' + line + '" stroke="' + col + '" stroke-width="' + (i === edgeSel ? 2.8 : 1.55) + '" marker-end="url(#arr)" ' + (t === 'challenges' ? 'stroke-dasharray="6 4"' : '') + '/><rect x="' + (m - t.length * 3.6 - 6) + '" y="' + (nn - 11) + '" width="' + (t.length * 7.2 + 12) + '" height="22" rx="5" fill="#1a1c27"/><text x="' + m + '" y="' + (nn + 4) + '" text-anchor="middle" fill="' + col + '" font-size="12">' + esc(t) + '</text></g>';
  });
  for (const nd of g.nodes) {
    const k = nd.id;
    if (isolated && !shown.has(k)) continue;
    const r = records[k] || {};
    const kind = r.kind || nd.kind || '', title = r.title || nd.title || '';
    const col = tok(r.color) || tok(kind) || '#9dacf9';
    const sel = k === focus && edgeSel < 0;
    const icon = r.icon || KIND_ICON[kind] || 'cube';
    svg += '<g role="button" tabindex="0" transform="translate(' + nd.x + ' ' + nd.y + ')" data-pick="' + esc(k) + '"><title>' + esc(title) + ' · inspect</title><circle r="' + (sel ? 43 : 32) + '" fill="' + col + '" opacity="' + (sel ? 0.12 : 0.045) + '"/><circle class="halo" r="' + (sel ? 34 : 27) + '" fill="#1c1f2c" stroke="' + col + '" stroke-width="' + (sel ? 2 : 1.3) + '"/><circle r="24" fill="' + col + '" opacity=".13"/><svg x="-13" y="-13" width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="' + col + '" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="' + iconPath(icon) + '"/></svg><g stroke="#171923" stroke-width="5" paint-order="stroke" text-anchor="middle"><text y="54" font-size="15" font-weight="650" fill="' + col + '">' + esc(k) + '</text>' + (kind === 'Project' ? '' : '<text y="72" font-size="13" fill="#d2d6e5">' + esc(title) + '</text>') + '</g></g>';
  }
  const panOf = (key, fallback) => (p[key] ? Number(readPath(p[key], c.scope)) || 0 : fallback);
  const getPan = () => [panOf('panX', panLocal.dx), panOf('panY', panLocal.dy)];
  const setPan = (x, y) => {
    panLocal = { dx: x, dy: y };
    if (p.panX) setPath(p.panX.replace(/^\$/, ''), x, c.scope);
    if (p.panY) setPath(p.panY.replace(/^\$/, ''), y, c.scope);
  };
  const mesh = html('div', { class: 'mesh' }, '<svg id="network" aria-label="Select a node or relation to inspect it" viewBox="0 0 800 455"><g id="scene">' + svg + '</g></svg>');
  const net = mesh.querySelector('#network'), scene = mesh.querySelector('#scene');
  const transform = () => { const [dx, dy] = getPan(); scene.setAttribute('transform', 'translate(' + (400 * (1 - zoom) + dx) + ' ' + (225 * (1 - zoom) + dy) + ') scale(' + zoom + ')'); };
  transform();
  // events: select = a node was picked (@id, @kind); click = an edge was picked (@i). The model's actions set the state.
  mesh.querySelectorAll('[data-pick]').forEach((g2) => g2.addEventListener('click', () => {
    const id = g2.getAttribute('data-pick');
    runActions((n.on || {}).select, Object.assign({}, c.scope, { id, kind: (records[id] || {}).kind || '' }));
  }));
  mesh.querySelectorAll('[data-edge]').forEach((g2) => g2.addEventListener('click', () => {
    runActions((n.on || {}).click, Object.assign({}, c.scope, { i: Number(g2.getAttribute('data-edge')) }));
  }));
  net.onwheel = (e) => {
    if (!p.zoom) return;
    e.preventDefault();
    setPath(p.zoom.replace(/^\$/, ''), Math.max(0.5, Math.min(3, zoom * (e.deltaY < 0 ? 1.1 : 1 / 1.1))), c.scope);
    render();
  };
  let start = null;
  net.onpointerdown = (e) => { if (e.target.closest('[data-pick],[data-edge]')) return; const [dx, dy] = getPan(); start = [e.clientX, e.clientY, dx, dy]; net.setPointerCapture(e.pointerId); };
  net.onpointermove = (e) => { if (!start) return; const r = 1 / net.getScreenCTM().a; setPan(start[2] + (e.clientX - start[0]) * r, start[3] + (e.clientY - start[1]) * r); transform(); };
  net.onpointerup = net.onpointercancel = () => { start = null; };
  net.onkeydown = (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); const t = e.target.closest('[data-pick],[data-edge]'); if (t) t.dispatchEvent(new MouseEvent('click', { bubbles: true })); } };
  const zbtn = (label, f) => el('button', { type: 'button', onclick: () => {
    if (!p.zoom) return;
    const z = f === 0 ? 1 : Math.max(0.5, Math.min(3, zoom * f));
    setPath(p.zoom.replace(/^\$/, ''), z, c.scope);
    if (f === 0) setPan(0, 0);
    render();
  } }, label);
  mesh.append(el('div', { class: 'zoom' }, zbtn('−', 0.8), zbtn('Fit', 0), zbtn('+', 1.25)));
  return mesh;
};

/* ---------- origin overlay ---------- */

let OVERLAY = /(^|[#&])overlay=1/.test(location.hash);
const ORIGIN_COLORS = { static: '#9aa3b8', simulated: '#ffb86b', recorded: '#56d6b7', computed: '#79baff', declared: '#b29afa', absent: '#ff889f', none: '#ffffff' };
const NO_BADGE = new Set(['INPUT', 'SELECT', 'TEXTAREA', 'svg', 'SVG', 'TR', 'TABLE', 'TBODY', 'THEAD', 'IMG', 'OPTION', 'DIALOG', 'HR']);
function applyOverlay() {
  document.body.classList.toggle('ov', OVERLAY);
  document.querySelectorAll('.ov-badge').forEach((b) => b.remove());
  let legend = document.getElementById('ov-legend');
  if (legend) legend.remove();
  if (!OVERLAY) return;
  for (const e of document.querySelectorAll('[data-ov-origin]')) {
    const col = ORIGIN_COLORS[e.getAttribute('data-ov-origin')] || '#fff';
    e.style.outline = '2px ' + (e.hasAttribute('data-ov-own') ? 'solid ' : 'dashed ') + col;
    e.style.outlineOffset = '-2px';
    if (NO_BADGE.has(e.tagName)) continue;
    if (getComputedStyle(e).position === 'static') e.style.position = 'relative';
    const b = el('span', { class: 'ov-badge', style: 'background:' + col }, e.getAttribute('data-ov-badge'));
    e.append(b);
  }
  legend = el('div', { id: 'ov-legend' }, el('b', null, 'Origin overlay'), ' (Alt+O)',
    Object.entries(ORIGIN_COLORS).filter(([k]) => k !== 'none').map(([k, col]) => el('div', null, el('i', { style: 'background:' + col }), k)),
    el('div', { class: 'ovnote' }, 'solid: own origin · dashed: own plan, inherited origin'));
  document.body.append(legend);
}

/* ---------- main render ---------- */

const pendingModals = [];
function render() {
  const app = document.getElementById('app');
  // remember focus and scroll positions of identified elements
  const active = document.activeElement;
  const focusKey = active && active.closest && active.closest('[data-nid]') ? active.closest('[data-nid]').getAttribute('data-nid') : null;
  const sel = active && typeof active.selectionStart === 'number' ? [active.selectionStart, active.selectionEnd] : null;
  const scrolls = [];
  document.querySelectorAll('[data-nid],#views,#docs,main,#tree,#inspect,.xmain,.listmap,.feedlist,.list,#log').forEach((e) => {
    if (e.scrollTop || e.scrollLeft) scrolls.push([e.getAttribute('data-nid') || (e.id ? '#' + e.id : '.' + e.className), e.scrollTop, e.scrollLeft]);
  });
  pendingModals.length = 0;
  const root = TPL[M.root];
  let nodes;
  if (!root) nodes = [errBox({ id: 'root' }, 'root template ' + M.root + ' does not exist')];
  else nodes = renderNode(root.node, { scope: {}, origin: root.file.origin, plan: root.file.plan, depth: 0 });
  app.replaceChildren(...nodes);
  for (const [key, top, left] of scrolls) {
    const e = key[0] === '#' || key[0] === '.' ? document.querySelector(key[0] === '#' ? key : key.split(' ').map((x) => '.' + x).join('').replace(/^\.\./, '.')) : document.querySelector('[data-nid="' + key + '"]');
    if (e) { e.scrollTop = top; e.scrollLeft = left; }
  }
  for (const d of pendingModals) { try { d.showModal(); } catch (e) { d.setAttribute('open', ''); } }
  if (pendingModals.length) {
    const first = pendingModals[0].querySelector('input,textarea');
    if (first && !focusKey) first.focus();
  }
  const target = pendingFocus || focusKey;
  pendingFocus = null;
  if (target) {
    const e = document.querySelector('[data-nid="' + target + '"]');
    const f = e && (e.matches('input,textarea,select,button') ? e : e.querySelector('input,textarea,select'));
    if (f) { f.focus(); if (sel && f === active && f.setSelectionRange) { try { f.setSelectionRange(sel[0], sel[1]); } catch (_) { /* not a text field */ } } }
  }
  applyOverlay();
}

/* ---------- keys ---------- */

function keyMatches(spec, ev) {
  const parts = spec.split('+').map((s) => s.trim().toLowerCase());
  const key = parts.pop();
  const want = { ctrl: parts.includes('ctrl'), alt: parts.includes('alt'), shift: parts.includes('shift') };
  if (want.ctrl !== (ev.ctrlKey || ev.metaKey) || want.alt !== ev.altKey || want.shift !== ev.shiftKey) return false;
  return ev.key.toLowerCase() === key;
}
document.addEventListener('keydown', (ev) => {
  if (ev.altKey && ev.key.toLowerCase() === 'o') { ev.preventDefault(); OVERLAY = !OVERLAY; applyOverlay(); return; }
  for (const k of M.keys || []) {
    if (!keyMatches(k.key, ev)) continue;
    if (ST.dialog && k.key !== 'Escape') return;
    ev.preventDefault();
    runActions(k.do, {});
    return;
  }
});

/* ---------- start ---------- */

try {
  initState();
  render();
  // test hook: #clicks=sel1;sel2|N;... clicks matching elements in order (N = which match, default 0),
  // then exposes the state as body[data-state]; used by tools/mockup.py to check interactions headless
  const cl = new URLSearchParams(location.hash.replace(/^#/, '')).get('clicks');
  if (cl) {
    for (const step of cl.split(';')) {
      const [sel, idx] = step.split('|');
      const els = document.querySelectorAll(sel);
      const target = els[Number(idx || 0)];
      if (!target) throw new Error('clicks: nothing matches ' + step);
      target.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
    }
  }
  document.body.dataset.state = JSON.stringify(ST);
} catch (e) {
  document.title = 'ERR ' + e.message;
  console.error(e);
  document.getElementById('app').append(errBox({ id: 'viewer' }, e.message));
}
