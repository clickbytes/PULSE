/* A box on top of the window. */

import { el } from '../core/dom.js';

export default function Dialog(cx) {
  const close = () => cx.fire('close');
  const box = el('dialog', { id: 'modal', class: cx.raw('kind') === 'search' ? 'wb-paldlg' : null },
    el('div', { class: 'top' }, el('h2', { id: 'heading', class: 'grow' }, cx.text('title')),
      el('button', { type: 'button', 'aria-label': cx.word('close'), onclick: close }, '✕')),
    el('div', { id: 'content' }, cx.children()));
  box.addEventListener('cancel', (ev) => { ev.preventDefault(); close(); });
  return cx.modal(box);
}
