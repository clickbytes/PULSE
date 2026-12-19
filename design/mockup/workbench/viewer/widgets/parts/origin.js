/* The badge that says where a value comes from. The usual origins are quiet: their badge shows only with Alt+O. */

import { classes, el } from '../../core/dom.js';

export function originBadge(cx, origin, source) {
  if (!origin) return null;
  const word = cx.word('OriginBadge.' + origin);
  return el('span', { class: classes('wb-ob', origin, cx.origin(origin).quiet && 'quiet'), title: origin + (source ? ' · ' + source : ''), 'aria-label': word + (word === origin ? '' : ' (' + origin + ')') }, word);
}
