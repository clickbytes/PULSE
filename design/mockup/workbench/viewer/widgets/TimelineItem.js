/* One step of a timeline. */

import { el } from '../core/dom.js';

export default (cx) => cx.clickable(el('button', { type: 'button', class: cx.flag('selected') ? 'soft' : '' },
  el('span', { class: 'token' }, cx.text('token')), el('span', { class: 'grow' }, el('b', null, cx.text('title')), el('br'), el('small', null, cx.text('text')))));
