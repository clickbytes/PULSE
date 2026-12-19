/* The column of icons that chooses what the left panel shows. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'wb-act labels', role: 'toolbar', 'aria-orientation': 'vertical', 'aria-label': cx.word('name') },
  cx.children(), el('span', { class: 'grow' }), cx.slot('bottom'));
