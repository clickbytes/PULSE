/* The meaning of the colours of a drawing. */

import { el } from '../core/dom.js';
import { dot } from './parts/dot.js';

export default (cx) => el('div', { class: 'legend' }, (cx.value('items') || []).map((it) => el('span', null, it.sign ? el('b', { style: 'color:' + cx.color(it.color) }, it.sign) : dot(cx, it.tone, cx.color(it.color)), ' ' + it.label)));
