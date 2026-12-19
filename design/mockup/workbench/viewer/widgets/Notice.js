/* A box that must not be missed: a caption, a title, a sentence and what to do. */

import { classes, el } from '../core/dom.js';

const COLORS = { warn: 'amber', info: 'accent_text', ok: 'green' };

export default function Notice(cx) {
  const tone = cx.raw('tone');
  return el('div', { class: classes('notice', tone), style: '--ink:' + cx.color(COLORS[tone]) }, el('div', { class: 'caption' }, cx.icon(cx.text('icon')), ' ', cx.text('caption')),
    el('h3', null, cx.text('title')), el('p', null, cx.text('text')),
    cx.hasSlot('tools') ? el('div', { class: 'notice-tools' }, cx.slot('tools')) : null);
}
