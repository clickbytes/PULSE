/* The search field of the search box and its rows. Arrows move between the rows, Enter opens one. */

import { el } from '../core/dom.js';

export default function PaletteList(cx) {
  const at = cx.memory('row', 0), mode = cx.text('mode');
  const list = el('div', { class: 'wb-pal-list', role: 'listbox' }, cx.children());
  const rows = [...list.querySelectorAll('[role=option]')];
  const point = () => rows.forEach((r, i) => r.classList.toggle('kb', i === at.get()));
  const KEYS = {
    ArrowDown: () => { if (rows.length) at.set((at.get() + 1) % rows.length); },
    ArrowUp: () => { if (rows.length) at.set((at.get() + rows.length - 1) % rows.length); },
    Enter: () => { if (cx.hears('enter')) cx.fire('enter', { value: field.value }); else if (rows[at.get()]) rows[at.get()].click(); },
  };
  const field = el('input', { type: 'text', class: 'wb-pal-in', placeholder: cx.text('placeholder') || null, autocomplete: 'off', spellcheck: 'false', 'aria-label': cx.text('placeholder') || cx.word('name'),
    oninput: () => { at.set(0); cx.change('value', field.value); },
    onkeydown: (ev) => {
      if (!KEYS[ev.key]) return;
      ev.preventDefault();
      KEYS[ev.key]();
      point();
      if (ev.key !== 'Enter' && rows[at.get()]) rows[at.get()].scrollIntoView({ block: 'nearest' });
    } });
  field.value = cx.bound('value').get() || '';
  point();
  cx.after(() => { field.focus(); field.setSelectionRange(field.value.length, field.value.length); });
  return el('div', { class: 'wb-pal', role: 'group', 'aria-label': cx.word('name') },
    el('div', { class: 'wb-pal-bar' }, mode ? el('span', { class: 'wb-pal-mode', title: cx.word('mode') }, mode) : null, field), list);
}
