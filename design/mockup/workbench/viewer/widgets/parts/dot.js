/* A small round dot in the colour of a tone. */

import { el } from '../../core/dom.js';

export function dot(cx, tone, color) {
  const ink = cx.color(tone) || color;
  return el('i', { class: 'dot', style: ink ? 'color:' + ink : null });
}
