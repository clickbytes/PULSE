/* One check: a sign and a word for its result, its name, its kind and a detail. The run button shows on hover. */

import { classes, el } from '../core/dom.js';

export default function CheckItem(cx) {
  const state = cx.text('state'), label = cx.text('label'), kind = cx.text('kind'), folds = cx.has('expanded'), open = cx.flag('expanded');
  const word = state ? cx.word(state) : '', detail = cx.text('detail') || '';
  return cx.clickable(el('div', { class: 'check-item', role: 'treeitem', style: '--level:' + (cx.text('level') || 0), 'aria-expanded': folds ? String(open) : null,
    'aria-label': label + (word ? ' (' + word + ')' : '') + (kind ? ', ' + kind : '') },
  folds ? cx.icon(open ? 'down' : 'chev', 'fold') : el('span', { class: 'no-fold' }),
  state ? el('span', { class: classes('sign', state), title: word }, cx.sign(state)) : el('span', { class: 'sign' }),
  el('span', { class: 'check-item-main' }, el('span', { class: 'check-item-name' }, label), kind ? el('span', { class: 'check-item-kind clip', title: kind }, kind) : null,
    // where there is no room beside the name, the word of the result stands under it, unless the detail already says it
    word && !detail.toLowerCase().includes(word.split(',')[0].toLowerCase()) ? el('span', { class: 'check-item-word' }, word) : null, el('span', { class: 'check-item-text' }, detail)),
  cx.can('run') ? el('button', { type: 'button', class: 'check-item-run', title: cx.word('run'), 'aria-label': cx.word('run'), onclick: (ev) => { ev.stopPropagation(); cx.fire('run'); } }, cx.icon('play')) : null));
}
