/* A small heading over a group of lines. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'label caption' }, cx.text('text'));
