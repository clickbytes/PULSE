/* A page to read like a research paper: one column of text in the middle, sections under each other. */

import { el } from '../core/dom.js';

export default (cx) => el('article', { class: cx.raw('dense') ? 'document dense' : 'document' }, cx.children());
