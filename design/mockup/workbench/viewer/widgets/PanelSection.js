/* A heading between two groups of rows in a panel, with a tinted count. */

import { el } from '../core/dom.js';

export default function PanelSection(cx) {
  const label = cx.text('label'), count = cx.text('count'), hint = cx.text('hint'), color = cx.color(cx.text('countTone'));
  const tint = color ? '--c2:' + color + ';background:color-mix(in srgb,' + color + ' 22%,' + cx.color('count-ground') + ');color:' + color : null;
  return el('div', { class: 'wb-sec', role: 'separator', title: hint || null, 'aria-label': label + (count ? ', ' + count : '') + (hint ? ': ' + hint : '') },
    el('span', { class: 'wb-sec-l' }, label), count ? el('span', { class: 'wb-count', style: tint }, count) : null);
}
