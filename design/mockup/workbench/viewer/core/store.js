/* What the window remembers. Three kinds of state, each with one owner:

   contexts  app > lab > project > selection: shared; only commands change them
   own       the state of one component (one set per open document for a page); only that component changes it
   memory    what a single widget remembers about itself, such as a folded pane

   Content is what the files say; nothing changes it. */

const copy = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));
const defaults = (vars) => Object.fromEntries(Object.entries(vars || {}).map(([k, d]) => [k, copy(d.default)]));

export function createStore({ contexts, content, components }) {
  let state, own, memory;

  function reset() {
    state = Object.fromEntries(Object.entries(contexts).map(([name, c]) => [name, defaults(c.state)]));
    own = new Map();
    memory = new Map();
  }
  /** a page has one state per document, any other component has one */
  const ownKey = (id, args) => (components[id].kind === 'page' ? id + ':' + args.doc : id);

  function ownState(id, args) {
    const key = ownKey(id, args || {});
    if (!own.has(key)) own.set(key, defaults(components[id].state));
    return own.get(key);
  }
  reset();
  return {
    reset,
    /** the state of one context, for the commands */
    context: (name) => state[name],
    /** state and content of every context, for the inputs of components */
    all: () => Object.fromEntries(Object.keys(contexts).map((name) => [name, { ...content[name], ...state[name] }])),
    ownState,
    /** what a command may ask of a component: values for its own variables, after a reset when `fresh`; an empty value asks nothing */
    ask(id, args, values, fresh) {
      if (fresh) own.delete(ownKey(id, args || {}));
      const mine = ownState(id, args);
      for (const [k, v] of Object.entries(values || {})) {
        if (v === null || v === undefined) continue;
        if (!(k in mine)) throw new Error(id + ' has no state ' + k);
        mine[k] = copy(v);
      }
    },
    cell(key, initial) {
      return { get: () => (memory.has(key) ? memory.get(key) : initial), set: (v) => { memory.set(key, v); } };
    },
    /** everything, for tests */
    snapshot: () => ({ ...copy(state), own: Object.fromEntries(own), memory: Object.fromEntries(memory) }),
  };
}
