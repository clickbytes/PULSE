/* One check: a sign and a word for its result, its name, its kind and a detail. The run button shows on hover. */

import { classes, el } from '../core/dom.js';

export default function CheckItem(cx) {
  const state = cx.text('state'), label = cx.text('label'), kind = cx.text('kind'), folds = cx.has('expanded'), open = cx.flag('expanded');
  const word = state ? cx.word(state) : '';
  return cx.clickable(el('div', { class: 'wb-ci', role: 'treeitem', style: '--lv:' + (cx.text('level') || 0), 'aria-expanded': folds ? String(open) : null,
    'aria-label': label + (word ? ' (' + word + ')' : '') + (kind ? ', ' + kind : '') },
  folds ? cx.icon(open ? 'down' : 'chev', 'wb-tw') : el('span', { class: 'wb-tw0' }),
  state ? el('span', { class: classes('wb-st', state), title: word }, cx.sign(state)) : el('span', { class: 'wb-st0' }),
  el('span', { class: 'wb-ci-l clip' }, label), kind ? el('span', { class: 'wb-ci-k clip' }, kind) : null, el('span', { class: 'wb-ci-d clip' }, cx.text('detail')),
  cx.can('run') ? el('button', { type: 'button', class: 'wb-run', title: cx.word('run'), 'aria-label': cx.word('run'), onclick: (ev) => { ev.stopPropagation(); cx.fire('run'); } }, cx.icon('play')) : null));
}
