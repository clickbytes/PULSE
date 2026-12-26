/* A button in one of the named looks. */

import { classes, el } from '../core/dom.js';

// beside an icon these looks write their label small
const SMALL = ['icon', 'ghost'];

export default function Button(cx) {
  const look = cx.text('variant') || 'plain', label = cx.text('label');
  return cx.clickable(el('button', { type: 'button', class: classes('button', look, cx.flag('active') && 'on'), title: cx.text('hint') || label || null, 'aria-pressed': cx.has('active') ? String(cx.flag('active')) : null, disabled: cx.flag('disabled') },
    cx.has('icon') ? cx.icon(cx.text('icon')) : null, label && cx.has('icon') && SMALL.includes(look) ? el('span', null, label) : label));
}
