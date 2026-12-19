/* A button in one of the named looks. */

import { classes, el } from '../core/dom.js';

const LOOKS = { primary: 'primary', outline: 'outline', soft: 'soft', ghost: '', link: 'linkx', icon: 'ico', menu: 'menu', plain: '' };

// beside an icon these looks write their label small
const SMALL = ['icon', 'ghost'];

export default function Button(cx) {
  const look = cx.text('variant') || 'plain', style = LOOKS[look], label = cx.text('label');
  return cx.clickable(el('button', { type: 'button', class: classes(style, cx.flag('active') && (style ? 'on' : 'soft')), title: cx.text('hint') || label || null, disabled: cx.flag('disabled') },
    cx.has('icon') ? cx.icon(cx.text('icon')) : null, label && cx.has('icon') && SMALL.includes(look) ? el('span', { class: 'small' }, label) : label));
}
