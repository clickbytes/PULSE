/* A choice between a few words that stand next to each other. */

import { el } from '../core/dom.js';

export default function Segmented(cx) {
  const now = cx.value('value');
  return el('div', { class: 'seg' }, cx.raw('options').map((o) =>
    el('button', { type: 'button', class: o.value === now ? 'on' : '', onclick: () => cx.change('value', o.value) }, cx.fill(o.label))));
}
