/* One fact in the status bar or the top bar. */

import { classes, el } from '../core/dom.js';

export default function StatusItem(cx) {
  const text = cx.text('text'), tone = cx.text('tone'), acts = cx.hears('click');
  return cx.clickable(el(acts ? 'button' : 'span', { type: acts ? 'button' : null, class: classes('wb-si', tone && 't-' + tone), title: [text, cx.text('hint')].filter(Boolean).join(' · ') || null },
    cx.has('icon') ? cx.icon(cx.text('icon')) : null, el('span', { class: 'wb-si-t' }, text)));
}
