/* One answer to "can I rely on this?": a sign, a question and what is known. An unanswered line never alarms. */

import { classes, el } from '../core/dom.js';
import { originBadge } from './parts/origin.js';

const SIGNS = { recorded: 'within', computed: 'within', declared: 'declared', notrecorded: 'notrun', na: 'na', warn: 'tension' };

export default function TrustItem(cx) {
  const state = cx.text('state'), word = cx.word(state), plain = cx.text('stateLabel') || word;
  const label = cx.text('label'), value = cx.text('value'), note = cx.text('note'), acts = cx.hears('click');
  const shown = value || (state === 'notrecorded' || state === 'na' ? plain : '');
  return cx.clickable(el('div', { class: classes('trust-item', state, acts && 'acts'), role: acts ? 'button' : 'listitem', tabindex: acts ? '0' : null,
    'aria-label': label + ': ' + (plain === word ? word : plain + ' (' + word + ')') + (value ? ', ' + value : '') + (note ? '. ' + note : '') },
  el('span', { class: 'sign', title: word }, cx.sign(SIGNS[state])),
  el('span', { class: 'trust-item-main' }, el('span', { class: 'trust-item-name' }, label), ' ', shown ? el('span', { class: 'trust-item-value' }, shown) : null),
  el('span', { class: 'trust-item-aside' }, originBadge(cx, cx.text('origin'), cx.text('source'))), note ? el('span', { class: 'trust-item-note' }, note) : null));
}
