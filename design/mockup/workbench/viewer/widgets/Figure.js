/* A table or a drawing with its number and a caption that says what one sees. */

import { classes, el } from '../core/dom.js';

export default function Figure(cx) {
  const table = cx.raw('kind') === 'table', note = cx.has('note') ? el('sup', { class: 'note-mark' }, cx.text('note')) : null;
  const caption = el('figcaption', null, el('b', null, cx.text('label')), ' ', cx.text('caption'), note);
  const inside = cx.children();
  return el('figure', { class: classes('figure', table && 'figure-table', cx.flag('wide') && 'wide') }, table ? [caption, inside] : [inside, caption]);
}
