/* A folded part of a document, such as the sources. Its head is quiet, like the head of a section. */

import { el } from '../core/dom.js';

export default function Disclosure(cx) {
  const folded = cx.bound('folded'), title = cx.text('title'), open = !folded.get();
  const head = el('button', { type: 'button', class: 'disclosure-head', 'aria-expanded': String(open), onclick: () => { folded.set(open); cx.redraw(); } },
    cx.icon(open ? 'down' : 'chev', 'fold'), el('span', null, title));
  return el('section', { class: 'disclosure' }, head, open ? el('div', { class: 'disclosure-body' }, cx.children()) : null);
}
