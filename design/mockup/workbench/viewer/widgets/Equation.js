/* A formula on a line of its own, with its number. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'equation' }, el('span', null, cx.text('text')), el('span', { class: 'equation-number' }, '(' + cx.text('number') + ')'));
