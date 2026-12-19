/* The top bar. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'wb-titlebar' }, cx.children());
