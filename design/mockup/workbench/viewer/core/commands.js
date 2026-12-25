/* The commands of the window. commands.json says what each takes and which contexts it changes;
   the files of viewer/commands say how. A command gets only the contexts it declares. */

export function createCommands({ specs, handlers, store, content, components, later }) {
  const table = {};
  for (const [name, spec] of Object.entries(specs)) {
    if (!handlers[name]) throw new Error('the command ' + name + ' has no code');
    table[name] = { spec, handler: handlers[name] };
  }
  function run(name, args) {
    const entry = table[name];
    if (!entry) throw new Error('unknown command ' + name);
    const cx = { content, components, later, run };
    for (const context of entry.spec.changes) {
      if (context === 'page') cx.ask = store.ask;
      else cx[context] = store.context(context);
    }
    entry.handler(cx, args || {});
  }
  return { run };
}
