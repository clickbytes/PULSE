/* A row of a list that leads somewhere, as in the side panels: a sign, a name and, under it, a quiet detail. */

import { classes, el } from '../core/dom.js';
import { keys } from './parts/keys.js';
import { mark } from './parts/mark.js';

export default function Item(cx) {
  const sign = cx.text('mark') ? mark(cx, cx.text('mark'), '', '') : cx.text('icon') ? cx.icon(cx.text('icon')) : cx.has('keys') ? keys(cx.text('keys')) : null;
  const parts = [sign,
    el('span', { class: 'item-words' }, el('span', { class: 'item-name' }, cx.text('label')), cx.text('detail') ? el('span', { class: 'item-detail' }, cx.text('detail')) : null),
    cx.flag('arrow') ? cx.icon('arrow', 'item-arrow') : null];
  const row = cx.hears('click') ? cx.clickable(el('button', { type: 'button', class: classes('item', sign && 'signed', cx.flag('quiet') && 'quiet') }, parts))
    : el('div', { class: classes('item', sign && 'signed') }, parts);
  return cx.flag('heading') ? el('h2', { class: 'item-heading' }, row) : row;
}
