/* One step of a timeline, as one row: its id, what happened, the state after it. */

import { classes, el } from '../core/dom.js';

export default (cx) => cx.clickable(el('button', { type: 'button', class: classes('timeline-item', cx.flag('selected') && 'on') },
  el('span', { class: 'step-id' }, cx.text('token')), el('span', null, cx.text('text')), el('b', null, cx.text('title'))));
