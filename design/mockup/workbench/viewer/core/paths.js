/* Paths, texts and conditions. Pure functions: everything they read comes in through `env`.

   env.scope     what a view may read as @name: the props, inputs and loop variables of its component
   env.given     its props and inputs alone, for the parts of the component
   env.own       what it may read as $name: the state of its own component
   env.words     the texts of its component, read as @w.name
   env.contexts  the shared contexts (app, lab, project, selection); only inputs may read them */

export class PathError extends Error {}
export const MISSING = Symbol('missing');

const NAME = /[\p{L}_][\p{L}\p{N}_]*/uy;
const FIELD = /[\p{L}\p{N}_]+/uy;
const INTEGER = /-?\d+/y;
const parsed = new Map();

export function parsePath(src) {
  const hit = parsed.get(src);
  if (hit) return hit;
  const s = String(src).trim();
  let i = 0;
  const take = (rx) => {
    rx.lastIndex = i;
    const m = rx.exec(s);
    if (!m) throw new PathError('expected a name at ' + i + ' in path "' + s + '"');
    i = rx.lastIndex;
    return m[0];
  };
  const index = () => {
    const quote = s[i];
    if (quote === "'" || quote === '"') {
      const end = s.indexOf(quote, i + 1);
      if (end < 0) throw new PathError('unclosed quote in "' + s + '"');
      const text = s.slice(i + 1, end);
      i = end + 1;
      return { text };
    }
    INTEGER.lastIndex = i;
    const m = INTEGER.exec(s);
    if (!m) return { path: path() };
    i = INTEGER.lastIndex;
    return { text: parseInt(m[0], 10) };
  };
  function path() {
    const sigil = s[i] === '$' || s[i] === '@' ? s[i++] : '';
    const head = { kind: { $: 'own', '@': 'scope', '': 'context' }[sigil], name: take(NAME) };
    const steps = [];
    for (;;) {
      if (s[i] === '.') { i++; steps.push({ text: take(FIELD) }); }
      else if (s[i] === '[') {
        i++;
        steps.push(index());
        if (s[i] !== ']') throw new PathError("expected ']' in \"" + s + '"');
        i++;
      } else return { head, steps };
    }
  }
  if (!s) throw new PathError('empty path');
  const ast = path();
  if (i !== s.length) throw new PathError('unexpected "' + s.slice(i) + '" in path "' + s + '"');
  parsed.set(src, ast);
  return ast;
}

export function getIn(v, key) {
  if (v === MISSING || v === null || v === undefined) return MISSING;
  if (Array.isArray(v)) {
    if (typeof key === 'string' && /^-?\d+$/.test(key)) key = parseInt(key, 10);
    return Number.isInteger(key) && key >= -v.length && key < v.length ? v[key < 0 ? v.length + key : key] : MISSING;
  }
  return typeof v === 'object' && Object.prototype.hasOwnProperty.call(v, String(key)) ? v[String(key)] : MISSING;
}

const SOURCES = { own: ['own', '$'], scope: ['scope', '@'], context: ['contexts', ''] };

export function resolve(ast, env) {
  const { kind, name } = ast.head;
  if (kind === 'scope' && name === 'w') return word(ast, env);
  const [source, sigil] = SOURCES[kind];
  const from = env[source];
  if (!from || !(name in from)) throw new PathError(sigil + name + ' cannot be read here');
  let v = from[name];
  for (const step of ast.steps) {
    const key = step.path ? resolve(step.path, env) : step.text;
    if (key === MISSING) return MISSING;
    v = getIn(v, key);
  }
  return v;
}
/** a text of the component; it may hold {paths} of its own, filled from the place that uses it */
function word(ast, env) {
  const key = ast.steps.length === 1 ? ast.steps[0].text : null;
  const text = key === null ? MISSING : getIn(env.words, key);
  if (text === MISSING) throw new PathError('no word ' + key);
  return fill(text, env);
}

/** the value of a path, or null */
export function read(src, env) {
  const v = resolve(parsePath(src), env);
  return v === MISSING ? null : v;
}

export function truthy(v) {
  if (v === MISSING || v === null || v === undefined || v === false) return false;
  if (typeof v === 'string' || Array.isArray(v)) return v.length > 0;
  return typeof v === 'object' ? Object.keys(v).length > 0 : true;
}
export function toText(v) {
  if (v === MISSING || v === null || v === undefined) return '';
  return typeof v === 'object' ? JSON.stringify(v) : String(v);
}

const texts = new Map();
function parseText(s) {
  const hit = texts.get(s);
  if (hit) return hit;
  const parts = [];
  let plain = '';
  for (let i = 0; i < s.length; i++) {
    const c = s[i];
    if ((c === '{' || c === '}') && s[i + 1] === c) { plain += c; i++; continue; }
    if (c === '}') throw new PathError("stray '}' in text \"" + s + '"');
    if (c !== '{') { plain += c; continue; }
    const end = s.indexOf('}', i + 1);
    if (end < 0) throw new PathError("unclosed '{' in text \"" + s + '"');
    if (plain) { parts.push(plain); plain = ''; }
    const [src, ...filters] = s.slice(i + 1, end).split('|');
    parts.push({ src: src.trim(), ast: parsePath(src), filters: filters.map((f) => { const k = f.indexOf(':'); return k < 0 ? [f.trim(), ''] : [f.slice(0, k).trim(), f.slice(k + 1)]; }) });
    i = end;
  }
  if (plain) parts.push(plain);
  texts.set(s, parts);
  return parts;
}

const FILTERS = {
  count(v, arg) {
    const items = Array.isArray(v) ? v : v && typeof v === 'object' ? Object.values(v) : [];
    if (!arg) return items.length;
    const m = /^(\w+)(!=|=)(.*)$/.exec(arg);
    if (!m) throw new PathError('bad count filter "' + arg + '"');
    return items.filter((it) => (toText(getIn(it, m[1])) === m[3]) === (m[2] === '=')).length;
  },
  fixed: (v, arg) => Number(v).toFixed(parseInt(arg, 10)),
  join: (v, arg) => (Array.isArray(v) ? v : []).map(toText).join(arg || ', '),
  // for a value that may be missing; any other missing value is an error
  maybe: (v) => (v === null ? '' : v),
};

/** a text with its {paths|filters} filled in */
export function fill(s, env) {
  let out = '';
  for (const p of parseText(String(s))) {
    if (typeof p === 'string') { out += p; continue; }
    let v = resolve(p.ast, env);
    if (v === MISSING && !p.filters.length) throw new PathError('{' + p.src + '} has no value');
    if (v === MISSING) v = null;
    for (const [name, arg] of p.filters) {
      if (!FILTERS[name]) throw new PathError('unknown filter ' + name);
      v = FILTERS[name](v, arg);
    }
    out += toText(v);
  }
  return out;
}

/** an argument: "@x" or "$x" is the value itself, "{...}" is a text or, when alone, the value; the rest is literal */
export function evaluate(v, env) {
  if (Array.isArray(v)) return v.map((x) => evaluate(x, env));
  if (v && typeof v === 'object') return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, evaluate(x, env)]));
  if (typeof v !== 'string') return v;
  if (v[0] === '$' || v[0] === '@') return read(v, env);
  if (!/[{}]/.test(v)) return v;
  const parts = parseText(v);
  return parts.length === 1 && parts[0].ast && !parts[0].filters.length ? read(parts[0].src, env) : fill(v, env);
}

export function holds(c, env) {
  if (typeof c === 'boolean') return c;
  if (!c || typeof c !== 'object') throw new PathError('bad condition ' + JSON.stringify(c));
  if (c.all && !c.all.every((x) => holds(x, env))) return false;
  if (c.any && !c.any.some((x) => holds(x, env))) return false;
  if (c.not && holds(c.not, env)) return false;
  if (c.path === undefined) return true;
  const v = read(c.path, env);
  const operand = (x) => (typeof x === 'string' && (x[0] === '$' || x[0] === '@') ? read(x, env) : x);
  if ('eq' in c && v !== operand(c.eq)) return false;
  if ('ne' in c && v === operand(c.ne)) return false;
  if ('in' in c && !c.in.some((x) => v === operand(x))) return false;
  if ('gt' in c && !(typeof v === 'number' && v > operand(c.gt))) return false;
  if ('lt' in c && !(typeof v === 'number' && v < operand(c.lt))) return false;
  return !('truthy' in c) || truthy(v) === !!c.truthy;
}
