/* The notes at the end of a document: where its facts come from, each said once. */

import { el } from '../core/dom.js';

export default (cx) => el('ol', { class: 'notes' }, (cx.value('items') || []).map((n) => el('li', null, el('span', { class: 'notes-mark' }, n.mark), el('span', null, n.text))));
