/* A small round dot in the colour of a tone. */

import { classes, el } from '../../core/dom.js';

export function dot(cx, tone, color) {
  const paint = cx.paint(tone);
  return el('i', { class: classes('dot', paint.class), style: paint.style || (color ? 'color:' + color : null) });
}
