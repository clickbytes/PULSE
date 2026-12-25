/* The mark of a row in the lab tree, with its words: missing, decision, over or changed. */

import { mark } from './parts/mark.js';

export default (cx) => mark(cx, cx.text('mark'), '', cx.text('hint'));
