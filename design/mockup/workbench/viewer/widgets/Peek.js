/* A quick look at another thing without leaving the page. */

import { classes, el } from '../core/dom.js';

export default function Peek(cx) {
  const color = cx.color(cx.text('color')), opens = cx.hears('open');
  return el('section', { class: 'peek', style: color ? '--ink:' + color : null },
    el('div', { class: 'peek-head' }, el('span', { class: classes('peek-title clip', opens && 'acts'), onclick: opens && (() => cx.fire('open')) }, cx.text('title')), el('span', { class: 'grow' }),
      el('button', { type: 'button', class: 'peek-close', title: cx.word('closeHint'), 'aria-label': cx.word('close'), onclick: (ev) => { ev.stopPropagation(); cx.fire('close'); } }, cx.icon('x'))),
    el('div', { class: 'peek-body' }, cx.children()));
}
