/* A row of a tree: an icon, a name, a code and at most one mark. A folded row shows the mark of what is inside. */

import { classes, el } from '../core/dom.js';
import { mark } from './parts/mark.js';
import { originBadge } from './parts/origin.js';

export default function TreeItem(cx) {
  const label = cx.text('label'), code = cx.text('description'), color = cx.color(cx.text('color')), level = Number(cx.text('level'));
  const folds = cx.flag('twisty'), open = cx.flag('expanded'), chosen = cx.flag('selected'), inTree = cx.given('tree');
  const own = cx.text('mark'), inside = folds && !open ? cx.text('innerMark') : '';
  const icon = cx.icon(cx.text('icon'), 'wb-ti-i');
  icon.style.color = color;
  const arrow = folds ? el('span', { class: 'wb-twb' }, cx.icon(open ? 'down' : 'chev', 'wb-tw')) : el('span', { class: 'wb-tw0' });
  const row = cx.clickable(el('button', { type: 'button', class: classes('wb-ti', chosen && 'on', cx.flag('muted') && 'mut', cx.flag('strong') && 'strong'),
    title: cx.has('summary') ? null : label, style: '--lv:' + level, role: 'treeitem', 'aria-level': inTree ? String(level + 1) : null,
    'aria-selected': inTree && cx.has('selected') ? String(chosen) : null, 'aria-expanded': folds ? String(open) : null, 'data-key': cx.text('key') || null },
  arrow, icon, el('span', { class: 'wb-ti-l clip' }, label), cx.has('description') ? el('span', { class: 'wb-ti-d clip' }, code) : null,
  el('span', { class: 'grow' }), cx.slot('after'),
  own ? mark(cx, own, cx.text('markCount'), cx.text('markHint')) : inside ? mark(cx, inside, '', cx.word('inside') + cx.text('innerHint')) : null));
  if (folds && cx.hears('fold')) {
    arrow.addEventListener('click', (ev) => { ev.preventDefault(); ev.stopPropagation(); cx.fire('fold'); });
    row.addEventListener('fold', () => cx.fire('fold'));
  }
  if (cx.has('summary')) cx.popup(row, () => card(cx, label, code, color), cx.flag('cardOpen'));
  return row;
}
/** the card of a row: its name, what it is in plain words, and the exact words of the record */
function card(cx, label, code, color) {
  const summary = cx.text('summary'), exact = cx.text('exact'), own = cx.text('mark');
  return el('div', { class: 'wb-card', role: 'tooltip', style: color ? '--k:' + color : null },
    el('div', { class: 'wb-card-h' }, el('span', { class: 'wb-kind' }, cx.text('kind')), el('b', null, label), el('span', { class: 'wb-card-c' }, code)),
    summary ? el('p', null, summary, ' ', originBadge(cx, cx.text('summaryOrigin'), cx.word('shortText'))) : null,
    own ? el('div', { class: 'wb-card-m' }, mark(cx, own, '', ''), cx.text('markHint')) : null,
    exact ? [el('div', { class: 'wb-card-l' }, cx.text('exactLabel') || cx.word('exact')), el('p', { class: 'wb-card-x' }, exact)] : null);
}
