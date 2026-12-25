/* One formula on its own line; ^(...) is set as an exponent. */

import { el } from '../core/dom.js';

export default (cx) => el('div', { class: 'formula' }, cx.text('text').split(/\^\(([^)]*)\)/).map((p, i) => (i % 2 ? el('sup', null, p) : p)));
