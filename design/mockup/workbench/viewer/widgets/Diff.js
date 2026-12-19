/* One line of a comparison: removed, added or the same. */

import { el } from '../core/dom.js';

const LOOKS = { minus: 'minus', plus: 'plus', same: 'equal' };

export default (cx) => el('div', { class: LOOKS[cx.text('kind')] }, cx.text('text'));
