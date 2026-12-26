/* A sentence made of pieces: plain words, strong words, references to records and marks of notes. */

import { el } from '../../core/dom.js';

/** pick: what a click on a reference does, or null */
export function pieces(list, pick) {
  return (list || []).map((p) => {
    if (p.note) return el('sup', { class: 'note-mark' }, p.note);
    if (p.strong) return el('b', null, p.strong);
    if (!p.ref) return p.text;
    return el('button', { type: 'button', class: 'cite', 'data-about': p.about || null, 'aria-description': p.about || null, onclick: pick ? (ev) => { ev.stopPropagation(); pick(p); } : null }, p.ref);
  });
}
