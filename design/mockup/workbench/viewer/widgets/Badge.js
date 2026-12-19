/* The number on the icon or the tab of a panel. Nothing to count draws nothing. */

import { el } from '../core/dom.js';

export default function Badge(cx) {
  const text = cx.text('text'), hint = cx.text('hint');
  if (!text || text === '0') return null;
  return el('span', { class: cx.given('rail') ? 'wb-badge' : 'wb-count', title: hint || null, 'aria-label': hint ? hint + ': ' + text : null }, text);
}
