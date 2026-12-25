/* A piece of text in one of the named styles. */

import { classes, el } from '../core/dom.js';

const TAGS = { h2: 'h2', p: 'p', small: 'small', bold: 'b' };

export default function Text(cx) {
  const look = cx.raw('style'), color = cx.color(cx.text('tone'));
  return el(TAGS[look] || 'span', { class: classes('text', look === 'grow' && 'grow'), style: color ? 'color:' + color : null }, cx.text('text'));
}
