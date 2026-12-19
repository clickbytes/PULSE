/* One line of text to fill in. */

import { el } from '../core/dom.js';

export default function TextInput(cx) {
  const field = el('input', { class: 'text', type: 'text', placeholder: cx.text('placeholder') || null, 'aria-label': cx.text('label') || null,
    oninput: () => cx.change('value', field.value) });
  field.value = cx.bound('value').get() || '';
  return field;
}
