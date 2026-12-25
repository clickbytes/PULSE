/* A quiet box around a few lines. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'shade' }, cx.children());
