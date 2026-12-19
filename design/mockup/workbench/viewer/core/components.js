/* Enters a component: gives its view the things its contract names, and nothing else. */

import { evaluate, PathError, read } from './paths.js';

export function createComponents({ components, words, store }) {
  /** the env of one component: props, inputs read from the contexts, words and its own state */
  function enter(id, args) {
    const c = components[id];
    if (!c) throw new PathError('component ' + id + ' does not exist');
    const scope = {};
    for (const name of Object.keys(c.props || {})) {
      if (!args || !(name in args)) throw new PathError(id + ' needs the prop ' + name);
      scope[name] = args[name];
    }
    const from = { scope, contexts: store.all() };
    for (const [name, path] of Object.entries(c.input || {})) scope[name] = read(path, from);
    const env = {
      id, scope, given: scope, parts: c.parts || {}, words: words[id] || {},
      own: store.ownState(id, args),
      reset: (values) => store.ask(id, args, values, true),
    };
    // a variable may begin with a value of the inputs, such as "the last step"
    for (const [name, v] of Object.entries(c.state || {})) if (v.from && env.own[name] === null) env.own[name] = evaluate(v.from, env);
    return env;
  }
  return { enter, get: (id) => components[id] };
}
