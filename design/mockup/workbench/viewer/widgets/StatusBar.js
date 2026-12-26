/* The line at the bottom of the window. The order of the items is their order of importance: when there is no
   room, the last one leaves as a whole. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'status-bar' }, cx.children());
