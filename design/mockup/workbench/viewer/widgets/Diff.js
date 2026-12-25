/* One line of a comparison: removed, added or the same. */

import { classes, el } from '../core/dom.js';

export default (cx) => el('div', { class: classes('diff', cx.text('kind')) }, cx.text('text'));
