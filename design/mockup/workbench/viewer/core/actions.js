/* Runs the list of actions of an event. An action is either a change of the component's own state
   (set, toggle, reset) or a command, which is the only way to change a shared context. */

import { evaluate, holds, parsePath, PathError, read, resolve, truthy } from './paths.js';

/** the variable or list item behind a "$path" of the component's own state */
export function ownCell(src, env) {
  const { head, steps } = parsePath(src);
  if (head.kind !== 'own' || !env.own || !(head.name in env.own)) throw new PathError(src + ' is not a state of this component');
  let at = env.own, key = head.name;
  for (const step of steps) {
    at = at[key];
    key = step.path ? resolve(step.path, env) : step.text;
    if (at === null || typeof at !== 'object') throw new PathError('cannot set into ' + src);
  }
  return { get: () => (at[key] === undefined ? null : at[key]), set: (v) => { at[key] = v; } };
}

const LOCAL = {
  set: (a, env) => ownCell(a.state, env).set(evaluate(a.value, env)),
  toggle: (a, env) => { const cell = ownCell(a.state, env); cell.set(!truthy(cell.get())); },
  reset: (a, env) => env.reset(evaluate(a.state || {}, env)),
};

export function createActions({ commands, onChange, onError }) {
  function one(a, env) {
    if (LOCAL[a.do]) { LOCAL[a.do](a, env); return; }
    const { do: name, when, ...args } = a;
    commands.run(name, evaluate(args, env));
  }
  function run(list, env) {
    for (const a of list || []) {
      try {
        if (a.when && !holds(a.when, env)) continue;
        // "run" takes commands kept in the content, such as the rows of the palette
        if (a.do === 'run') for (const c of read(a.commands, env) || []) one(c, { scope: {} });
        else one(a, env);
      } catch (e) { onError(a, e); }
    }
    onChange();
  }
  /** whether at least one action of the list would run now */
  const applies = (list, env) => (list || []).some((a) => { try { return !a.when || holds(a.when, env); } catch (_) { return false; } });
  return { run, applies };
}
