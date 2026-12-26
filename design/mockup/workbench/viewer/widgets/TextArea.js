/* A few lines of text to fill in. */

import { el } from '../core/dom.js';

export default function TextArea(cx) {
  const field = el('textarea', { rows: cx.raw('rows'), placeholder: cx.text('placeholder') || null, 'aria-label': cx.text('label') || null,
    oninput: () => cx.change('value', field.value) });
  field.value = cx.bound('value').get() || '';
  // each change of `jump` brings the form that holds the field into view
  if (cx.has('jump')) {
    const now = !!cx.value('jump'), seen = cx.memory('jump', false);
    if (seen.get() !== now) cx.after(() => { seen.set(now); (field.closest('.columns > .stack') || field).scrollIntoView({ block: 'start' }); });
  }
  return field;
}
