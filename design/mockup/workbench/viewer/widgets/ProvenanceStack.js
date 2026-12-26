/* The steps a thing went through before it got here, newest first. */

import { classes, el, pressable } from '../core/dom.js';
import { originBadge } from './parts/origin.js';

export default function ProvenanceStack(cx) {
  const steps = cx.value('frames') || [], at = cx.value('selected');
  return el('div', { class: 'provenance-stack', role: 'list', 'aria-label': cx.word('name') }, steps.map((step, i) => {
    const on = at === i, color = cx.color(step.kind), args = { frame: step, i };
    return pressable(el('div', { class: classes('provenance-step', on && 'on'), role: 'listitem', 'aria-current': on ? 'true' : null, style: 'cursor:pointer',
      onclick: () => cx.fire('click', args), ondblclick: () => cx.fire('dblclick', args) },
    el('span', { class: 'provenance-step-at', 'aria-hidden': 'true' }, on ? '▸' : String(i)), el('span', { class: 'kind', style: color ? '--ink:' + color : null }, step.kind || ''),
    el('span', { class: 'provenance-step-code' }, step.id === undefined ? '' : String(step.id)), el('span', { class: 'provenance-step-name clip' }, step.label || ''), originBadge(cx, step.origin, step.source)));
  }), steps.length ? null : el('div', { class: 'provenance-step none' }, cx.word('none')));
}
