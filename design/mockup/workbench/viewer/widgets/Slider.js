/* A number chosen on a line. */

import { el } from '../core/dom.js';

export default function Slider(cx) {
  const field = el('input', { class: 'slider', type: 'range', min: cx.number('min'), max: cx.number('max'), step: cx.number('step'), 'aria-label': cx.text('label') || null,
    oninput: () => cx.change('value', Number(field.value)) });
  field.value = cx.value('value');
  return field;
}
