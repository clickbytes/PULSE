/* The list of what you can do about one problem. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'wb-qf', role: 'menu' },
  el('div', { class: 'wb-qf-h' }, cx.sign('bulb', 'wb-bulb'), el('span', null, cx.text('title'))), el('div', { class: 'wb-qf-b' }, cx.children()));
