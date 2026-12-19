/* The list of what you can do about one problem. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'quick-fix', role: 'menu' },
  el('div', { class: 'quick-fix-head' }, cx.sign('bulb'), el('span', null, cx.text('title'))), el('div', { class: 'quick-fix-body' }, cx.children()));
