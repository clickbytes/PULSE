/* One small card next to an element, such as the card of a tree row. It opens on hover or keyboard focus,
   stays while the pointer is on it and closes with Esc (WCAG 1.4.13). */

const OPENS_AFTER = 350, CLOSES_AFTER = 150;

export function createPopups() {
  let card = null, timer = null;
  const later = (f, ms) => { clearTimeout(timer); timer = setTimeout(f, ms); };

  function close() {
    clearTimeout(timer);
    if (card) card.remove();
    const was = card;
    card = null;
    return !!was;
  }
  function open(anchor, make) {
    close();
    card = make();
    document.body.append(card);
    const r = anchor.getBoundingClientRect();
    card.style.left = r.right + 4 + 'px';
    card.style.top = Math.max(8, Math.min(r.top - 6, innerHeight - card.offsetHeight - 8)) + 'px';
    card.addEventListener('mouseenter', () => clearTimeout(timer));
    card.addEventListener('mouseleave', close);
  }
  function attach(anchor, make) {
    anchor.addEventListener('mouseenter', () => later(() => open(anchor, make), OPENS_AFTER));
    anchor.addEventListener('mouseleave', () => later(close, CLOSES_AFTER));
    anchor.addEventListener('focus', () => { if (anchor.matches(':focus-visible')) later(() => open(anchor, make), OPENS_AFTER); });
    anchor.addEventListener('blur', close);
  }
  return { open, attach, close };
}
