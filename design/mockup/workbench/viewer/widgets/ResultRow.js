/* A row that leads somewhere: an icon, a name, a detail and, on the right, a key or a word. */

import { classes, el } from '../core/dom.js';
import { keys } from './parts/keys.js';
import { originBadge } from './parts/origin.js';

const KEYS = /^(Ctrl|Alt|Shift|F\d|Esc|Enter)\b/;

export default function ResultRow(cx) {
  const right = cx.text('right'), icon = cx.icon(cx.text('icon'), 'wb-rr-i'), color = cx.color(cx.text('color'));
  if (color) icon.style.color = color;
  return cx.clickable(el('div', { class: classes('wb-rr', cx.flag('selected') && 'on'), role: 'option', style: cx.raw('level') ? '--lv:' + cx.raw('level') : null },
    icon, el('span', { class: 'wb-rr-l' }, cx.text('label')), el('span', { class: 'wb-rr-d clip' }, cx.text('detail')), el('span', { class: 'grow' }),
    originBadge(cx, cx.text('origin'), cx.text('source')),
    right && (KEYS.test(right) ? keys(right) : el('span', { class: 'wb-rr-r' }, right))));
}
