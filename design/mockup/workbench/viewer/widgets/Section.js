/* One numbered section of a document. */

import { el } from '../core/dom.js';

export default (cx) => el('section', { class: 'section' },
  el('h2', null, cx.has('number') ? el('span', { class: 'section-number' }, cx.text('number')) : null, el('span', null, cx.text('title'))),
  cx.children());
