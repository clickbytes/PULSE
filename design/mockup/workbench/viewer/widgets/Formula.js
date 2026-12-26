/* One formula on its own line; ^(...) is set as an exponent. */

import { el } from '../core/dom.js';

export default (cx) => (cx.has('number')
  ? el('div', { class: 'equation' }, el('span', null, cx.text('text')), el('span', { class: 'equation-number' }, '(' + cx.text('number') + ')'))
  : el('div', { class: 'formula' }, cx.text('text')));
