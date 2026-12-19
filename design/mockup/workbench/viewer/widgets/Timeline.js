/* Steps in time, under each other. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'timeline' }, cx.children());
