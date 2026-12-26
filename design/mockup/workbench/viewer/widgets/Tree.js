/* A tree with one tab stop and arrow keys, as in the W3C tree view pattern. Moving the focus opens nothing; Enter does. */

import { el } from '../core/dom.js';

const TYPING_PAUSE = 700;

export default function Tree(cx) {
  const box = el('div', { class: 'tree', role: 'tree', 'data-scroll': 'tree', 'aria-label': cx.text('label') }, cx.children({ tree: true }));
  const rows = [...box.querySelectorAll('[role=treeitem]')];
  const level = (r) => Number(r.getAttribute('aria-level')), open = (r) => r.getAttribute('aria-expanded');
  const stopAt = (r) => rows.forEach((x) => x.setAttribute('tabindex', x === r ? '0' : '-1'));
  const fold = (r) => r.dispatchEvent(new Event('fold'));
  stopAt(rows.find((r) => r.getAttribute('aria-selected') === 'true') || rows[0]);
  box.addEventListener('focusin', (ev) => { const r = ev.target.closest('[role=treeitem]'); if (r) stopAt(r); });

  let typed = '', pause = null;
  const byLetters = (key, i) => {
    clearTimeout(pause);
    pause = setTimeout(() => { typed = ''; }, TYPING_PAUSE);
    typed += key.toLowerCase();
    const from = i + (typed.length > 1 ? 0 : 1);
    return [...rows.slice(from), ...rows.slice(0, from)].find((r) => r.querySelector('.tree-item-name').textContent.toLowerCase().startsWith(typed));
  };
  // each key answers with the row that gets the focus, or with nothing when it folded or opened one
  const KEYS = {
    ArrowDown: (r, i) => rows[i + 1], ArrowUp: (r, i) => rows[i - 1], Home: () => rows[0], End: () => rows[rows.length - 1],
    ArrowRight: (r, i) => { if (open(r) === 'false') fold(r); else if (open(r) === 'true' && rows[i + 1] && level(rows[i + 1]) > level(r)) return rows[i + 1]; return null; },
    ArrowLeft: (r, i) => { if (open(r) === 'true') { fold(r); return null; } return rows.slice(0, i).reverse().find((x) => level(x) < level(r)); },
  };
  box.addEventListener('keydown', (ev) => {
    if (ev.ctrlKey || ev.altKey || ev.metaKey) return;
    const i = rows.indexOf(ev.target.closest('[role=treeitem]'));
    if (i < 0) return;
    let to = null;
    if (ev.key === 'Escape') { if (!cx.closePopup()) return; ev.stopPropagation(); }
    else if (KEYS[ev.key]) to = KEYS[ev.key](rows[i], i);
    else if (/^\S$/.test(ev.key)) to = byLetters(ev.key, i);
    else return;
    ev.preventDefault();
    if (to) to.focus();
  });
  // the tree is as high as a number of whole rows, and the picked row is one of them
  cx.after(() => {
    const height = rows[0] ? rows[0].offsetHeight : 0, top = parseFloat(getComputedStyle(box).paddingTop);
    if (!height) return;
    box.style.paddingBottom = '0px';
    box.style.marginBottom = '0px';
    box.style.marginBottom = Math.max(0, box.clientHeight - top) % height + 'px';
    const picked = rows.find((r) => r.getAttribute('aria-selected') === 'true');
    if (!picked) return;
    const below = picked.offsetTop - rows[0].offsetTop + height - (box.clientHeight - top);
    if (below > box.scrollTop) box.scrollTop = Math.ceil(below / height) * height;
  });
  return box;
}
