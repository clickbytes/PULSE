/* What the left or the right place draws around a panel: its title, its tools and its body. */

import { classes, el } from '../core/dom.js';

const LOOKS = { left: ['wb-sidebar', 'wb-sb'], right: ['wb-properties', 'wb-prop'] };

export default function SidePanel(cx) {
  const side = cx.text('side'), [box, part] = LOOKS[side];
  return el('div', { class: box },
    el('div', { class: part + '-h' }, el('span', { class: classes(part + '-t', 'clip') }, cx.text('title')), el('span', { class: 'wb-tools' }, cx.slot('tools'))),
    el('div', { class: part + '-b', 'data-scroll': side }, cx.children()));
}
