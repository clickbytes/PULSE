/* Columns of given widths. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'columns', style: 'display:grid;grid-template-columns:' + cx.raw('widths').join(' ') + ';gap:' + cx.raw('gap') + 'px' }, cx.children());
