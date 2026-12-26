/* A card about one thing, over the page. */

import { el } from '../core/dom.js';

export default function HoverCard(cx) {
  const title = cx.text('title'), color = cx.color(cx.text('color'));
  const card = el('div', { class: 'hover-card', role: 'dialog', 'aria-label': title, style: color ? '--ink:' + color : null },
    el('div', { class: 'hover-card-head' }, el('span', { class: 'kind' }, cx.text('kind')), el('b', null, title)),
    el('div', { class: 'hover-card-body' }, cx.children()));
  // under the link or the row that names the thing, when the page has one; else it stays in its corner
  const code = cx.text('kind').split(' ').pop();
  cx.after(() => {
    const host = card.offsetParent;
    const at = host && [...host.querySelectorAll('a, button')].find((e) => !card.contains(e) && e.textContent.trim() === code);
    if (!at) return;
    // below the whole text the name stands in, or above it when there is no room below: never over it
    const to = at.getBoundingClientRect(), text = (at.closest('p') || at).getBoundingClientRect(), from = host.getBoundingClientRect();
    card.style.right = card.style.bottom = 'auto';
    card.style.left = Math.max(0, Math.min(to.left - from.left, host.clientWidth - card.offsetWidth - 16)) + 'px';
    const below = text.bottom + 4 + card.offsetHeight <= from.bottom;
    card.style.top = (below ? text.bottom + 4 : text.top - 4 - card.offsetHeight) - from.top + host.scrollTop + 'px';
  });
  return card;
}
