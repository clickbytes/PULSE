/* Running text of a document, with references to records inside the sentence. */

import { el } from '../core/dom.js';
import { pieces } from './parts/pieces.js';

export default function Paragraph(cx) {
  const lead = cx.has('lead') ? el('b', { class: 'paragraph-lead' }, cx.text('lead')) : null;
  return el('p', { class: 'paragraph' }, lead, lead ? ' ' : null, pieces(cx.value('pieces'), cx.hears('click') ? (piece) => cx.fire('click', { piece }) : null));
}
