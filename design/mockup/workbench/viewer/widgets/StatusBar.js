/* The line at the bottom of the window. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'wb-statusbar' }, cx.children());
