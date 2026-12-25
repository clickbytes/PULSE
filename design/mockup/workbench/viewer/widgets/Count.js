/* A number in a small box. */

import { el } from '../core/dom.js';

export default (cx) => el('span', { class: 'count' }, cx.text('value'));
