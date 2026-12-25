/* A number with a dot and a word. */

import { el } from '../core/dom.js';
import { dot } from './parts/dot.js';

export default (cx) => el('span', { class: 'stat' }, dot(cx, cx.text('tone')), el('b', null, cx.text('value')), ' ' + cx.text('label'));
