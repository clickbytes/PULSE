/* A titled group on a page. */

import { el } from '../core/dom.js';

export default (cx) => el('section', { class: 'card' },
  el('div', { class: 'top' }, cx.icon(cx.text('icon')), el('h2', { class: 'grow' }, cx.text('title')),
    cx.has('count') ? el('span', { class: 'num' }, cx.text('count')) : null, cx.slot('tools')),
  cx.children());
