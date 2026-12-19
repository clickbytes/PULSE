/* One icon of the activity bar, with its name and a number. */

import { classes, el } from '../core/dom.js';

export default function ActivityItem(cx) {
  const label = cx.text('label'), key = cx.text('shortcut');
  return cx.clickable(el('button', { type: 'button', class: classes('activity-item', cx.flag('active') && 'on'), title: label + (key ? ' (' + key + ')' : ''),
    'aria-label': label, 'aria-pressed': cx.has('active') ? String(cx.flag('active')) : null },
  cx.icon(cx.text('icon')), el('span', { class: 'activity-item-name' }, label), cx.slot('badge', { rail: true })));
}
