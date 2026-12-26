/* Running text of a document, with references to records inside the sentence. */

import { el } from '../core/dom.js';
import { pieces } from './parts/pieces.js';

export default function Paragraph(cx) {
  const lead = cx.has('lead') ? el('b', { class: 'paragraph-lead' }, cx.text('lead')) : null;
  const value = cx.value('pieces'), mark = cx.flag('quote') ? ['“', '”'] : ['', ''];
  // one string, such as what a person typed, is one piece of plain words
  return el('p', { class: 'paragraph' }, lead, lead ? ' ' : null, typeof value === 'string' ? mark[0] + value + mark[1]
    : pieces(value, cx.hears('click') ? (piece) => cx.fire('click', { piece }) : null));
}
