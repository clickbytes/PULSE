/* The badge that says where a value comes from. The usual origins are quiet: their badge shows only with Alt+O. */

import { classes, el } from '../../core/dom.js';

export function originBadge(cx, origin, source) {
  if (!origin) return null;
  const word = cx.word('OriginBadge.' + origin), { color, quiet } = cx.origin(origin);
  return el('span', { class: classes('origin-badge tinted', origin, quiet && 'quiet'), style: '--ink:' + cx.color(color), title: origin + (source ? ' · ' + source : ''), 'aria-label': word + (word === origin ? '' : ' (' + origin + ')') }, word);
}

/* The usual origin has a quiet badge; a page or a panel that holds such a line says it once, at its foot. */
export function originFoot(cx, box) {
  if (box.querySelector('.origin-badge.declared.quiet')) box.append(el('p', { class: 'origin-foot' }, cx.word('OriginBadge.note')));
}
