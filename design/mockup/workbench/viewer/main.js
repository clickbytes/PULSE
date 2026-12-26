/* Puts the window together. The only file that knows every part; each part gets only what it needs. */

import { createStore } from './core/store.js';
import { createTheme } from './core/theme.js';
import { createComponents } from './core/components.js';
import { createCommands } from './core/commands.js';
import { createActions } from './core/actions.js';
import { createNodes } from './core/nodes.js';
import { createWindow } from './core/window.js';
import { createPopups } from './core/popup.js';
import { bindKeys } from './tools/keys.js';
import { createOrigins } from './tools/origins.js';
import { createPlayer } from './tools/player.js';
import { pressTestInputs } from './tools/testing.js';
import widgets from '@all/widgets';
import handlers from '@all/commands';

const model = JSON.parse(document.getElementById('model').textContent);
const { manifest, contexts, content, components, words, commands: specs } = model;
const asked = new URLSearchParams(location.hash.replace(/^#/, ''));

const store = createStore({ contexts, content, components });
const theme = createTheme(model.theme);
const ui = { store, theme, widgets, popups: createPopups(), words: words.widgets, components: createComponents({ components, words: words.components, store }) };
const later = (ms, name, args) => { clearTimeout(later.timer); later.timer = setTimeout(() => ui.actions.run([{ do: name, ...args }], { scope: {} }), ms); };
const commands = createCommands({ specs, handlers, store, content, components, later });
ui.actions = createActions({
  commands,
  onChange: () => ui.redraw(),
  onError: (a, e) => { console.error('[mockup] ' + a.do + ': ' + e.message); commands.run('toast', { text: a.do + ': ' + e.message }); },
});
const { nodes, root } = createNodes(ui);
ui.nodes = nodes;

const origins = createOrigins(theme, asked.get('overlay') === '1');
const run = (list) => ui.actions.run(list, { scope: {} });
const player = createPlayer({ shots: manifest.shots, scenarios: manifest.scenarios, reset: store.reset, run });
const redraw = createWindow({ app: document.getElementById('app'), draw: () => root(manifest.root), ui });
ui.redraw = () => { ui.popups.close(); redraw(); origins.draw(); player.draw(); };

bindKeys({
  keys: manifest.keys, run, dialogOpen: () => !!store.context('app').dialog,
  listen(ev) {
    const key = ev.key.toLowerCase();
    if (ev.altKey && key === 'o') { origins.toggle(); return true; }
    if (ev.altKey && key === 's') { player.toggleList(); return true; }
    if (ev.key === 'Escape') player.closeList();
    return false;
  },
});

try {
  if (asked.get('scenario')) player.play(asked.get('scenario'), asked.get('step'));
  else if (asked.get('shot')) player.show(asked.get('shot'));
  else ui.redraw();
  pressTestInputs({ asked, snapshot: () => ({ ...player.status(), state: JSON.stringify(store.snapshot()) }) });
} catch (e) {
  document.title = 'ERR ' + e.message;
  console.error(e);
}
window.MOCKUP_TEST = { starts: () => [...Object.keys(manifest.shots).map((n) => ['shot', n]), ...Object.entries(manifest.scenarios).flatMap(([n, s]) => s.steps.map((_, i) => ['step', n, i + 1]))],
  start: ([what, name, step]) => (what === 'shot' ? player.show(name) : player.play(name, step)), keys: () => manifest.keys.map((k) => k.key), snapshot: store.snapshot, run };
