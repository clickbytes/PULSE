/* A short message at the bottom. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'toast', role: 'status' }, cx.text('text'));
