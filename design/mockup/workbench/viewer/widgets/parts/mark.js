/* A mark of the lab tree: a shape, a colour and words (docs/EXPLORER-PL.md D7). There is no mark for "all is well". */

import { el } from '../../core/dom.js';

export function mark(cx, name, count, hint) {
  const { sign, color } = cx.mark(name), words = hint || cx.word('Mark.' + name);
  return el('span', { class: 'wb-tm', style: 'color:' + cx.color(color), title: words, 'aria-label': (count ? count + ', ' : '') + words }, cx.sign(sign, 'wb-tmg'), count || null);
}
