/* The title of a page with a few numbers next to it. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'page-title' },
  el('div', { class: 'page-title-text' }, el('div', { class: 'caption' }, cx.text('caption')), el('h1', null, cx.text('title'))),
  el('div', { class: 'page-title-stats' }, cx.slot('stats')), cx.slot('tools'));
