/* One thing that needs attention: a sign, what it is and where. The bulb opens what you can do about it. */

import { classes, el } from '../core/dom.js';
import { originBadge } from './parts/origin.js';

export default function ProblemRow(cx) {
  const severity = cx.text('severity'), message = cx.text('message'), word = cx.word(severity);
  return cx.clickable(el('div', { class: classes('problem-row', cx.flag('selected') && 'on'), role: 'row', tabindex: '0', 'aria-label': word + ': ' + message },
    el('span', { class: classes('problem-row-sign', severity), title: word }, cx.sign(severity)), el('span', { class: 'problem-row-text clip', title: message }, message),
    el('span', { class: 'problem-row-place clip' }, cx.text('location')), el('span', { class: 'grow' }), originBadge(cx, cx.text('origin')),
    cx.can('fixes') ? el('button', { type: 'button', class: 'problem-row-fixes', title: cx.word('fixesHint'), 'aria-label': cx.word('fixes'), onclick: (ev) => { ev.stopPropagation(); cx.fire('fixes'); } }, cx.sign('bulb')) : null));
}
