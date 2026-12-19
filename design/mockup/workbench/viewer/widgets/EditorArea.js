/* The middle of the window: one or two groups of pages side by side. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'editor-area' }, cx.children());
