/* A card about one thing, over the page. */

import { el } from '../core/dom.js';

export default function HoverCard(cx) {
  const title = cx.text('title'), color = cx.color(cx.text('color'));
  return el('div', { class: 'hover-card', role: 'dialog', 'aria-label': title, style: color ? '--ink:' + color : null },
    el('div', { class: 'hover-card-head' }, el('span', { class: 'kind' }, cx.text('kind')), el('b', { class: 'clip' }, title)),
    el('div', { class: 'hover-card-body' }, cx.children()));
}
