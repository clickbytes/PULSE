/* What stands where there is nothing to show. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'empty' }, cx.text('text'));
