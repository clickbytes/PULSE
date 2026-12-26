/* The frame of the window: one slot for every place of framework.json. */

import { classes, el } from '../core/dom.js';

export default function Workbench(cx) {
  const large = cx.flag('showBottom') && cx.flag('bottomLarge');
  // the strip of tabs never goes away; folded, the bottom place is as high as that strip
  const open = cx.flag('showBottom');
  const bottom = el('div', { class: classes('window-bottom', !open && 'folded'), style: open && !large ? 'height:' + cx.raw('bottomHeight') + 'px' : null }, cx.slot('bottom'));
  return [
    el('div', { class: classes('window', large && 'bottom-large') },
      el('div', { class: 'window-top' }, cx.slot('top')),
      el('div', { class: 'window-middle' },
        el('div', { class: 'window-icons' }, cx.slot('rail')),
        cx.flag('showLeft') ? el('div', { class: 'window-left', style: 'width:' + cx.raw('leftWidth') + 'px' }, cx.slot('left')) : null,
        el('div', { class: 'window-center' }, el('div', { class: 'window-pages' }, cx.slot('center')), bottom),
        cx.flag('showRight') ? el('div', { class: 'window-right', style: 'width:' + cx.raw('rightWidth') + 'px' }, cx.slot('right')) : null),
      el('div', { class: 'window-status' }, cx.slot('status'))),
    cx.slot('overlay')];
}
