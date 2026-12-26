/* Things next to each other. The look "inline" lets them flow as one paragraph. */

import { classes, el } from '../core/dom.js';

export default function Row(cx) {
  const look = cx.raw('style');
  if (look === 'inline') return el('div', { class: 'row-inline' }, cx.children().flatMap((e, i) => (i ? [' ', e] : [e])));
  const style = [cx.has('align') && 'align-items:' + cx.raw('align'), cx.has('gap') && 'gap:' + cx.raw('gap') + 'px', cx.raw('wrap') && 'flex-wrap:wrap'].filter(Boolean).join(';');
  const kids = cx.children();
  // a line or a strip has fixed places: the sign, what wraps in its own column, the addition on the right
  if (look === 'line' || look === 'strip') {
    const at = kids.findIndex((e) => e.matches?.('.spacer'));
    const signed = look === 'line' && kids.length > 1 && !!kids[0].matches?.('.glyph, .mark, .sign, .dot');
    if (at >= 0 || signed) {
      const body = kids.slice(signed ? 1 : 0, at >= 0 ? at : kids.length), aside = at >= 0 ? kids.slice(at + 1) : [];
      return el('div', { class: classes('row', look, 'split', signed && 'signed'), style: style || null }, signed ? kids[0] : null,
        el('div', { class: 'row-body' }, look === 'line' ? body.flatMap((e, i) => (i ? [' ', e] : [e])) : body),
        aside.length ? el('div', { class: 'row-aside' }, aside) : null);
    }
  }
  return el('div', { class: classes('row', look), style: style || null }, kids);
}
