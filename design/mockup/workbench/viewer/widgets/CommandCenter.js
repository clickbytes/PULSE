/* The search box in the top bar; it opens the search dialog. */

import { el } from '../core/dom.js';

export default (cx) => cx.clickable(el('button', { type: 'button', class: 'command-center', title: cx.text('hint') || null },
  cx.icon('search'), el('span', { class: 'command-center-text clip' }, cx.text('label')), el('small', null, cx.text('hint'))));
