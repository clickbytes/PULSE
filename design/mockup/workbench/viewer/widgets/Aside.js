/* What a document refers to: its references and notes. At the end of a narrow page, beside the text of a wide one. */

import { el } from '../core/dom.js';

export default (cx) => el('aside', { class: 'aside' }, cx.children());
