/* A word with its meaning on hover and focus. */

import { el } from '../core/dom.js';

export default function Term(cx) {
  const meaning = cx.text('meaning');
  return el('span', { class: 'wb-term', tabindex: '0', title: meaning, 'aria-description': meaning, 'data-meaning': meaning }, cx.text('label'));
}
