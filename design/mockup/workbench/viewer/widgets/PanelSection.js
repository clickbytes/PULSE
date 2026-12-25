/* A heading between two groups of rows in a panel, with a tinted count. */

import { classes, el } from '../core/dom.js';

export default function PanelSection(cx) {
  const label = cx.text('label'), count = cx.text('count'), hint = cx.text('hint'), color = cx.color(cx.text('countTone'));
  return el('div', { class: 'panel-section', role: 'separator', title: hint || null, 'aria-label': label + (count ? ', ' + count : '') + (hint ? ': ' + hint : '') },
    el('span', null, label), count ? el('span', { class: classes('badge', color && 'tinted'), style: color ? '--ink:' + color : null }, count) : null);
}
