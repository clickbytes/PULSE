/* What the left or the right place draws around a panel: its title, its tools and its body. */

import { classes, el } from '../core/dom.js';

export default function SidePanel(cx) {
  const side = cx.text('side');
  return el('div', { class: classes('side-panel', side) },
    el('div', { class: 'side-panel-head' }, el('span', { class: 'side-panel-title clip' }, cx.text('title')), el('span', { class: 'small-tools' }, cx.slot('tools'))),
    el('div', { class: 'side-panel-body', 'data-scroll': side }, cx.children()));
}
