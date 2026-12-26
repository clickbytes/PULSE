/* What the bottom place draws around its panels: a row of tabs, the tools and the body. */

import { classes, el } from '../core/dom.js';
import { originFoot } from './parts/origin.js';

export default function Panel(cx) {
  const open = cx.flag('open');
  const body = open ? el('div', { class: 'panel-body', 'data-scroll': 'bottom' }, cx.children()) : null;
  if (body) originFoot(cx, body);
  return el('div', { class: classes('panel', !open && 'folded') },
    el('div', { class: 'panel-head' }, el('div', { class: 'panel-tabs', role: 'tablist' }, cx.slot('tabs')), el('span', { class: 'grow' }),
      el('div', { class: 'small-tools' }, cx.slot('tools'))),
    body);
}
