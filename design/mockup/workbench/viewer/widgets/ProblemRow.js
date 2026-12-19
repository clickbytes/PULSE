/* One thing that needs attention: a sign, what it is and where. The bulb opens what you can do about it. */

import { classes, el } from '../core/dom.js';
import { originBadge } from './parts/origin.js';

export default function ProblemRow(cx) {
  const severity = cx.text('severity'), message = cx.text('message'), word = cx.word(severity);
  return cx.clickable(el('div', { class: classes('wb-pr', cx.flag('selected') && 'on'), role: 'row', tabindex: '0', 'aria-label': word + ': ' + message },
    el('span', { class: 'wb-sevw', title: word }, cx.sign(severity, 'wb-sev ' + severity)), el('span', { class: 'wb-pr-m', title: message }, message),
    el('span', { class: 'wb-pr-loc' }, cx.text('location')), el('span', { class: 'grow' }), originBadge(cx, cx.text('origin')),
    cx.can('fixes') ? el('button', { type: 'button', class: 'wb-bulbbtn', title: cx.word('fixesHint'), 'aria-label': cx.word('fixes'), onclick: (ev) => { ev.stopPropagation(); cx.fire('fixes'); } }, cx.sign('bulb')) : null));
}
