/* Things under each other. */

import { classes, el } from '../core/dom.js';
import { originFoot } from './parts/origin.js';

export default function Stack(cx) {
  const style = [cx.has('gap') && 'display:flex;flex-direction:column;gap:' + cx.raw('gap') + 'px', cx.raw('scroll') && 'overflow:auto',
    cx.has('maxHeight') && 'max-height:' + cx.raw('maxHeight') + 'px'].filter(Boolean).join(';');
  const box = el('div', { class: classes('stack', cx.raw('style')), style: style || null, 'data-scroll': cx.raw('scroll') ? cx.id : null }, cx.children());
  if (cx.raw('style') === 'page') originFoot(cx, box);
  return box;
}
