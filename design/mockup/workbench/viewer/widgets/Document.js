/* A page to read like a research paper: one column of text in the middle, sections under each other. */

import { el } from '../core/dom.js';

export default function Document(cx) {
  const kids = [cx.children()].flat(), aside = kids.find((k) => k.classList.contains('aside'));
  // a wide page puts the aside beside the text (Aside.css): from the summary on, over all rows of the column
  const lead = kids.findIndex((k) => k.classList.contains('paragraph'));
  const style = aside ? '--rows-above:' + (kids.length - 2) + ';--from:' + (Math.max(lead, 0) + 1) : null;
  return el('article', { class: cx.raw('dense') ? 'document dense' : 'document', style }, kids);
}
