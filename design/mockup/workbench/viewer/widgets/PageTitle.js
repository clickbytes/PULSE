/* The title of a page with a few numbers next to it. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'title' },
  el('div', { class: 'grow' }, el('div', { id: 'division', class: 'cap' }, cx.text('caption')), el('h1', { id: 'name' }, cx.text('title'))),
  el('div', { class: 'flex', id: 'stats' }, cx.slot('stats')), cx.slot('tools'));
