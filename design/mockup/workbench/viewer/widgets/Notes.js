/* The notes at the end of a document: where its facts come from, each said once. */

import { el } from '../core/dom.js';

export default (cx) => {
  const items = cx.value('items') || [], marked = items.some((n) => n.mark);
  return el('ol', { class: marked ? 'notes' : 'notes unmarked' }, items.map((n) => el('li', null, marked ? el('span', { class: 'notes-mark' }, n.mark) : null, el('span', null, n.text))));
};
