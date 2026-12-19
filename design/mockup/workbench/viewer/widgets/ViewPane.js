/* A part of a panel that folds. It remembers by itself whether it is folded, unless the panel binds that. */

import { classes, el } from '../core/dom.js';

export default function ViewPane(cx) {
  const folded = cx.has('folded') ? cx.bound('folded') : cx.memory('folded', false);
  const title = cx.text('title'), count = cx.text('count'), open = !folded.get();
  const toggle = () => { folded.set(open); cx.redraw(); };
  const head = el('div', { class: 'wb-pane-h', role: 'button', tabindex: '0', 'aria-expanded': String(open), onclick: toggle,
    onkeydown: (ev) => { if (ev.key === 'Enter' || ev.key === ' ') { ev.preventDefault(); toggle(); } } },
  cx.icon(open ? 'down' : 'chev', 'wb-tw'), el('span', { class: 'wb-pane-t clip' }, title),
  count ? el('span', { class: 'wb-count' }, count) : null, el('span', { class: 'grow' }), el('span', { class: 'wb-tools' }));
  return el('section', { class: classes('wb-pane', cx.raw('grow') && 'grow', !open && 'folded') }, head,
    open ? el('div', { class: 'wb-pane-b', 'data-scroll': 'pane:' + title }, cx.children()) : null);
}
