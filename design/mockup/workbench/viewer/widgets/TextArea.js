/* A few lines of text to fill in. */

import { el } from '../core/dom.js';

export default function TextArea(cx) {
  const field = el('textarea', { rows: cx.raw('rows'), placeholder: cx.text('placeholder') || null, 'aria-label': cx.text('label') || null,
    oninput: () => cx.change('value', field.value) });
  field.value = cx.bound('value').get() || '';
  return field;
}
