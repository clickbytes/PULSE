/* One answer to "can I rely on this?": a sign, a question and what is known. An unanswered line never alarms. */

import { classes, el } from '../core/dom.js';
import { originBadge } from './parts/origin.js';

const SIGNS = { recorded: 'within', computed: 'within', declared: 'declared', notrecorded: 'notrun', na: 'na', warn: 'tension' };

export default function TrustItem(cx) {
  const state = cx.text('state'), word = cx.word(state), plain = cx.text('stateLabel') || word;
  const label = cx.text('label'), value = cx.text('value'), note = cx.text('note'), acts = cx.hears('click');
  const shown = value || (state === 'notrecorded' || state === 'na' ? plain : '');
  return cx.clickable(el('div', { class: classes('wb-tr', state, acts && 'act'), role: acts ? 'button' : 'listitem', tabindex: acts ? '0' : null,
    'aria-label': label + ': ' + (plain === word ? word : plain + ' (' + word + ')') + (value ? ', ' + value : '') + (note ? '. ' + note : '') },
  el('span', { class: 'wb-trg', title: word }, cx.sign(SIGNS[state], 'wb-trgi')), el('span', { class: 'wb-tr-l' }, label),
  shown ? el('span', { class: classes('wb-tr-v', !value && 'calm') }, shown) : null, el('span', { class: 'grow' }),
  originBadge(cx, cx.text('origin'), cx.text('source')), note ? el('span', { class: 'wb-tr-n' }, note) : null));
}
