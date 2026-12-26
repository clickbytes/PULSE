/* One thing that needs attention: a sign, what it is and where. The bulb opens what you can do about it. */

import { classes, el } from '../core/dom.js';
import { originBadge } from './parts/origin.js';

/** a chosen row that is not in sight goes right under the head of its group, so no row above it is cut */
function show(row) {
  let box = row.parentElement;
  while (box && getComputedStyle(box).overflowY === 'visible') box = box.parentElement;
  const head = box && box.querySelector('.panel-section');
  if (!head) return row.scrollIntoView({ block: 'nearest' });
  const top = box.getBoundingClientRect().top + head.offsetHeight, end = box.getBoundingClientRect().top + box.clientHeight;
  const place = row.getBoundingClientRect(), last = (row.nextElementSibling || row).getBoundingClientRect();
  if (place.top < top || last.bottom > end) box.scrollTop += place.top - top;
}
export default function ProblemRow(cx) {
  const severity = cx.text('severity'), message = cx.text('message'), word = cx.word(severity);
  const row = cx.clickable(el('div', { class: classes('problem-row', cx.flag('selected') && 'on'), role: 'row', tabindex: '0', 'aria-label': word + ': ' + message },
    el('span', { class: classes('problem-row-sign', severity), title: word }, cx.sign(severity)), el('span', { class: 'problem-row-main' }, el('span', { class: 'problem-row-text' }, message), ' ', el('span', { class: 'problem-row-place' }, cx.text('location'))), originBadge(cx, cx.text('origin')),
    cx.can('fixes') ? el('button', { type: 'button', class: 'problem-row-fixes', title: cx.word('fixesHint'), 'aria-label': cx.word('fixes'), onclick: (ev) => { ev.stopPropagation(); cx.fire('fixes'); } }, cx.sign('bulb')) : null));
  // what can be done about the picked row stands under it and has to be in sight, whole
  if (cx.flag('selected')) cx.after(() => show(row));
  return row;
}
