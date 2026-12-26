/* A number with a dot and a word. */

import { el } from '../core/dom.js';
import { dot } from './parts/dot.js';

export default (cx) => el('span', { class: 'stat' }, cx.has('tone') ? dot(cx, cx.text('tone')) : null, el('b', null, cx.text('value')), ' ' + cx.text('label'));
