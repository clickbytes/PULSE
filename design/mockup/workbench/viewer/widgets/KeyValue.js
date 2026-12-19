/* A name on the left and its value on the right. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'key-value' }, el('span', { class: 'grow' }, cx.text('key')), cx.text('value'), cx.slot('after'));
