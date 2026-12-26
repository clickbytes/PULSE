/* A table of records. A column names the text of its cells and may colour them. */

import { el, pressable } from '../core/dom.js';

export default function Table(cx) {
  const as = cx.raw('as'), columns = cx.raw('columns');
  const rows = [cx.value('rows') || []].flatMap((v) => (Array.isArray(v) ? v : Object.entries(v).map(([key, value]) => ({ key, value }))));
  const cell = (c, vars) => {
    const color = c.tone && (!c.when || cx.holds(c.when, vars)) ? cx.color(cx.fill(c.tone, vars)) : null;
    return el('td', { style: [c.align && 'text-align:' + c.align, c.wrap && 'white-space:normal', color && 'color:' + color].filter(Boolean).join(';') || null }, cx.fill(c.text, vars));
  };
  const body = rows.map((row, i) => {
    const vars = { [as]: row, [as + '_i']: i };
    if (cx.has('where') && !cx.holds(cx.raw('where'), vars)) return null;
    const tr = el('tr', { class: cx.has('selected') && cx.holds(cx.raw('selected'), vars) ? 'on' : null }, columns.map((c) => cell(c, vars)));
    if (cx.hears('click')) { tr.style.cursor = 'pointer'; tr.addEventListener('click', () => cx.fire('click', { row, i })); pressable(tr); }
    return tr;
  });
  return el('div', { style: 'overflow:auto' + (cx.has('maxHeight') ? ';max-height:' + cx.raw('maxHeight') + 'px' : ''), 'data-scroll': cx.id || null },
    el('table', null, el('thead', null, el('tr', null, columns.map((c) => el('th', c.align ? { style: 'text-align:' + c.align } : null, cx.fill(c.title))))), el('tbody', null, body)));
}
