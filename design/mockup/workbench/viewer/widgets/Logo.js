/* The sign and the name of PULSE. */

import { el, svg } from '../core/dom.js';

const PULSE = '<path d="M0 15H8L12 3 19 25 24 8H28L30 15H36"/>';

export default (cx) => [
  el('div', { class: 'logo flex' }, svg({ viewBox: '0 0 36 28', fill: 'none', stroke: cx.color('logo-stroke'), 'stroke-width': '2.6', 'stroke-linejoin': 'round' }, PULSE), cx.text('text')),
  el('div', { class: 'sep' })];
