/* The list of records a document refers to, one line each. */

import { el } from '../core/dom.js';

export default (cx) => el('ul', { class: 'references' }, (cx.value('items') || []).map((item) => el('li', null,
  el('button', { type: 'button', class: 'cite', onclick: () => cx.fire('click', { item }) }, item.ref),
  el('span', null, el('b', null, item.name), ' ', item.about))));
