/* The head of a document: what it is, its title, its state in words, and at most a few tools. */

import { el } from '../core/dom.js';

export default function DocumentTitle(cx) {
  const tone = cx.color(cx.text('tone'));
  return el('header', { class: 'document-title' },
    el('div', { class: 'document-caption' }, cx.text('caption'), cx.hasSlot('mark') ? cx.slot('mark') : null),
    el('h1', null, cx.text('title')),
    cx.has('state') || cx.hasSlot('tools') ? el('div', { class: 'document-state' },
      cx.has('state') ? el('span', { class: 'document-verdict', style: tone ? 'color:' + tone : null }, cx.has('icon') ? cx.icon(cx.text('icon')) : null, el('span', null, cx.text('state'))) : null,
      cx.hasSlot('tools') ? el('div', { class: 'document-tools' }, cx.slot('tools')) : null) : null);
}
