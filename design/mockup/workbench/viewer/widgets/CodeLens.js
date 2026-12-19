/* Short facts and actions over a page, with a line between them. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'code-lens' }, cx.children().flatMap((e, i) => (i ? [el('span', { class: 'code-lens-bar', 'aria-hidden': 'true' }, '|'), e] : [e])));
