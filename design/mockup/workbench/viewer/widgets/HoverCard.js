/* A card about one thing, over the page. */

import { el } from '../core/dom.js';

export default function HoverCard(cx) {
  const title = cx.text('title'), color = cx.color(cx.text('color'));
  return el('div', { class: 'wb-hover', role: 'dialog', 'aria-label': title, style: color ? '--k:' + color : null },
    el('div', { class: 'wb-hover-h' }, el('span', { class: 'wb-kind' }, cx.text('kind')), el('b', { class: 'clip' }, title)),
    el('div', { class: 'wb-hover-b' }, cx.children()));
}
