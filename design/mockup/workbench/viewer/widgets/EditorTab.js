/* One open page in the row of tabs. */

import { classes, el } from '../core/dom.js';

export default function EditorTab(cx) {
  const active = cx.flag('active'), label = cx.text('label'), icon = cx.icon(cx.text('icon'));
  icon.style.color = cx.color(cx.text('color'));
  return cx.clickable(el('div', { class: classes('wb-tab', active && 'on'), role: 'tab', 'aria-selected': String(active), title: label },
    icon, el('span', { class: 'wb-tab-l' }, label), el('span', { class: 'wb-tab-x' }, cx.slot('close'))));
}
