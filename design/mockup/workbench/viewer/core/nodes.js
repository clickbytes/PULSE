/* Draws the nodes of a view. Switch, Repeat and Use decide what is drawn; every other type is a widget. */

import { el } from './dom.js';
import { evaluate, fill, holds, PathError, read, toText } from './paths.js';
import { WidgetCx } from './cx.js';

const DEEPEST = 60;

export function createNodes(ui) {
  const FLOW = { Switch, Repeat, Use };

  function Switch(n, env, frame) {
    const v = read(n.props.on, env);
    const key = v === null ? 'null' : toText(v);
    const cases = n.cases || {};
    return nodes(key in cases ? cases[key] : n.default, env, frame);
  }
  function Repeat(n, env, frame) {
    const { over, as, where, reverse, limit } = n.props;
    const src = read(over, env) || [];
    let items = Array.isArray(src) ? src.map((v, i) => [v, i]) : Object.entries(src).map(([key, value], i) => [{ key, value }, i]);
    const inside = ([v, i]) => ({ ...env, scope: { ...env.scope, [as]: v, [as + '_i']: i } });
    if (where) items = items.filter((it) => holds(where, inside(it)));
    if (reverse) items.reverse();
    if (limit !== undefined) items = items.slice(0, limit);
    return items.flatMap((it) => nodes(n.template, inside(it), { ...frame, place: frame.place + '.' + it[1] }));
  }
  /** draws a part of the same component, or another component by its id */
  function Use(n, env, frame) {
    const p = n.props;
    const args = evaluate(p.args || {}, env) || {};
    if (p.part) {
      const part = env.parts[p.part];
      if (!part) throw new PathError(env.id + ' has no part ' + p.part);
      const scope = { ...env.given };
      for (const name of Object.keys(part.props || {})) {
        if (!(name in args)) throw new PathError('the part ' + p.part + ' needs ' + name);
        scope[name] = args[name];
      }
      return nodes(part.view, { ...env, scope }, frame);
    }
    return component(fill(p.component, env), args, frame, p.slot);
  }
  function component(id, args, frame, slot) {
    const c = ui.components.get(id);
    if (!c) throw new PathError('component ' + id + ' does not exist');
    if (frame.depth > DEEPEST) throw new PathError('components nest too deep at ' + id);
    return nodes(c[slot || 'view'], ui.components.enter(id, args), { origin: c.origin, plan: c.plan, depth: frame.depth + 1, place: id, given: frame.given });
  }

  function errorBox(n, message) {
    const text = (n.id || n.type || '?') + ': ' + message;
    console.error('[mockup] ' + text);
    return el('div', { class: 'mockup-error', 'data-mockup-error': text }, text);
  }
  function node(n, env, frame, i) {
    try {
      if (n.when && !holds(n.when, env)) return [];
      const own = n.origin || n.plan;
      const inner = { ...frame, place: frame.place + '/' + i, ...(n.origin && { origin: fill(n.origin, env) }), ...(n.plan && { plan: n.plan }) };
      let out;
      if (FLOW[n.type]) out = FLOW[n.type](n, env, inner);
      else if (ui.widgets[n.type]) out = [ui.widgets[n.type](new WidgetCx(n, env, inner, ui))].flat(Infinity).filter(Boolean);
      else throw new PathError('unknown widget ' + n.type);
      if (out.length) label(out[0], n, env.id, inner, own);
      return out;
    } catch (e) {
      return [errorBox(n, e.message)];
    }
  }
  /** the id for tests and focus, and the origin and plan for the overlay */
  function label(e, n, component, frame, own) {
    if (e.nodeType !== 1) return;
    if (n.id && !e.hasAttribute('data-nid')) e.setAttribute('data-nid', component + '.' + n.id);
    if (!own) return;
    const { status, phase } = frame.plan || {};
    e.setAttribute('data-ov-origin', frame.origin || 'none');
    e.setAttribute('data-ov-badge', [frame.origin || 'none', status || '-', phase || '-'].join(' · '));
    if (n.origin) e.setAttribute('data-ov-own', '1');
  }
  function nodes(list, env, frame) {
    const out = [];
    (list ? [list].flat() : []).forEach((n, i) => out.push(...node(n, env, frame, i)));
    return out;
  }
  return { nodes, root: (id) => component(id, {}, { depth: 0, given: {}, place: '' }) };
}
