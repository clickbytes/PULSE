/* Things and the links between them. A thing or a link can be picked; the drawing can be moved and made larger. */

import { el, escape, svg } from '../core/dom.js';

// UNITS: the width of the drawing in its own units, never less than a pixel each; WORD: room of a letter of a
// word on a link; HIGH: what is clicked at that word, at least 24 high (control.target)
const UNITS = 820, WORD = 6, HIGH = 24;
const CENTER = [410, 200], SMALLEST = 0.5, LARGEST = 3, WHEEL = 1.1;
const ARROW = (color) => '<defs><marker id="arr" markerWidth="7" markerHeight="7" refX="6" refY="3" orient="auto"><path d="M0 0L6 3L0 6Z" fill="' + color + '"/></marker></defs>';
const SIDES = { for: 'green', against: 'rose' };
const within = (z) => Math.max(SMALLEST, Math.min(LARGEST, z));

/** a name in at most two lines of 19 characters; tools/test_mockup_graph.py does the same */
function wrap(title) {
  const lines = [];
  for (const word of title.split(' ')) {
    if (lines.length && lines.at(-1).length + 1 + word.length <= 19) lines[lines.length - 1] += ' ' + word;
    else lines.push(word);
  }
  return lines.length > 2 ? [lines[0], lines[1].slice(0, 18) + '…'] : lines;
}
function edgeMarkup(cx, e, i, ends, codes, chosen) {
  const [x, y] = ends[e.a], [u, v] = ends[e.b], d = Math.hypot(u - x, v - y), cos = (u - x) / d, sin = (v - y) / d;
  // the word stands on the visible part of the link, in its middle unless the content moves it
  const at = e.at ?? 0.5, mx = x + cos * 31 + (u - x - cos * 65) * at, my = y + sin * 31 + (v - y - sin * 65) * at;
  const color = cx.color(chosen ? 'text' : SIDES[e.side] || 'text_disabled');
  const line = 'M' + (x + cos * 31) + ' ' + (y + sin * 31) + ' L' + (u - cos * 34) + ' ' + (v - sin * 34);
  const named = escape(codes[e.a] + ' ' + e.t + ' ' + codes[e.b]);
  return '<g role="button" tabindex="0" data-edge="' + i + '" aria-label="' + named + '"><title>' + named + '</title><path d="' + line + '" stroke="transparent" stroke-width="16"/><path d="' + line + '" stroke="' + color + '" stroke-width="' + (chosen ? 2.8 : 1.55) + '" marker-end="url(#arr)" ' + (e.side === 'against' ? 'stroke-dasharray="6 4"' : '') + '/><rect x="' + (mx - e.t.length * WORD / 2 - 4) + '" y="' + (my - HIGH / 2) + '" width="' + (e.t.length * WORD + 8) + '" height="' + HIGH + '" fill="transparent"/><rect x="' + (mx - e.t.length * WORD / 2 - 4) + '" y="' + (my - 9) + '" width="' + (e.t.length * WORD + 8) + '" height="18" rx="4" fill="' + cx.color('chrome') + '"/><text class="word" x="' + mx + '" y="' + (my + 4) + '" text-anchor="middle" fill="' + color + '">' + escape(e.t) + '</text></g>';
}
function nodeMarkup(cx, n, look, chosen) {
  const { title, icon, color, captioned } = look;
  return '<g role="button" tabindex="0" transform="translate(' + n.x + ' ' + n.y + ')" data-pick="' + escape(n.id) + '" aria-pressed="' + chosen + '" aria-label="' + escape((n.label || n.id) + (captioned ? ', ' + (n.caption || title) : '')) + '"><title>' + escape(title) + ' · ' + cx.word('inspect') + '</title><circle r="' + (chosen ? 43 : 32) + '" fill="' + color + '" opacity="' + (chosen ? 0.12 : 0.045) + '"/><circle class="halo" r="' + (chosen ? 34 : 27) + '" fill="' + cx.color('raised') + '" stroke="' + color + '" stroke-width="' + (chosen ? 2 : 1.3) + '"/><circle r="24" fill="' + color + '" opacity=".13"/><svg x="-13" y="-13" width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="' + color + '" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="' + cx.iconPath(icon) + '"/></svg><g stroke="' + cx.color('chrome') + '" stroke-width="5" paint-order="stroke" text-anchor="middle"><text class="name strong" y="54" fill="' + color + '">' + escape(n.label || n.id) + '</text>' + (captioned ? wrap(n.caption || title).map((line, i) => '<text class="name" y="' + (72 + 15 * i) + '" fill="' + cx.color('text_2') + '">' + escape(line) + '</text>').join('') : '') + '</g></g>';
}
export default function Graph(cx) {
  const graph = cx.value('graph'), records = cx.value('records') || {}, focus = cx.value('focus'), edge = cx.value('edge'), alone = cx.flag('isolated');
  const zoom = cx.bound('zoom'), dx = cx.bound('panX'), dy = cx.bound('panY');
  const ends = Object.fromEntries(graph.nodes.map((n) => [n.id, [n.x, n.y]]));
  const near = new Set([focus, ...graph.edges.filter((e) => e.a === focus || e.b === focus).flatMap((e) => [e.a, e.b])]);
  const look = (n) => {
    const r = records[n.id] || {}, kind = r.kind || n.kind || '';
    return { title: r.title || n.title || '', icon: r.icon || 'cube', color: cx.color(r.color) || cx.color(kind) || cx.color('kind_project'), captioned: kind !== 'Project' };
  };
  // the order of the parts is the order of Tab: by where their top is, then from left to right
  const codes = Object.fromEntries(graph.nodes.map((n) => [n.id, n.label || n.id]));
  const top = (e) => { const [x, y] = ends[e.a], [u, v] = ends[e.b], sin = (v - y) / Math.hypot(u - x, v - y), at = e.at ?? 0.5;
    return Math.min(y + sin * 31, v - sin * 34, y + sin * 31 + (v - y - sin * 65) * at - 9); };
  const parts = [
    ...graph.edges.map((e, i) => (alone && e.a !== focus && e.b !== focus ? null : { x: Math.min(ends[e.a][0], ends[e.b][0]), y: top(e), draw: () => edgeMarkup(cx, e, i, ends, codes, i === edge) })),
    ...graph.nodes.map((n) => { const on = n.id === focus && edge < 0; return alone && !near.has(n.id) ? null : { x: n.x, y: n.y - (on ? 43 : 32), draw: () => nodeMarkup(cx, n, look(n), on) }; }),
  ].filter(Boolean).sort((p, q) => p.y - q.y || p.x - q.x);
  const scene = [ARROW(cx.color('text_3')), ...parts.map((p) => p.draw())].join('');
  const net = svg({ id: 'network', 'aria-label': cx.word('name'), viewBox: '0 0 ' + UNITS + ' 400' }, '<g id="scene">' + scene + '</g>');

  let fit = null;
  const fitted = () => zoom.get() === 1 && !dx.get() && !dy.get();
  const place = () => net.firstChild.setAttribute('transform', 'translate(' + CENTER.map((c, k) => c * (1 - zoom.get()) + (k ? dy : dx).get()).join(' ') + ') scale(' + zoom.get() + ')');
  const zoomTo = (z) => { zoom.set(z); cx.redraw(); };
  place();
  const PICKS = { 'data-pick': (id) => cx.fire('node', { id }), 'data-edge': (i) => cx.fire('edge', { i: Number(i) }) };
  for (const [name, pick] of Object.entries(PICKS)) net.querySelectorAll('[' + name + ']').forEach((g) => g.addEventListener('click', () => pick(g.getAttribute(name))));
  const picked = (ev) => ev.target.closest('[data-pick],[data-edge]');
  net.onkeydown = (ev) => { if ((ev.key === 'Enter' || ev.key === ' ') && picked(ev)) { ev.preventDefault(); picked(ev).dispatchEvent(new MouseEvent('click', { bubbles: true })); } };
  net.onwheel = (ev) => { ev.preventDefault(); zoomTo(within(zoom.get() * (ev.deltaY < 0 ? WHEEL : 1 / WHEEL))); };
  let from = null;
  net.onpointerdown = (ev) => { if (picked(ev)) return; from = [ev.clientX, ev.clientY, dx.get(), dy.get()]; net.setPointerCapture(ev.pointerId); };
  net.onpointermove = (ev) => { if (!from) return; const k = 1 / net.getScreenCTM().a; dx.set(from[2] + (ev.clientX - from[0]) * k); dy.set(from[3] + (ev.clientY - from[1]) * k); place(); fit.disabled = fitted(); };
  net.onpointerup = net.onpointercancel = () => { from = null; };

  const button = (label, act) => el('button', { type: 'button', onclick: act }, label);
  fit = button(cx.word('fit'), () => { dx.set(0); dy.set(0); zoomTo(1); });
  fit.disabled = fitted();
  const scroll = el('div', { class: 'graph-scroll' }, net);
  const box = el('div', { class: 'graph' }, scroll, el('div', { class: 'graph-zoom' }, button('−', () => zoomTo(within(zoom.get() * 0.8))), fit,
    button('+', () => zoomTo(within(zoom.get() * 1.25)))));
  // an edge of the box says that the drawing goes on to the right
  const more = () => box.classList.toggle('more', scroll.scrollLeft + scroll.clientWidth < scroll.scrollWidth - 1);
  // a drawing wider than its units grows, its letters do not: the sheet divides their size by this
  const fitLetters = () => { const wide = net.getBoundingClientRect().width; if (wide) net.style.setProperty('--drawn', wide / UNITS); more(); };
  scroll.onscroll = more;
  cx.after(fitLetters);
  new ResizeObserver(fitLetters).observe(scroll);
  return box;
}
