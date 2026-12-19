/* One step of a timeline. */

import { classes, el } from '../core/dom.js';

export default (cx) => cx.clickable(el('button', { type: 'button', class: classes('timeline-item', cx.flag('selected') && 'on') },
  el('span', { class: 'token' }, cx.text('token')), el('span', { class: 'grow' }, el('b', null, cx.text('title')), el('br'), el('small', null, cx.text('text')))));
