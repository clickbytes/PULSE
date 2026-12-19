/* The path of the page under the tabs. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'crumb' }, cx.children(), el('span', { class: 'grow' }));
