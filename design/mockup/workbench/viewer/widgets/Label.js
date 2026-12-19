/* A small heading over a group of lines. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'cap labelx' }, cx.text('text'));
