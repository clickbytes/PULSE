/* Things under each other. */

import { classes, el } from '../core/dom.js';

const LOOKS = { page: 'inside', feed: 'xfeed', head: 'wb-labhead' };

export default function Stack(cx) {
  const style = [cx.has('gap') && 'display:flex;flex-direction:column;gap:' + cx.raw('gap') + 'px', cx.raw('scroll') && 'overflow:auto',
    cx.has('maxHeight') && 'max-height:' + cx.raw('maxHeight') + 'px'].filter(Boolean).join(';');
  return el('div', { class: classes('stack', LOOKS[cx.raw('style')]), style: style || null, 'data-scroll': cx.raw('scroll') ? cx.id : null }, cx.children());
}
