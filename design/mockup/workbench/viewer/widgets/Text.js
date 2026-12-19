/* A piece of text in one of the named styles. */

import { classes, el } from '../core/dom.js';

const TAGS = { h2: 'h2', p: 'p', small: 'small', bold: 'b' };

export default function Text(cx) {
  const look = cx.raw('style'), paint = cx.paint(cx.text('tone'));
  return el(TAGS[look] || 'span', { class: classes(paint.class, look === 'grow' && 'grow') || null, style: paint.style }, cx.text('text'));
}
