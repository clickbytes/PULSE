/* A state in one or two words. */

import { el } from '../core/dom.js';

export default function Pill(cx) {
  const color = cx.color(cx.text('tone'));
  return el('span', { class: 'pill tinted', style: color ? '--ink:' + color : null }, cx.text('text'));
}
