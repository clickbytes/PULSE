/* A thin line between two groups. */

import { el } from '../core/dom.js';

export default () => el('div', { class: 'hairline', style: 'height:1px;background:var(--line)' });
