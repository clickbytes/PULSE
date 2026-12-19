/* Things next to each other. The look "inline" lets them flow as one paragraph. */

import { classes, el } from '../core/dom.js';

export default function Row(cx) {
  const look = cx.raw('style');
  if (look === 'inline') return el('div', { class: 'row-inline' }, cx.children().flatMap((e, i) => (i ? [' ', e] : [e])));
  const style = [cx.has('align') && 'align-items:' + cx.raw('align'), cx.has('gap') && 'gap:' + cx.raw('gap') + 'px', cx.raw('wrap') && 'flex-wrap:wrap'].filter(Boolean).join(';');
  return el('div', { class: classes('row', look), style: style || null }, cx.children());
}
