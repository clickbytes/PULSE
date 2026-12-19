/* Start states and scenarios. Both are lists of commands, the same ones a person runs. Only in the mockup. */

import { el } from '../core/dom.js';

export function createPlayer({ shots, scenarios, reset, run }) {
  let playing = null, listing = false;

  function start(commands) { reset(); run(commands || []); }
  /** step n (from 1) of a scenario, from a fresh window */
  function play(name, n) {
    const steps = scenarios[name].steps;
    n = Math.max(1, Math.min(steps.length, Number(n) || 1));
    playing = { name, step: n };
    listing = false;
    start(steps[n - 1].do);
    try { history.replaceState(null, '', '#scenario=' + encodeURIComponent(name) + '&step=' + n); } catch (_) { /* a file URL may refuse */ }
  }
  function draw() {
    document.querySelectorAll('#player,#scenarios').forEach((e) => e.remove());
    if (listing) document.body.append(list());
    if (playing) document.body.append(bar());
  }
  const button = (attrs, text, onclick) => el('button', { type: 'button', ...attrs, onclick }, text);
  const list = () => el('div', { id: 'scenarios', role: 'dialog', 'aria-label': 'Scenarios' },
    el('div', { class: 'player-head' }, el('b', { class: 'grow' }, 'Scenarios'), el('small', null, 'Alt+S')),
    Object.entries(scenarios).map(([name, s]) => button(null, [el('b', null, s.title),
      el('small', null, name + ' · ' + s.steps.length + (s.steps.length === 1 ? ' step' : ' steps'))], () => play(name, 1))));
  function bar() {
    const { name, step } = playing, { title, steps } = scenarios[name];
    return el('div', { id: 'player', role: 'region', 'aria-label': 'Scenario player' },
      el('div', { class: 'player-head' }, el('b', { class: 'grow' }, title),
        button({ title: 'Close the scenario bar', 'aria-label': 'Close the scenario bar' }, '✕', () => { playing = null; draw(); })),
      el('p', null, steps[step - 1].caption),
      el('div', { class: 'player-foot' }, el('span', null, 'step ' + step + ' / ' + steps.length), el('span', { class: 'grow' }),
        button({ disabled: step <= 1 }, 'Prev', () => play(name, step - 1)),
        button({ class: 'player-next', disabled: step >= steps.length }, 'Next', () => play(name, step + 1))));
  }
  return {
    draw, play,
    show(name) { playing = null; if (!shots[name]) throw new Error('unknown shot ' + name); start(shots[name].do); },
    toggleList() { listing = !listing; draw(); },
    closeList() { const was = listing; listing = false; if (was) draw(); },
    status: () => ({ player: playing ? playing.name + ':' + playing.step : '', listing: listing ? '1' : '' }),
  };
}
