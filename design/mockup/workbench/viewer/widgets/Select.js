/* A choice from a short list that opens. */

import { el } from '../core/dom.js';

export default function Select(cx) {
  const now = cx.value('value');
  const field = el('select', { class: 'select', 'aria-label': cx.text('label') || null, onchange: () => cx.change('value', field.value) },
    cx.raw('options').map((o) => el('option', { value: o.value, selected: o.value === now }, cx.fill(o.label))));
  return field;
}
