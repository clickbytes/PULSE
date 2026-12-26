/* The list of what you can do about one problem. */

import { el } from '../core/dom.js';

export default function QuickFix(cx) {
  const menu = el('div', { class: 'quick-fix', role: 'menu' },
    el('div', { class: 'quick-fix-head' }, cx.sign('bulb'), el('span', null, cx.text('title'))), el('div', { class: 'quick-fix-body' }, cx.children()));
  // it opens upwards from its row, with its right edge under the bulb, and stays inside the panel of the row
  cx.after(() => {
    let row = menu.previousElementSibling;
    while (row && !row.matches('.problem-row')) row = row.previousElementSibling;
    if (!row) return;
    const at = row.getBoundingClientRect();
    menu.style.left = 'auto';
    menu.style.right = innerWidth - at.right + 8 + 'px';
    menu.style.bottom = innerHeight - at.top + 4 + 'px';
    menu.style.width = Math.min(560, at.width - 16) + 'px';
    menu.style.maxHeight = at.top - 12 + 'px';
  });
  return menu;
}
