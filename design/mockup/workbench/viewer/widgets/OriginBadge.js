/* Says where a value comes from: the files, a calculation, a description or an example. */

import { originBadge } from './parts/origin.js';

export default (cx) => originBadge(cx, cx.text('origin'), cx.text('source'));
