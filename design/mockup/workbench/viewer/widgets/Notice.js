/* A box that must not be missed: a caption, a title, a sentence and what to do. */

import { el } from '../core/dom.js';

const LOOKS = { warn: ['notice warn', 'cap '], info: ['notice', 'cap blue'], ok: ['notice', 'cap green'] };

export default function Notice(cx) {
  const [box, caption] = LOOKS[cx.raw('tone')];
  return el('div', { class: box }, el('div', { class: caption }, cx.icon(cx.text('icon')), ' ', cx.text('caption')),
    el('h3', null, cx.text('title')), el('p', null, cx.text('text')),
    cx.hasSlot('tools') ? el('div', { class: 'tools' }, cx.slot('tools')) : null);
}
