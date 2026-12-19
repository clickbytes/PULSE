/* What the bottom place draws around its panels: a row of tabs, the tools and the body. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'wb-panel' },
  el('div', { class: 'wb-ptabs' }, el('div', { class: 'wb-ptabs-l', role: 'tablist' }, cx.slot('tabs')), el('span', { class: 'grow' }),
    el('div', { class: 'wb-tools' }, cx.slot('tools'))),
  el('div', { class: 'wb-pbody', 'data-scroll': 'bottom' }, cx.children()));
