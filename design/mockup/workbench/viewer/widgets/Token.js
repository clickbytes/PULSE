/* The code of a thing, such as C-017. It opens the thing when it has a click. */

import { el } from '../core/dom.js';

export default function Token(cx) {
  const color = cx.color(cx.text('color')), acts = cx.hears('click');
  return cx.clickable(el(acts ? 'button' : 'span', { type: acts ? 'button' : null, class: 'token', style: color ? 'color:' + color : null }, cx.text('text')));
}
