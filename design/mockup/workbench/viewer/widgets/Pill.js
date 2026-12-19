/* A state in one or two words. */

import { classes, el } from '../core/dom.js';

const STATES = ['running', 'waiting', 'queued', 'idle', 'paused', 'done'];

export default function Pill(cx) {
  const tone = cx.text('tone'), known = STATES.includes(tone), ink = !known && cx.color(tone), ground = ink && cx.color(tone + '-bg');
  return el('span', { class: classes('pill', known && tone), style: ink ? 'color:' + ink + (ground ? ';background:' + ground : '') : null }, cx.text('text'));
}
