/* The frame of the window: one slot for every place of framework.json. */

import { classes, el } from '../core/dom.js';

export default function Workbench(cx) {
  const bottom = cx.flag('showBottom') ? el('div', { class: 'wb-panelwrap' }, cx.slot('bottom')) : null;
  return [
    el('div', { class: classes('wb center', bottom && cx.flag('bottomLarge') && 'max'), style: '--sw:' + cx.raw('leftWidth') + 'px;--pw:' + cx.raw('rightWidth') + 'px;--ph:' + cx.raw('bottomHeight') + 'px' },
      el('div', { class: 'wb-title' }, cx.slot('top')),
      el('div', { class: 'wb-top' },
        el('div', { class: 'wb-actwrap' }, cx.slot('rail')),
        cx.flag('showLeft') ? el('div', { class: 'wb-side' }, cx.slot('left')) : null,
        el('div', { class: 'wb-center' }, el('div', { class: 'wb-editor' }, cx.slot('center')), bottom),
        cx.flag('showRight') ? el('div', { class: 'wb-props' }, cx.slot('right')) : null),
      el('div', { class: 'wb-statuswrap' }, cx.slot('status'))),
    cx.slot('overlay')];
}
