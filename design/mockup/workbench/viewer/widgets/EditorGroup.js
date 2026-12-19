/* A row of tabs, the path of the page and the page itself. */

import { classes, el } from '../core/dom.js';

export default function EditorGroup(cx) {
  const active = cx.flag('active'), scroll = (what) => what + ':' + cx.text('key');
  const group = el('div', { class: classes('editor-group', active && 'active') },
    el('div', { class: 'editor-group-top' },
      el('div', { class: 'editor-group-tabs', role: 'tablist', 'data-scroll': scroll('tabs') }, cx.slot('tabs')),
      el('div', { class: 'small-tools editor-group-tools' }, cx.slot('tools'))),
    el('div', { class: 'editor-group-path' }, cx.slot('path')),
    el('div', { class: 'editor-group-page', 'data-scroll': scroll('page') }, cx.children()));
  // a click anywhere gives an unfocused group the keyboard and then goes on to what was hit
  if (!active) group.addEventListener('click', () => cx.fire('focus'), true);
  return group;
}
