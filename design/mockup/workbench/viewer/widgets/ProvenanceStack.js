/* The steps a thing went through before it got here, newest first. */

import { classes, el } from '../core/dom.js';
import { originBadge } from './parts/origin.js';

export default function ProvenanceStack(cx) {
  const steps = cx.value('frames') || [], at = cx.value('selected');
  return el('div', { class: 'wb-stack', role: 'list', 'aria-label': cx.word('name') }, steps.map((step, i) => {
    const on = at === i, color = cx.color(step.kind), args = { frame: step, i };
    return el('div', { class: classes('wb-frame', on && 'on'), role: 'listitem', 'aria-current': on ? 'true' : null, style: 'cursor:pointer',
      onclick: () => cx.fire('click', args), ondblclick: () => cx.fire('dblclick', args) },
    el('span', { class: 'wb-fi', 'aria-hidden': 'true' }, on ? '▸' : String(i)), el('span', { class: 'wb-fk', style: color ? 'color:' + color : null }, step.kind || ''),
    el('span', { class: 'wb-fid' }, step.id === undefined ? '' : String(step.id)), el('span', { class: 'wb-fl' }, step.label || ''), originBadge(cx, step.origin, step.source));
  }), steps.length ? null : el('div', { class: 'wb-frame none' }, cx.word('none')));
}
