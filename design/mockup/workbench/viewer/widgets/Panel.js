/* What the bottom place draws around its panels: a row of tabs, the tools and the body. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'panel' },
  el('div', { class: 'panel-head' }, el('div', { class: 'panel-tabs', role: 'tablist' }, cx.slot('tabs')), el('span', { class: 'grow' }),
    el('div', { class: 'small-tools' }, cx.slot('tools'))),
  el('div', { class: 'panel-body', 'data-scroll': 'bottom' }, cx.children()));
