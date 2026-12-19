/* A row of tabs, the path of the page and the page itself. */

import { classes, el } from '../core/dom.js';

export default function EditorGroup(cx) {
  const active = cx.flag('active'), scroll = (what) => what + ':' + cx.text('key');
  const group = el('div', { class: classes('wb-group', active && 'active') },
    el('div', { class: 'wb-tabrow' },
      el('div', { class: 'wb-tabs', role: 'tablist', 'data-scroll': scroll('tabs') }, cx.slot('tabs')),
      el('div', { class: 'wb-tools wb-eact' }, cx.slot('tools'))),
    el('div', { class: 'wb-crumbs' }, cx.slot('path')),
    el('div', { class: 'wb-gbody wb-desk', 'data-scroll': scroll('page') }, cx.children()));
  // a click anywhere gives an unfocused group the keyboard and then goes on to what was hit
  if (!active) group.addEventListener('click', () => cx.fire('focus'), true);
  return group;
}
