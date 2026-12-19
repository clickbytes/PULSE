'use strict';
/* PULSE mockup viewer. Reads the bundled model (mockup.json, state, data, templates)
   and draws it with the prototype's CSS. Every component type is a small function in R.
   Unknown types and broken paths draw a red box naming the node; nothing fails silently. */

const MODEL = JSON.parse(document.getElementById('model').textContent);
const M = MODEL['mockup.json'];
const NS = 'http://www.w3.org/2000/svg';
const DATA_META = new Set(['$schema', 'id', 'doc', 'origin', 'source']);

const TPL = {}, DATA = {};
/* a model lists its files as written (../model/tokens.json for a shared one); @canon gives each
   the path after the last model/ or <model>/ folder, which says what the file is */
const CANON = MODEL['@canon'] || {};
const canonOf = (rel) => CANON[rel] || rel;
const byCanon = (name) => { const rel = M.files.find((r) => canonOf(r) === name); return (rel && MODEL[rel]) || {}; };
const TOK = byCanon('tokens.json');
const ICONS = byCanon('icons.json').icons || {};
const STATE_DEFS = byCanon('state.json').variables || {};
for (const rel of M.files) {
  const d = MODEL[rel];
  if (!d) continue;
  if (/^(screens|documents)\//.test(canonOf(rel))) {
    for (const [k, v] of Object.entries(d.templates || {})) TPL[d.id + '.' + k] = { node: v, file: d };
  } else if (/^data\//.test(canonOf(rel))) {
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
    for (const [n, a] of p.filters) v = n === 'text' ? (v ? interpolate(toText(v), scope) : '') : applyFilter(n, a, v);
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
function resetState() {
  for (const [k, d] of Object.entries(STATE_DEFS)) ST[k] = clone(d.default === undefined ? null : d.default);
}
/** choose a panel and open the place it lives in; only the registry framework.panels knows that place */
function showPanel(id) {
  const F = readPath('framework', {});
  const panel = F && F.panels && F.panels[id];
  if (!panel) throw new PathError('framework.panels has no ' + id);
  const place = F.places[panel.place];
  if (place.chosen) ST[place.chosen] = id;
  if (place.open) ST[place.open] = true;
}
/** the state of a shot or a scenario step: "show" names panels, the rest are state variables */
function applyState(over) {
  for (const id of over.show || []) showPanel(id);
  for (const [k, v] of Object.entries(over)) if (k !== 'show') ST[k] = clone(v);
}
const SCEN = M.scenarios || {};
let PLAY = null;      // the scenario being played: {name, step}
let LISTING = false;  // the Alt+S list of scenarios is open
/** show step n (1-based) of a scenario: the defaults, then the step's state */
function playStep(name, n) {
  const sc = SCEN[name];
  if (!sc || !sc.steps.length) { console.error('unknown scenario', name); return false; }
  n = Math.max(1, Math.min(sc.steps.length, Number(n) || 1));
  resetState();
  applyState(sc.steps[n - 1].state || {});
  PLAY = { name, step: n };
  LISTING = false;
  try { history.replaceState(null, '', '#scenario=' + encodeURIComponent(name) + '&step=' + n); } catch (_) { /* a file URL may refuse */ }
  return true;
}
function initState() {
  resetState();
  const params = new URLSearchParams(location.hash.replace(/^#/, ''));
  const shot = params.get('shot');
  if (shot) {
    const over = (M.shots || {})[shot];
    if (!over) console.error('unknown shot', shot);
    else applyState(over);
  }
  if (params.get('scenario')) playStep(params.get('scenario'), params.get('step') || 1);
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
    case 'show': showPanel(String(argv(a.panel, scope))); break;
    case 'open': {
      const o = M.open;
      if (!o) throw new PathError('this model has no "open" block in mockup.json');
      let k = String(argv(a.doc, scope));
      if (o.redirect && Object.prototype.hasOwnProperty.call(o.redirect, k)) k = o.redirect[k];
      if ('lab' in ST && ST.lab !== 0) break; // the SEED study lives in lab 0 (the prototype's seedLab)
      // editor group 2, when it has the focus, keeps its own list (the variables named like the first with a 2)
      const second = ST.split && ST.group === 2 && (o.tabs + '2') in ST && (o.current + '2') in ST;
      const tabs = second ? o.tabs + '2' : o.tabs, cur = second ? o.current + '2' : o.current;
      if (!ST[tabs].includes(k)) ST[tabs].push(k);
      ST[cur] = k;
      hideDialog();
      if (Number.isInteger(o.view)) ST.view = o.view;
      break;
    }
    case 'close': {
      const o = M.open;
      if (!o) throw new PathError('this model has no "open" block in mockup.json');
      const k = String(argv(a.doc, scope));
      if ((o.pinned || []).includes(k)) break;
      const lists = [[o.tabs, o.current]];
      if ((o.tabs + '2') in ST && (o.current + '2') in ST) lists.push([o.tabs + '2', o.current + '2']);
      if (ST.group === 2) lists.reverse();
      const hit = lists.find(([t]) => ST[t].includes(k));
      if (!hit) break;
      const [tabs, cur] = hit;
      const n = ST[tabs].indexOf(k);
      ST[tabs].splice(n, 1);
      if (ST[cur] === k) ST[cur] = ST[tabs][n - 1] || (o.pinned || [])[0] || ST[tabs][0] || null;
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
  return renderNode(t.node, { scope, origin: t.file.origin, plan: t.file.plan, depth: (c.depth || 0) + 1, tabKind: null, wb: c.wb, tree: c.tree });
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
  if (c.wb) return workbenchTreeItem(n, c, label);
  const cls = [p.level ? 'sub' : '', p.muted ? 'mut' : '', COND(n, 'selected', c) ? 'selected' : ''].filter(Boolean).join(' ');
  return bind(el('button', { type: 'button', class: cls, title: label },
    p.icon ? ico(T(n, 'icon', c)) : null, el('span', { class: 'grow clip' }, label), slotOf(n, 'trail', c)), n, c);
};
/** TreeItem in the workbench: twisty, kind-coloured icon, label, muted description, trailing nodes, problem decoration */
function workbenchTreeItem(n, c, label) {
  const p = P(n);
  const col = p.color ? tok(T(n, 'color', c)) : null;
  const hasTw = p.twisty === undefined ? p.expanded !== undefined : COND(n, 'twisty', c);
  const open = p.expanded !== undefined && COND(n, 'expanded', c);
  const dec = p.decoration === undefined ? null : sevColor(T(n, 'decoration', c));
  const level = Number(typeof p.level === 'string' ? T(n, 'level', c) : p.level || 0);
  const cls = ['wb-ti', COND(n, 'selected', c) ? 'on' : '', p.muted !== undefined && COND(n, 'muted', c) ? 'mut' : '',
    p.strong !== undefined && COND(n, 'strong', c) ? 'strong' : ''].filter(Boolean).join(' ');
  const tip = p.summary !== undefined || p.exact !== undefined;
  // one mark per row: its own, or while it is folded the first mark of what is inside
  const own = p.mark === undefined ? '' : T(n, 'mark', c);
  const mark = own || (hasTw && !open && p.innerMark !== undefined ? T(n, 'innerMark', c) : '');
  const hint = own ? T(n, 'markHint', c) : mark ? 'Inside: ' + T(n, 'innerHint', c) : '';
  const tw = hasTw ? el('span', { class: 'wb-twb' }, ico(open ? 'down' : 'chev', 'wb-tw')) : el('span', { class: 'wb-tw0' });
  const on = n.on || {};
  const row = bind(el('button', { type: 'button', class: cls, title: tip ? null : label, style: '--lv:' + level, role: 'treeitem',
    'aria-level': c.tree ? String(level + 1) : null, 'aria-selected': c.tree && p.selected !== undefined ? String(COND(n, 'selected', c)) : null,
    'aria-expanded': hasTw ? String(open) : null, 'data-key': p.key === undefined ? null : T(n, 'key', c) },
  tw,
  p.icon ? tinted(ico(T(n, 'icon', c), 'wb-ti-i'), col) : null,
  el('span', { class: 'wb-ti-l clip' }, label),
  p.description === undefined ? null : el('span', { class: 'wb-ti-d clip' }, T(n, 'description', c)),
  el('span', { class: 'grow' }), slotOf(n, 'trail', c),
  mark ? treeMark(mark, own ? T(n, 'markCount', c) : '', hint) : null,
  dec ? el('i', { class: 'wb-dec', style: 'background:' + dec }) : null), n, c);
  if (hasTw && on.toggle) {
    row.wbToggle = () => runActions(on.toggle, c.scope);
    tw.addEventListener('click', (ev) => { ev.preventDefault(); ev.stopPropagation(); row.wbToggle(); });
  }
  if (tip) {
    const card = () => treeCard(n, c, label, col);
    bindCard(row, card);
    if (p.cardOpen !== undefined && COND(n, 'cardOpen', c)) afterRender.push(() => openCard(row, card));
  }
  return row;
}
/** the marks of a tree row (docs/EXPLORER-PL.md D7): shape, colour and words; there is no mark for "all is well" */
const TREE_MARKS = { missing: ['missing', '#ffc476', 'a folder was not found'], decision: ['tension', '#b69afa', 'needs your decision'],
  over: ['above', '#ff7a8f', 'over the limit'], changed: ['changed', '#79baff', 'changed since you looked'] };
function treeMark(name, count, hint) {
  const m = TREE_MARKS[name];
  if (!m) throw new PathError('unknown tree mark ' + name);
  return el('span', { class: 'wb-tm', style: 'color:' + m[1], title: hint || m[2], 'aria-label': (count ? count + ', ' : '') + (hint || m[2]) },
    glyph(m[0], 'wb-tmg'), count || null);
}
/** the same mark outside the tree, with its words in the tooltip */
R.Mark = (n, c) => treeMark(T(n, 'mark', c), T(n, 'count', c), T(n, 'hint', c));
/** the card of a tree row: the short name, what it is in plain words, and the exact words of the record */
function treeCard(n, c, label, col) {
  const exact = T(n, 'exact', c), summary = T(n, 'summary', c), so = T(n, 'summaryOrigin', c);
  return el('div', { class: 'wb-card', role: 'tooltip', style: col ? '--k:' + col : null },
    el('div', { class: 'wb-card-h' }, el('span', { class: 'wb-kind' }, T(n, 'kind', c)), el('b', null, label), P(n).description === undefined ? null : el('span', { class: 'wb-card-c' }, T(n, 'description', c))),
    summary ? el('p', null, summary, ' ', so ? originBadge(so, 'short text written for the mockup') : null) : null,
    P(n).mark !== undefined && T(n, 'mark', c) ? el('div', { class: 'wb-card-m' }, treeMark(T(n, 'mark', c), '', ''), T(n, 'markHint', c)) : null,
    exact ? [el('div', { class: 'wb-card-l' }, T(n, 'exactLabel', c) || 'Exact words'), el('p', { class: 'wb-card-x' }, exact)] : null);
}
let CARD = null, cardTimer = null;
function closeCard() { clearTimeout(cardTimer); if (CARD) { CARD.remove(); CARD = null; } }
function openCard(row, make) {
  closeCard();
  CARD = make();
  document.body.append(CARD);
  const r = row.getBoundingClientRect(), h = CARD.offsetHeight;
  CARD.style.left = (r.right + 4) + 'px';
  CARD.style.top = Math.max(8, Math.min(r.top - 6, innerHeight - h - 8)) + 'px';
  CARD.addEventListener('mouseenter', () => clearTimeout(cardTimer));
  CARD.addEventListener('mouseleave', closeCard);
}
/** open on hover or keyboard focus, stay open while the pointer is on the card, close on Esc (WCAG 1.4.13) */
function bindCard(row, make) {
  const later = (f, ms) => { clearTimeout(cardTimer); cardTimer = setTimeout(f, ms); };
  row.addEventListener('mouseenter', () => later(() => openCard(row, make), 350));
  row.addEventListener('mouseleave', () => later(closeCard, 150));
  row.addEventListener('focus', () => { if (row.matches(':focus-visible')) later(() => openCard(row, make), 350); });
  row.addEventListener('blur', closeCard);
}
/** A tree: one tab stop, arrow keys as in the W3C tree view pattern. Moving the focus does not open anything; Enter does. */
let typed = '', typedTimer = null;
R.Tree = (n, c) => {
  const box = el('div', { class: 'wb-tree', role: 'tree', 'data-scroll': 'tree', 'aria-label': T(n, 'label', c) }, kids(n, Object.assign({}, c, { tree: true })));
  const rows = () => [...box.querySelectorAll('.wb-ti')];
  const stop = rows().find((r) => r.classList.contains('on')) || rows()[0];
  rows().forEach((r) => r.setAttribute('tabindex', r === stop ? '0' : '-1'));
  const focus = (r) => { if (!r) return; rows().forEach((x) => x.setAttribute('tabindex', x === r ? '0' : '-1')); r.focus(); };
  box.addEventListener('keydown', (ev) => {
    if (ev.ctrlKey || ev.altKey || ev.metaKey) return;
    const rs = rows(), i = rs.indexOf(ev.target.closest('.wb-ti')), r = rs[i];
    if (!r) return;
    const level = (x) => Number(x.getAttribute('aria-level')), open = r.getAttribute('aria-expanded');
    let to = null;
    if (ev.key === 'ArrowDown') to = rs[i + 1];
    else if (ev.key === 'ArrowUp') to = rs[i - 1];
    else if (ev.key === 'Home') to = rs[0];
    else if (ev.key === 'End') to = rs[rs.length - 1];
    else if (ev.key === 'ArrowRight') { if (open === 'false' && r.wbToggle) r.wbToggle(); else if (open === 'true' && rs[i + 1] && level(rs[i + 1]) > level(r)) to = rs[i + 1]; }
    else if (ev.key === 'ArrowLeft') { if (open === 'true' && r.wbToggle) r.wbToggle(); else to = rs.slice(0, i).reverse().find((x) => level(x) < level(r)); }
    else if (ev.key === 'Escape' && CARD) { ev.stopPropagation(); closeCard(); }
    else if (ev.key.length === 1 && /\S/.test(ev.key)) {
      clearTimeout(typedTimer);
      typed += ev.key.toLowerCase();
      typedTimer = setTimeout(() => { typed = ''; }, 700);
      const from = i + (typed.length > 1 ? 0 : 1);
      to = [...rs.slice(from), ...rs.slice(0, from)].find((x) => x.querySelector('.wb-ti-l').textContent.toLowerCase().startsWith(typed));
    } else return;
    ev.preventDefault();
    focus(to);
  });
  return box;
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
  // style "inline": the children flow as one paragraph, a single space between them (Term, Text, OriginBadge)
  if (sc.includes('inline')) {
    const out = [];
    kids(n, c).forEach((k, i) => { if (i) out.push(document.createTextNode(' ')); out.push(k); });
    return el('div', { class: 'wb-inline' }, out);
  }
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
R.StatusBar = (n, c) => (c.wb ? el('div', { class: 'wb-statusbar' }, kids(n, c)) : el('footer', { class: 'flex' }, kids(n, c)));
R.Dialog = (n, c) => {
  // a dialog that holds a PaletteList is the quick-open panel: input, mode chips and list in one card
  const hasPal = (x) => !!x && typeof x === 'object' && (x.type === 'PaletteList' || [].concat(x.children || []).some(hasPal));
  const d = el('dialog', { id: 'modal', class: hasPal(n) ? 'wb-paldlg' : null },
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
    title: T(n, 'hint', c) || (c.wb && label ? label : null), disabled }, content);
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
  const rows = readPath(p.rows, c.scope) || [];
  const src = Array.isArray(rows) ? rows : Object.entries(rows).map(([key, value]) => ({ key, value }));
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
      return el('td', { style: [col.align ? 'text-align:' + col.align : '', col.wrap ? 'white-space:normal' : '', color ? 'color:' + color : ''].filter(Boolean).join(';') || null }, String(v));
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
  const k = T(n, 'kind', c);
  // the prototype draws an unchanged line (= ...) in the plus style too; inside a Workbench it is a neutral grey line
  if (c.wb && (k === 'equal' || k === 'same')) return el('div', { class: 'equal' }, T(n, 'text', c));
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
    svg += '<g role="button" tabindex="0" transform="translate(' + nd.x + ' ' + nd.y + ')" data-pick="' + esc(k) + '"><title>' + esc(title) + ' · inspect</title><circle r="' + (sel ? 43 : 32) + '" fill="' + col + '" opacity="' + (sel ? 0.12 : 0.045) + '"/><circle class="halo" r="' + (sel ? 34 : 27) + '" fill="#1c1f2c" stroke="' + col + '" stroke-width="' + (sel ? 2 : 1.3) + '"/><circle r="24" fill="' + col + '" opacity=".13"/><svg x="-13" y="-13" width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="' + col + '" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="' + iconPath(icon) + '"/></svg><g stroke="#171923" stroke-width="5" paint-order="stroke" text-anchor="middle"><text y="54" font-size="15" font-weight="650" fill="' + col + '">' + esc(k) + '</text>' + (kind === 'Project' ? '' : '<text y="72" font-size="13" fill="#d2d6e5">' + esc(title.length > 30 ? title.slice(0, 29) + '\u2026' : title) + '</text>') + '</g></g>';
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

/* ---------- workbench (mockup v2): the IDE-style frame and its widgets ----------
   Everything here draws only when a model uses these types; the v1 types above are untouched.
   Inside a Workbench the context carries wb:true, which switches TreeItem and StatusBar to the
   workbench look. Glyphs the model's icon set lacks (severity, check states, lightbulb) are drawn here. */

const WBC = { err: '#ff7a8f', warn: '#ffc476', info: '#79baff', ok: '#57deba' };
const GLYPH = {
  error: '<circle cx="12" cy="12" r="9"/><path d="M9 9l6 6M15 9l-6 6"/>',
  warning: '<path d="M12 3l10 18H2ZM12 9v5M12 17v1"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v6M12 7v1"/>',
  above: '<path d="M12 4.5l8.5 15h-17Z" fill="currentColor"/>',
  stale: '<circle cx="12" cy="12" r="8"/><path d="M12 4a8 8 0 0 0 0 16Z" fill="currentColor"/>',
  disabled: '<circle cx="12" cy="12" r="8"/><path d="M6.4 17.6L17.6 6.4"/>',
  affected: '<path d="M12 3l9 9-9 9-9-9Z"/>',
  tension: '<path d="M12 3l9 9-9 9-9-9Z" fill="currentColor"/>',
  na: '<path d="M6 12h12"/>',
  missing: '<circle cx="12" cy="12" r="11" fill="currentColor" stroke="none"/><path d="M12 5.500v8M12 17.500v.5" stroke="#1c1e26" stroke-width="3"/>',
  changed: '<circle cx="12" cy="12" r="5.5" fill="currentColor"/>',
  within: '<path d="M4 13l5 5L20 6"/>',
  unavailable: '<path d="M6 12h12"/>',
  declared: '<circle cx="12" cy="12" r="8" stroke-dasharray="3.2 3"/>',
  notrun: '<circle cx="12" cy="12" r="8"/>',
  bulb: '<path d="M9 18h6M10 21h4M12 3a6 6 0 0 0-3.8 10.6c.9.8 1.3 1.6 1.3 2.4h5c0-.8.4-1.6 1.3-2.4A6 6 0 0 0 12 3Z"/>',
};
function glyph(name, cls) {
  const s = document.createElementNS(NS, 'svg');
  s.setAttribute('class', 'i ' + (cls || ''));
  s.setAttribute('viewBox', '0 0 24 24');
  s.setAttribute('aria-hidden', 'true');
  s.innerHTML = GLYPH[name] || GLYPH.info;
  return s;
}
/** colour of a problem tone or severity: error, warning, info or any tone or colour token */
function sevColor(v) {
  if (!v) return null;
  return { error: WBC.err, err: WBC.err, warning: WBC.warn, warn: WBC.warn, info: WBC.info }[v] || tok(v);
}
const tinted = (svgEl, color) => { if (color) svgEl.style.color = color; return svgEl; };
const ORIGINS = new Set(['recorded', 'computed', 'declared', 'simulated', 'absent', 'static']);
// manifest 'origins': words = the badge text per origin (the tooltip keeps the technical name and the source);
// quiet = origins whose badge shows only while the origin overlay (Alt+O) is on. Without the field nothing changes.
const ORIGIN_CFG = M.origins || {};
const ORIGIN_WORDS = ORIGIN_CFG.words || {};
const ORIGIN_QUIET = new Set(ORIGIN_CFG.quiet || []);
function originBadge(origin, source) {
  if (!origin) return null;
  const base = String(source || '').split('/').pop();
  const word = ORIGIN_WORDS[origin] || origin;
  const quiet = ORIGIN_QUIET.has(origin);
  // with a plain-language word the file name is left to the tooltip; without one the badge reads as before
  return el('span', { class: 'wb-ob ' + (ORIGINS.has(origin) ? origin : 'static') + (quiet ? ' quiet' : ''), title: origin + (source ? ' · ' + source : ''),
    'aria-label': word + (word !== origin ? ' (' + origin + ')' : '') },
  word, origin === 'declared' && base && !ORIGIN_WORDS[origin] ? el('i', null, ' · ' + base) : null);
}
const afterRender = [];
/** whether at least one action of a list would run (no 'when', or a 'when' that holds) */
const anyApplies = (acts, scope) => (acts || []).some((a) => { try { return !a.when || evalCond(a.when, scope); } catch (_) { return false; } });
const PAL = { sel: 0 };

R.Workbench = (n, c) => {
  const p = P(n), cw = Object.assign({}, c, { wb: true });
  const flag = (k) => (p[k] === undefined ? true : COND(n, k, c));
  const max = p.panelMax !== undefined && COND(n, 'panelMax', c) && flag('showPanel');
  document.body.className = 'wbody' + (OVERLAY ? ' ov' : '');
  const sec = (name) => slotOf(n, name, cw);
  const vars = '--sw:' + (p.sidebarWidth || 272) + 'px;--pw:' + (p.propertiesWidth || 320) + 'px;--ph:' + (p.panelHeight || 230) + 'px';
  // panelAlign 'center' (the default, as in VS Code): the panel docks under the editor only and the
  // side bar and Properties run the full height; 'justify': the panel spans the window under them.
  const centre = (p.panelAlign === undefined ? 'center' : T(n, 'panelAlign', c)) !== 'justify';
  const panel = flag('showPanel') ? el('div', { class: 'wb-panelwrap' }, sec('panel')) : null;
  const editor = el('div', { class: 'wb-editor' }, sec('editor'));
  return [
    el('div', { class: 'wb' + (centre ? ' center' : '') + (max ? ' max' : ''), style: vars },
      el('div', { class: 'wb-title' }, sec('titlebar')),
      el('div', { class: 'wb-top' },
        el('div', { class: 'wb-actwrap' }, sec('activitybar')),
        flag('showSidebar') ? el('div', { class: 'wb-side' }, sec('sidebar')) : null,
        centre ? el('div', { class: 'wb-center' }, editor, panel) : editor,
        flag('showProperties') ? el('div', { class: 'wb-props' }, sec('properties')) : null),
      centre ? null : panel,
      el('div', { class: 'wb-statuswrap' }, sec('statusbar'))),
    ...sec('overlays')];
};
R.TitleBar = (n, c) => el('div', { class: 'wb-titlebar' }, kids(n, c));
R.CommandCenter = (n, c) => bind(el('button', { type: 'button', class: 'wb-cmd', title: T(n, 'hint', c) || null },
  ico('search'), el('span', { class: 'wb-cmd-l clip' }, T(n, 'label', c)), el('small', null, T(n, 'hint', c))), n, c);
R.ActivityBar = (n, c) => {
  const labels = P(n).labels !== undefined && COND(n, 'labels', c);
  const cl = Object.assign({}, c, { actLabels: labels });
  return el('div', { class: 'wb-act' + (labels ? ' labels' : ''), role: 'toolbar', 'aria-orientation': 'vertical', 'aria-label': 'Activity bar' },
    kids(n, cl), el('span', { class: 'grow' }), slotOf(n, 'bottom', cl));
};
R.ActivityItem = (n, c) => {
  const p = P(n), active = COND(n, 'active', c);
  const badge = p.badge === undefined ? '' : T(n, 'badge', c);
  const tip = T(n, 'label', c) + (p.shortcut ? ' (' + T(n, 'shortcut', c) + ')' : '');
  return bind(el('button', { type: 'button', class: 'wb-ai' + (active ? ' on' : ''), title: tip, 'aria-label': T(n, 'label', c),
    'aria-pressed': p.active === undefined ? null : String(active) },
  ico(T(n, 'icon', c)), c.actLabels ? el('span', { class: 'wb-ai-l' }, T(n, 'label', c)) : null,
  badge !== '' && badge !== '0' ? el('span', { class: 'wb-badge' }, badge) : null), n, c);
};
R.SideBar = (n, c) => el('div', { class: 'wb-sidebar' },
  el('div', { class: 'wb-sb-h' }, el('span', { class: 'wb-sb-t clip' }, T(n, 'title', c)), el('span', { class: 'wb-tools' }, slotOf(n, 'actions', c))),
  el('div', { class: 'wb-sb-b' }, kids(n, c)));
R.ViewPane = (n, c) => {
  const p = P(n);
  const folded = p.folded ? truthy(readPath(p.folded, c.scope)) : false;
  const count = p.count === undefined ? '' : T(n, 'count', c);
  const toggle = () => {
    if (p.folded) setPath(p.folded, !folded, c.scope);
    if (n.on && n.on.click) runActions(n.on.click, c.scope); else render();
  };
  const head = el('div', { class: 'wb-pane-h', role: 'button', tabindex: '0', 'aria-expanded': String(!folded) },
    ico(folded ? 'chev' : 'down', 'wb-tw'), el('span', { class: 'wb-pane-t clip' }, T(n, 'title', c)),
    count !== '' ? el('span', { class: 'wb-count' }, count) : null, el('span', { class: 'grow' }),
    el('span', { class: 'wb-tools' }, slotOf(n, 'actions', c)));
  head.addEventListener('click', toggle);
  head.addEventListener('keydown', (ev) => { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); toggle(); } });
  return el('section', { class: 'wb-pane' + (p.grow ? ' grow' : '') + (folded ? ' folded' : '') }, head,
    folded ? null : el('div', { class: 'wb-pane-b', 'data-scroll': 'pane:' + T(n, 'title', c) }, kids(n, c)));
};
R.EditorArea = (n, c) => el('div', { class: 'wb-groups' }, kids(n, c));
R.EditorGroup = (n, c) => {
  const active = COND(n, 'active', c);
  const g = el('div', { class: 'wb-group' + (active ? ' active' : ''), 'data-group': n.id || null },
    el('div', { class: 'wb-tabrow' },
      el('div', { class: 'wb-tabs', role: 'tablist', 'data-scroll': 'tabs:' + (n.id || '') }, slotOf(n, 'tabs', c)),
      el('div', { class: 'wb-tools wb-eact' }, slotOf(n, 'actions', c))),
    el('div', { class: 'wb-crumbs' }, slotOf(n, 'breadcrumbs', c)),
    el('div', { class: 'wb-gbody wb-desk', 'data-scroll': 'group:' + (n.id || '') }, slotOf(n, 'body', c)));
  // a click anywhere in an unfocused group gives it the focus; the click goes on to what was hit
  if (n.on && n.on.click && !active) g.addEventListener('click', () => runActions(n.on.click, c.scope), true);
  return g;
};
R.EditorTab = (n, c) => {
  const p = P(n), active = COND(n, 'active', c);
  const col = p.color ? tok(T(n, 'color', c)) : null;
  const dec = p.decoration === undefined ? null : sevColor(T(n, 'decoration', c));
  const label = T(n, 'label', c);
  let close = slotOf(n, 'close', c);
  if (!close.length && p.closable) close = [el('button', { type: 'button', class: 'wb-x', title: T(n, 'closeLabel', c) || 'Close' }, '×')];
  const tab = el('div', { class: 'wb-tab' + (active ? ' on' : '') + (p.preview ? ' preview' : ''), role: 'tab', 'aria-selected': String(active), title: label },
    p.icon ? tinted(ico(T(n, 'icon', c)), col) : null, el('span', { class: 'wb-tab-l' }, label),
    dec ? el('i', { class: 'wb-dec', style: 'background:' + dec, title: 'Has problems' }) : null,
    el('span', { class: 'wb-tab-x' }, close));
  return bind(tab, n, c);
};
R.CodeLens = (n, c) => {
  const out = [];
  kids(n, c).forEach((x, i) => { if (i) out.push(el('span', { class: 'wb-sep', 'aria-hidden': 'true' }, '|')); out.push(x); });
  return el('div', { class: 'wb-lens' }, out);
};
R.HoverCard = (n, c) => {
  const col = P(n).color ? tok(T(n, 'color', c)) : null;
  return el('div', { class: 'wb-hover', role: 'dialog', 'aria-label': T(n, 'title', c), style: col ? '--k:' + col : null },
    el('div', { class: 'wb-hover-h' }, el('span', { class: 'wb-kind' }, T(n, 'kind', c)), el('b', { class: 'clip' }, T(n, 'title', c))),
    el('div', { class: 'wb-hover-b' }, kids(n, c)));
};
R.Peek = (n, c) => {
  const col = P(n).color ? tok(T(n, 'color', c)) : null;
  const on = n.on || {};
  const title = el('span', { class: 'wb-peek-t clip' }, T(n, 'title', c));
  if (on.click) { title.addEventListener('click', () => runActions(on.click, c.scope)); title.classList.add('link'); }
  const closer = on.close || [{ do: 'set', state: 'peek', value: null }];
  return el('section', { class: 'wb-peek', style: col ? '--k:' + col : null },
    el('div', { class: 'wb-peek-h' }, title, el('span', { class: 'grow' }),
      el('button', { type: 'button', class: 'wb-x on', title: 'Close peek (Esc)', 'aria-label': 'Close peek', onclick: (ev) => { ev.stopPropagation(); runActions(closer, c.scope); } }, ico('x'))),
    el('div', { class: 'wb-peek-b' }, kids(n, c)));
};
R.QuickFix = (n, c) => el('div', { class: 'wb-qf', role: 'menu' },
  el('div', { class: 'wb-qf-h' }, glyph('bulb', 'wb-bulb'), el('span', null, T(n, 'title', c) || 'Quick fixes')),
  el('div', { class: 'wb-qf-b' }, kids(n, c)));
R.Properties = (n, c) => el('div', { class: 'wb-properties' },
  el('div', { class: 'wb-prop-h' }, el('span', { class: 'wb-prop-t clip' }, T(n, 'title', c) || 'Properties'), el('span', { class: 'wb-tools' }, slotOf(n, 'actions', c))),
  el('div', { class: 'wb-prop-b', 'data-scroll': 'props' }, kids(n, c)));
R.ProvenanceStack = (n, c) => {
  const p = P(n), on = n.on || {};
  const src = p.frames ? readPath(p.frames, c.scope) : [];
  const frames = Array.isArray(src) ? src : Object.values(src || {});
  const as = p.as || 'f';
  const sel = p.selected ? readPath(p.selected, c.scope) : null;
  const box = el('div', { class: 'wb-stack', role: 'list', 'aria-label': 'Provenance stack' });
  frames.forEach((f, i) => {
    const sc = Object.assign({}, c.scope, { [as]: f, [as + '_i']: i, i, frame: f });
    const hit = sel !== null && sel !== undefined && sel !== '' && (sel === i || (f.id !== undefined && String(sel) === String(f.id)));
    const kc = f.kind ? tok(f.kind) : null;
    const row = el('div', { class: 'wb-frame' + (hit ? ' on' : ''), role: 'listitem', 'aria-current': hit ? 'true' : null },
      el('span', { class: 'wb-fi', 'aria-hidden': 'true' }, hit ? '▸' : String(i)),
      el('span', { class: 'wb-fk', style: kc ? 'color:' + kc : null }, f.kind || ''),
      el('span', { class: 'wb-fid' }, f.id === undefined ? '' : String(f.id)),
      el('span', { class: 'wb-fl' }, f.label || f.text || ''),
      originBadge(f.origin, f.source));
    const acts = on.click || on.select;
    if (acts) { row.style.cursor = 'pointer'; row.addEventListener('click', () => runActions(acts, sc)); }
    box.append(row);
  });
  if (!frames.length) box.append(el('div', { class: 'wb-frame none' }, 'No provenance recorded.'));
  return box;
};
R.Term = (n, c) => {
  const meaning = T(n, 'meaning', c);
  return el('span', { class: 'wb-term', tabindex: '0', title: meaning, 'aria-description': meaning, 'data-meaning': meaning }, T(n, 'label', c));
};
R.OriginBadge = (n, c) => originBadge(T(n, 'origin', c), T(n, 'source', c));
R.Panel = (n, c) => el('div', { class: 'wb-panel' },
  el('div', { class: 'wb-ptabs' }, el('div', { class: 'wb-ptabs-l', role: 'tablist' }, slotOf(n, 'tabs', c)), el('span', { class: 'grow' }),
    el('div', { class: 'wb-tools' }, slotOf(n, 'actions', c))),
  el('div', { class: 'wb-pbody', 'data-scroll': 'panel' }, slotOf(n, 'body', c)));
/** inline style of a count badge for the tones that tint it (accent, amber, err ...); 'hot' and none use the stylesheet */
function toneColor(t) {
  const col = { accent: '#b69afa', violet: '#b69afa', amber: WBC.warn, warn: WBC.warn, warning: WBC.warn, err: WBC.err, error: WBC.err }[t];
  return col ? '--c2:' + col + ';background:color-mix(in srgb,' + col + ' 22%,#20212b);color:' + col : null;
}
R.PanelTab = (n, c) => {
  const p = P(n), count = p.count === undefined ? '' : T(n, 'count', c);
  const hint1 = p.countHint === undefined ? '' : T(n, 'countHint', c);
  const count2 = p.count2 === undefined ? '' : T(n, 'count2', c), hint2 = p.count2Hint === undefined ? '' : T(n, 'count2Hint', c);
  const c2t = p.count2Tone === undefined ? '' : T(n, 'count2Tone', c);
  const c2col = { '': null, hot: WBC.err, err: WBC.err, error: WBC.err, amber: WBC.warn, warn: WBC.warn, warning: WBC.warn, violet: '#b69afa', accent: '#b69afa' }[c2t] || (c2t ? sevColor(c2t) : null);
  return bind(el('button', { type: 'button', role: 'tab', title: T(n, 'label', c), class: 'wb-ptab' + (COND(n, 'active', c) ? ' on' : '') },
    el('span', { class: 'wb-ptab-t' }, T(n, 'label', c)), count !== '' ? el('span', { class: 'wb-count' + (p.countTone === 'hot' ? ' hot' : ''), title: hint1 || null,
      'aria-label': hint1 ? hint1 + ': ' + count : null }, count) : null,
    count2 !== '' ? el('span', { class: 'wb-count c2', title: hint2 || null, 'aria-label': (hint2 ? hint2 + ': ' : '') + count2,
      style: '--c2:' + (c2col || '#b69afa') }, glyph('tension', 'wb-c2g'), count2) : null), n, c);
};
/* PanelSection, TrustItem */
R.PanelSection = (n, c) => {
  const p = P(n), count = p.count === undefined ? '' : T(n, 'count', c), hint = p.hint === undefined ? '' : T(n, 'hint', c);
  return el('div', { class: 'wb-sec', role: 'separator', title: hint || null, 'aria-label': T(n, 'label', c) + (count !== '' ? ', ' + count : '') + (hint ? ': ' + hint : '') },
    el('span', { class: 'wb-sec-l' }, T(n, 'label', c)),
    count !== '' ? el('span', { class: 'wb-count' + (p.countTone === 'hot' ? ' hot' : ''), style: toneColor(p.countTone === undefined ? '' : T(n, 'countTone', c)) }, count) : null);
};
const TRUST = {
  recorded: ['within', 'recorded'], computed: ['within', 'computed'], declared: ['declared', 'declared, not executed'],
  notrecorded: ['notrun', 'not recorded'], na: ['na', 'not applicable'], warn: ['tension', 'needs attention'],
};
R.TrustItem = (n, c) => {
  const p = P(n), on = n.on || {};
  const raw = T(n, 'state', c), st = TRUST[raw] ? raw : 'notrecorded';
  const [g, word] = TRUST[st];
  // stateLabel is the plain wording shown on the row; the tooltip and the aria label keep the technical state name
  const shownWord = p.stateLabel === undefined ? word : (T(n, 'stateLabel', c) || word);
  const label = T(n, 'label', c), value = p.value === undefined ? '' : T(n, 'value', c);
  const note = p.note === undefined ? '' : T(n, 'note', c);
  const calm = st === 'notrecorded' || st === 'na';
  const clickable = !!(on.click || on.dblclick);
  const shown = value !== '' ? value : calm ? shownWord : '';
  const row = el('div', { class: 'wb-tr ' + st + (clickable ? ' act' : ''), role: clickable ? 'button' : 'listitem', tabindex: clickable ? '0' : null,
    'aria-label': label + ': ' + (shownWord !== word ? shownWord + ' (' + word + ')' : word) + (value !== '' ? ', ' + value : '') + (note ? '. ' + note : '') },
    el('span', { class: 'wb-trg', title: word }, glyph(g, 'wb-trgi')),
    el('span', { class: 'wb-tr-l' }, label),
    shown !== '' ? el('span', { class: 'wb-tr-v' + (value === '' ? ' calm' : '') }, shown) : null,
    el('span', { class: 'grow' }),
    p.origin !== undefined && T(n, 'origin', c) ? originBadge(T(n, 'origin', c), p.source === undefined ? '' : T(n, 'source', c)) : null,
    note ? el('span', { class: 'wb-tr-n' }, note) : null);
  return bind(row, n, c);
};
R.ProblemGroup = (n, c) => {
  const p = P(n), count = p.count === undefined ? '' : T(n, 'count', c);
  const open = p.expanded !== undefined && COND(n, 'expanded', c);
  const row = el('div', { class: 'wb-pg', role: 'row', 'aria-expanded': p.expanded === undefined ? null : String(open) },
    p.expanded === undefined ? el('span', { class: 'wb-tw0' }) : ico(open ? 'down' : 'chev', 'wb-tw'),
    p.icon ? ico(T(n, 'icon', c), 'wb-pg-i') : null, el('span', { class: 'wb-pg-l' }, T(n, 'label', c)),
    p.detail !== undefined ? el('span', { class: 'wb-pg-d clip' }, T(n, 'detail', c)) : null,
    count !== '' ? el('span', { class: 'wb-count' }, count) : null);
  return bind(row, n, c);
};
R.ProblemRow = (n, c) => {
  const p = P(n), on = n.on || {};
  const sev = T(n, 'severity', c) || 'info';
  const msg = T(n, 'message', c);
  const sevWord = sev === 'tension' ? 'needs decision' : sev;
  // the lightbulb at the end of the row is the row's 'select' event (click selects, double click opens)
  const bulbActs = on.select || on.quickfix;
  const bulb = bulbActs && anyApplies(bulbActs, c.scope) ? bulbActs : null;
  const row = el('div', { class: 'wb-pr' + (COND(n, 'selected', c) ? ' on' : ''), role: 'row', tabindex: '0', 'aria-label': sevWord + ': ' + msg },
    el('span', { class: 'wb-sevw', title: sevWord }, glyph(GLYPH[sev] ? sev : 'info', 'wb-sev ' + sev)), el('span', { class: 'wb-pr-m', title: msg }, msg),
    p.location !== undefined ? el('span', { class: 'wb-pr-loc' }, T(n, 'location', c)) : null,
    el('span', { class: 'grow' }),
    p.origin !== undefined ? originBadge(T(n, 'origin', c)) : null,
    bulb ? el('button', { type: 'button', class: 'wb-bulbbtn', title: 'Quick fixes (Ctrl+.)', 'aria-label': 'Quick fixes',
      onclick: (ev) => { ev.stopPropagation(); runActions(bulb, c.scope); } }, glyph('bulb')) : null);
  return bind(row, n, c);
};
const CHECK_STATES = { above: 'above', within: 'within', unavailable: 'unavailable', declared: 'declared', notrun: 'notrun', 'not run': 'notrun', 'not-run': 'notrun', not_run: 'notrun',
  stale: 'stale', disabled: 'disabled', affected: 'affected', 'possibly affected': 'affected', 'possibly-affected': 'affected' };
// shape plus word plus colour (docs/WORKBENCH-LAB-PL.md 4.1): the word is the glyph's tooltip and part of the row's aria label
const CHECK_TEXT = { above: 'above threshold', within: 'within threshold', unavailable: 'unavailable', declared: 'declared, not run', notrun: 'not run',
  stale: 'stale: inputs changed since the run', disabled: 'checks off', affected: 'possibly affected' };
R.CheckItem = (n, c) => {
  const p = P(n), on = n.on || {};
  const st = CHECK_STATES[T(n, 'state', c)] || null;
  // the run button that shows on hover is the row's 'select' event; it shows when one of its actions applies
  const runActs = on.select || on.enter || on.run;
  const run = runActs && anyApplies(runActs, c.scope) ? runActs : null;
  const hasTw = p.expanded !== undefined, open = hasTw && COND(n, 'expanded', c);
  const row = el('div', { class: 'wb-ci' + (COND(n, 'selected', c) ? ' on' : ''), role: 'treeitem', style: '--lv:' + (p.level || 0),
    'aria-expanded': hasTw ? String(open) : null, 'aria-label': T(n, 'label', c) + (st ? ' (' + CHECK_TEXT[st] + ')' : '') + (p.kind !== undefined && T(n, 'kind', c) ? ', ' + T(n, 'kind', c) : '') },
  hasTw ? ico(open ? 'down' : 'chev', 'wb-tw') : el('span', { class: 'wb-tw0' }),
  st ? el('span', { class: 'wb-st ' + st, title: CHECK_TEXT[st] }, glyph(st)) : el('span', { class: 'wb-st0' }),
  el('span', { class: 'wb-ci-l clip' }, T(n, 'label', c)),
  p.kind !== undefined && T(n, 'kind', c) ? el('span', { class: 'wb-ci-k clip' }, T(n, 'kind', c)) : null,
  p.detail !== undefined ? el('span', { class: 'wb-ci-d clip' }, T(n, 'detail', c)) : null,
  run ? el('button', { type: 'button', class: 'wb-run', title: 'Run this check', 'aria-label': 'Run this check',
    onclick: (ev) => { ev.stopPropagation(); runActions(run, c.scope); } }, ico('play')) : null);
  return bind(row, n, c);
};
R.StatusItem = (n, c) => {
  const p = P(n), tone = p.tone === undefined ? '' : T(n, 'tone', c);
  const clickable = !!(n.on && (n.on.click || n.on.dblclick));
  const e = el(clickable ? 'button' : 'span', { type: clickable ? 'button' : null, class: 'wb-si' + (tone ? ' t-' + tone : ''), title: [p.text === undefined ? '' : T(n, 'text', c), T(n, 'hint', c)].filter(Boolean).join(' · ') || null },
    p.icon ? ico(T(n, 'icon', c)) : null, p.text === undefined ? null : el('span', { class: 'wb-si-t' }, T(n, 'text', c)));
  return bind(e, n, c);
};
R.Kbd = (n, c) => el('span', { class: 'wb-kbds' }, T(n, 'keys', c).split('+').map((k) => el('kbd', null, k.trim())));
const KEYLIKE = /^(Ctrl|Alt|Shift|Cmd|Meta|F\d{1,2}|Esc|Enter|Tab|Space)\b/;
R.ResultRow = (n, c) => {
  const p = P(n), col = p.color ? tok(T(n, 'color', c)) : null;
  const right = p.right === undefined ? '' : T(n, 'right', c);
  const row = el('div', { class: 'wb-rr' + (COND(n, 'selected', c) ? ' on' : ''), role: 'option', style: p.level ? '--lv:' + p.level : null },
    p.icon ? tinted(ico(T(n, 'icon', c), 'wb-rr-i'), col) : el('span', { class: 'wb-rr-i0' }),
    el('span', { class: 'wb-rr-l' }, T(n, 'label', c)),
    p.detail !== undefined ? el('span', { class: 'wb-rr-d clip' }, T(n, 'detail', c)) : null,
    el('span', { class: 'grow' }),
    p.origin !== undefined && T(n, 'origin', c) ? originBadge(T(n, 'origin', c), p.source === undefined ? '' : T(n, 'source', c)) : null,
    right === '' ? null : KEYLIKE.test(right) ? el('span', { class: 'wb-kbds' }, right.split('+').map((k) => el('kbd', null, k.trim()))) : el('span', { class: 'wb-rr-r' }, right));
  return bind(row, n, c);
};
R.PaletteList = (n, c) => {
  const p = P(n), on = n.on || {};
  const cur = p.value ? readPath(p.value, c.scope) : '';
  const mode = ST.paletteMode ? String(ST.paletteMode) : '';
  const input = el('input', { type: 'text', class: 'wb-pal-in', placeholder: T(n, 'placeholder', c) || null, autocomplete: 'off', spellcheck: 'false',
    'aria-label': T(n, 'placeholder', c) || 'Command palette' });
  input.value = cur === null || cur === undefined ? '' : String(cur);
  const list = el('div', { class: 'wb-pal-list', role: 'listbox' }, kids(n, c));
  const rows = () => [...list.querySelectorAll('.wb-rr')];
  const mark = () => {
    const rs = rows();
    if (rs.some((r) => r.classList.contains('on'))) return;
    rs.forEach((r, i) => r.classList.toggle('kb', i === PAL.sel));
  };
  input.addEventListener('input', () => {
    PAL.sel = 0;
    if (p.value) setPath(p.value.replace(/^\$/, ''), input.value, c.scope);
    if (on.change) runActions(on.change, Object.assign({}, c.scope, { value: input.value })); else render();
  });
  input.addEventListener('keydown', (ev) => {
    const rs = rows();
    if (ev.key === 'ArrowDown' || ev.key === 'ArrowUp') {
      ev.preventDefault();
      if (rs.length) PAL.sel = (PAL.sel + (ev.key === 'ArrowDown' ? 1 : rs.length - 1)) % rs.length;
      rs.forEach((r, i) => { r.classList.remove('on'); r.classList.toggle('kb', i === PAL.sel); });
      if (rs[PAL.sel]) rs[PAL.sel].scrollIntoView({ block: 'nearest' });
    } else if (ev.key === 'Enter') {
      ev.preventDefault();
      if (on.enter) runActions(on.enter, Object.assign({}, c.scope, { value: input.value }));
      else if (rs[PAL.sel]) rs[PAL.sel].dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
    }
  });
  mark();
  afterRender.push(() => { input.focus(); const k = input.value.length; try { input.setSelectionRange(k, k); } catch (_) { /* not a text field */ } });
  // not a floating layer: the dialog card around it is the panel (see .wb-paldlg), so the pieces are plain flex items
  const bar = el('div', { class: 'wb-pal-bar' }, mode ? el('span', { class: 'wb-pal-mode', title: 'Palette mode' }, mode) : null, input);
  return el('div', { class: 'wb-pal', role: 'group', 'aria-label': 'Command palette' }, bar, list);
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
  const treeRow = active && active.closest ? active.closest('.wb-ti[data-key]') : null;
  const treeKey = treeRow ? treeRow.getAttribute('data-key') : null;
  closeCard();
  const sel = active && typeof active.selectionStart === 'number' ? [active.selectionStart, active.selectionEnd] : null;
  const scrolls = [];
  document.querySelectorAll('[data-nid],[data-scroll],#views,#docs,main,#tree,#inspect,.xmain,.listmap,.feedlist,.list,#log').forEach((e) => {
    if (!e.scrollTop && !e.scrollLeft) return;
    const ds = e.getAttribute('data-scroll');
    scrolls.push([ds ? '~' + ds : e.getAttribute('data-nid') || (e.id ? '#' + e.id : '.' + e.className), e.scrollTop, e.scrollLeft]);
  });
  pendingModals.length = 0;
  afterRender.length = 0;
  const root = TPL[M.root];
  let nodes;
  if (!root) nodes = [errBox({ id: 'root' }, 'root template ' + M.root + ' does not exist')];
  else nodes = renderNode(root.node, { scope: {}, origin: root.file.origin, plan: root.file.plan, depth: 0 });
  app.replaceChildren(...nodes);
  for (const [key, top, left] of scrolls) {
    const e = key[0] === '~' ? [...document.querySelectorAll('[data-scroll]')].find((x) => '~' + x.getAttribute('data-scroll') === key)
      : key[0] === '#' || key[0] === '.' ? document.querySelector(key[0] === '#' ? key : key.split(' ').map((x) => '.' + x).join('').replace(/^\.\./, '.')) : document.querySelector('[data-nid="' + key + '"]');
    if (e) { e.scrollTop = top; e.scrollLeft = left; }
  }
  for (const d of pendingModals) { try { d.showModal(); } catch (e) { d.setAttribute('open', ''); } }
  if (pendingModals.length) {
    const first = pendingModals[0].querySelector('input,textarea');
    if (first && !focusKey) first.focus();
  }
  const target = pendingFocus || (treeKey === null ? focusKey : null);
  pendingFocus = null;
  if (target) {
    const e = document.querySelector('[data-nid="' + target + '"]');
    const f = e && (e.matches('input,textarea,select,button') ? e : e.querySelector('input,textarea,select'));
    if (f) { f.focus(); if (sel && f === active && f.setSelectionRange) { try { f.setSelectionRange(sel[0], sel[1]); } catch (_) { /* not a text field */ } } }
  }
  if (treeKey !== null && !ST.dialog) {
    const row = [...document.querySelectorAll('.wb-tree .wb-ti[data-key]')].find((r) => r.getAttribute('data-key') === treeKey);
    if (row) { row.closest('.wb-tree').querySelectorAll('.wb-ti').forEach((r) => r.setAttribute('tabindex', r === row ? '0' : '-1')); row.focus(); }
  }
  for (const f of afterRender) f();
  applyOverlay();
  applyPlayer();
}

/* ---------- scenario player ---------- */

/** the bar at the bottom right while a scenario plays, and the Alt+S list of scenarios */
function applyPlayer() {
  for (const id of ['scn', 'scn-list']) { const old = document.getElementById(id); if (old) old.remove(); }
  if (LISTING && Object.keys(SCEN).length) {
    document.body.append(el('div', { id: 'scn-list', role: 'dialog', 'aria-label': 'Scenarios' },
      el('div', { class: 'scn-h' }, el('b', { class: 'grow' }, 'Scenarios'), el('span', { class: 'mut' }, 'Alt+S')),
      Object.entries(SCEN).map(([k, sc]) => el('button', { type: 'button', onclick: () => { playStep(k, 1); render(); } },
        el('b', null, sc.title), el('small', null, k + ' · ' + sc.steps.length + (sc.steps.length === 1 ? ' step' : ' steps'))))));
  }
  if (!PLAY || !SCEN[PLAY.name]) return;
  const sc = SCEN[PLAY.name], total = sc.steps.length, step = sc.steps[PLAY.step - 1];
  document.body.append(el('div', { id: 'scn', role: 'region', 'aria-label': 'Scenario player' },
    el('div', { class: 'scn-h' }, el('b', { class: 'grow' }, sc.title),
      el('button', { type: 'button', title: 'Close the scenario bar', 'aria-label': 'Close the scenario bar', onclick: () => { PLAY = null; render(); } }, '✕')),
    el('p', null, step.caption),
    el('div', { class: 'scn-f' }, el('span', { class: 'mut' }, 'step ' + PLAY.step + ' / ' + total), el('span', { class: 'grow' }),
      el('button', { type: 'button', disabled: PLAY.step <= 1, onclick: () => { playStep(PLAY.name, PLAY.step - 1); render(); } }, 'Prev'),
      el('button', { type: 'button', class: 'primary', disabled: PLAY.step >= total, onclick: () => { playStep(PLAY.name, PLAY.step + 1); render(); } }, 'Next'))));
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
  if (ev.altKey && ev.key.toLowerCase() === 's' && Object.keys(SCEN).length) { ev.preventDefault(); LISTING = !LISTING; applyPlayer(); return; }
  if (ev.key === 'Escape' && LISTING) { LISTING = false; applyPlayer(); }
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
  // test hook: #keys=Alt+S;Ctrl+P presses keys in order (as the keydown listener sees them)
  const ks = new URLSearchParams(location.hash.replace(/^#/, '')).get('keys');
  if (ks) {
    for (const spec of ks.replace(/ /g, '+').split(';')) {
      const parts = spec.split('+').map((x) => x.trim());
      const key = parts.pop();
      const low = parts.map((x) => x.toLowerCase());
      document.dispatchEvent(new KeyboardEvent('keydown', { key: key.length === 1 ? key.toLowerCase() : key, ctrlKey: low.includes('ctrl'),
        altKey: low.includes('alt'), shiftKey: low.includes('shift'), bubbles: true, cancelable: true }));
    }
  }
  document.body.dataset.state = JSON.stringify(ST);
  document.body.dataset.player = PLAY ? PLAY.name + ':' + PLAY.step : '';
  document.body.dataset.listing = LISTING ? '1' : '';
} catch (e) {
  document.title = 'ERR ' + e.message;
  console.error(e);
  document.getElementById('app').append(errBox({ id: 'viewer' }, e.message));
}
