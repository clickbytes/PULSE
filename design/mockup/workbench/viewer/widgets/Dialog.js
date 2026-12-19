/* A box on top of the window. */

import { classes, el } from '../core/dom.js';

export default function Dialog(cx) {
  const close = () => cx.fire('close');
  const box = el('dialog', { class: classes('dialog', cx.raw('kind')) },
    el('div', { class: 'dialog-head' }, el('h2', { class: 'grow' }, cx.text('title')),
      el('button', { type: 'button', 'aria-label': cx.word('close'), onclick: close }, '✕')),
    el('div', { class: 'dialog-body' }, cx.children()));
  box.addEventListener('cancel', (ev) => { ev.preventDefault(); close(); });
  return cx.modal(box);
}
