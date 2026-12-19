/* Alt+O: outlines every node with the origin of what it shows and the state of its plan. Only in the mockup. */

import { el } from '../core/dom.js';

const CANNOT_HOLD = new Set(['INPUT', 'SELECT', 'TEXTAREA', 'SVG', 'TR', 'TABLE', 'TBODY', 'THEAD', 'OPTION', 'DIALOG', 'HR']);

export function createOrigins({ origins, color: named, origin }, on) {
  const color = (name) => named(origin(name).color);
  function draw() {
    document.body.classList.toggle('ov', on);
    document.querySelectorAll('.ov-badge,#ov-legend').forEach((e) => e.remove());
    if (!on) return;
    for (const e of document.querySelectorAll('[data-ov-origin]')) {
      const c = color(e.getAttribute('data-ov-origin'));
      e.style.outline = '2px ' + (e.hasAttribute('data-ov-own') ? 'solid ' : 'dashed ') + c;
      e.style.outlineOffset = '-2px';
      if (CANNOT_HOLD.has(e.tagName.toUpperCase())) continue;
      if (getComputedStyle(e).position === 'static') e.style.position = 'relative';
      e.append(el('span', { class: 'ov-badge', style: 'background:' + c }, e.getAttribute('data-ov-badge')));
    }
    document.body.append(el('div', { id: 'ov-legend' }, el('b', null, 'Origin overlay'), ' (Alt+O)',
      Object.keys(origins).map((name) => el('div', null, el('i', { style: 'background:' + color(name) }), name)),
      el('div', { class: 'ovnote' }, 'solid: own origin · dashed: own plan, inherited origin')));
  }
  return { draw, toggle: () => { on = !on; draw(); } };
}
