/* A choice between a few words that stand next to each other. When the value is a map of flags,
   any number of them can be chosen: each word is then a check box. */

import { el } from '../core/dom.js';

export default function Segmented(cx) {
  const now = cx.value('value');
  if (now && typeof now === 'object') {
    return el('div', { class: 'checks' }, cx.raw('options').map((o) => el('label', null,
      el('input', { type: 'checkbox', checked: !!now[o.value], onchange: (e) => cx.change('value', { ...now, [o.value]: e.target.checked }) }),
      el('span', null, cx.fill(o.label)))));
  }
  return el('div', { class: 'segmented' }, cx.raw('options').map((o) =>
    el('button', { type: 'button', class: o.value === now ? 'on' : null, onclick: () => cx.change('value', o.value) }, cx.fill(o.label))));
}
