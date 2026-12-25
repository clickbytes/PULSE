/* One frame of the window: draws the root component and keeps the focus and the scroll positions. */

const FIELDS = 'input,textarea,select';

export function createWindow({ app, draw, ui }) {
  const afterwards = [], modals = [];
  ui.after = (f) => { afterwards.push(f); };
  ui.modal = (d) => { modals.push(d); };

  const byNid = (id) => document.querySelector('[data-nid="' + id + '"]');
  const byKey = (name, value) => [...document.querySelectorAll('[' + name + ']')].find((e) => e.getAttribute(name) === value);

  /** where the keyboard and the scroll bars are, by stable names */
  function remember() {
    const active = document.activeElement;
    const near = (sel) => (active && active.closest ? active.closest(sel) : null);
    const named = near('[data-nid]'), row = near('[data-key]');
    return {
      active, nid: named && named.getAttribute('data-nid'), key: row && row.getAttribute('data-key'),
      caret: active && typeof active.selectionStart === 'number' ? [active.selectionStart, active.selectionEnd] : null,
      scrolls: [...document.querySelectorAll('[data-scroll]')].filter((e) => e.scrollTop || e.scrollLeft)
        .map((e) => [e.getAttribute('data-scroll'), e.scrollTop, e.scrollLeft]),
    };
  }
  function restore({ active, nid, key, caret, scrolls }) {
    for (const [name, top, left] of scrolls) {
      const e = byKey('data-scroll', name);
      if (e) { e.scrollTop = top; e.scrollLeft = left; }
    }
    for (const d of modals) { try { d.showModal(); } catch (_) { d.setAttribute('open', ''); } }
    if (modals.length && !nid) { const first = modals[0].querySelector(FIELDS); if (first) first.focus(); }
    if (key === null && nid) {
      const e = byNid(nid), field = e && (e.matches(FIELDS + ',button') ? e : e.querySelector(FIELDS));
      if (field) field.focus();
      if (field && caret && field.setSelectionRange) { try { field.setSelectionRange(...caret); } catch (_) { /* not a text field */ } }
    }
    if (key !== null && !modals.length) { const row = byKey('data-key', key); if (row) row.focus(); }
  }
  return function redraw() {
    const kept = remember();
    modals.length = 0;
    afterwards.length = 0;
    app.replaceChildren(...draw());
    restore(kept);
    for (const f of afterwards) f();
  };
}
