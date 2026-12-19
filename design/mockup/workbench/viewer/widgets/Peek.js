/* A quick look at another thing without leaving the page. */

import { classes, el } from '../core/dom.js';

export default function Peek(cx) {
  const color = cx.color(cx.text('color')), opens = cx.hears('open');
  return el('section', { class: 'wb-peek', style: color ? '--k:' + color : null },
    el('div', { class: 'wb-peek-h' }, el('span', { class: classes('wb-peek-t clip', opens && 'link'), onclick: opens && (() => cx.fire('open')) }, cx.text('title')), el('span', { class: 'grow' }),
      el('button', { type: 'button', class: 'wb-x on', title: cx.word('closeHint'), 'aria-label': cx.word('close'), onclick: (ev) => { ev.stopPropagation(); cx.fire('close'); } }, cx.icon('x'))),
    el('div', { class: 'wb-peek-b' }, cx.children()));
}
