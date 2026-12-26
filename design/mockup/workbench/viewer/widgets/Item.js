/* A row of a list that leads somewhere, as in the side panels: a sign, a name and, under it, a quiet detail. */

import { classes, el } from '../core/dom.js';
import { keys } from './parts/keys.js';
import { mark } from './parts/mark.js';

export default function Item(cx) {
  const quiet = cx.flag('quiet'), goes = cx.hears('click');
  // a quiet row has no sign of its own, but keeps the place of one, so that its words stand under the names
  const sign = cx.text('mark') ? mark(cx, cx.text('mark'), '', '') : cx.text('icon') ? cx.icon(cx.text('icon')) : cx.has('keys') ? keys(cx.text('keys'))
    : quiet ? el('span', { class: 'item-gap' }) : null;
  // the arrow says that the row opens something: a row that does nothing has none
  // the arrow may not stand alone on a new line, so it is kept with the last word
  const label = cx.text('label'), cut = label.lastIndexOf(' ') + 1;
  const name = el('span', { class: 'item-name' }, goes
    ? [el('span', { class: 'item-text' }, label.slice(0, cut)), el('span', { class: 'item-end' }, el('span', { class: 'item-text' }, label.slice(cut)), cx.icon('arrow', 'item-arrow'))]
    : label);
  const detail = cx.text('detail') ? el('span', { class: 'item-detail' }, cx.text('detail')) : null;
  // a fact reads label first: there the detail is the label and stands above the value
  const parts = [sign, el('span', { class: 'item-words' }, cx.flag('over') ? [detail, name] : [name, detail])];
  const row = goes ? cx.clickable(el('button', { type: 'button', class: classes('item', sign && 'signed', quiet && 'quiet') }, parts))
    : el('div', { class: classes('item', sign && 'signed') }, parts);
  return cx.flag('heading') ? el('h2', { class: 'item-heading' }, row) : row;
}
