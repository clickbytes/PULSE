/* Things and the links between them. A thing or a link can be picked; the drawing can be moved and made larger. */

import { el, escape, svg } from '../core/dom.js';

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
function edgeMarkup(cx, e, i, ends, chosen) {
  const [x, y] = ends[e.a], [u, v] = ends[e.b], d = Math.hypot(u - x, v - y), cos = (u - x) / d, sin = (v - y) / d;
  // the word stands on the visible part of the link, in its middle unless the content moves it
  const at = e.at ?? 0.5, mx = x + cos * 31 + (u - x - cos * 65) * at, my = y + sin * 31 + (v - y - sin * 65) * at;
  const color = cx.color(chosen ? 'text' : SIDES[e.side] || 'text_disabled');
  const line = 'M' + (x + cos * 31) + ' ' + (y + sin * 31) + ' L' + (u - cos * 34) + ' ' + (v - sin * 34);
  return '<g role="button" tabindex="0" data-edge="' + i + '"><title>' + escape(e.a + ' → ' + e.b + ' · ' + e.t) + '</title><path d="' + line + '" stroke="transparent" stroke-width="16"/><path d="' + line + '" stroke="' + color + '" stroke-width="' + (chosen ? 2.8 : 1.55) + '" marker-end="url(#arr)" ' + (e.side === 'against' ? 'stroke-dasharray="6 4"' : '') + '/><rect x="' + (mx - e.t.length * 3 - 4) + '" y="' + (my - 9) + '" width="' + (e.t.length * 6 + 8) + '" height="18" rx="4" fill="' + cx.color('chrome') + '"/><text x="' + mx + '" y="' + (my + 4) + '" text-anchor="middle" fill="' + color + '" font-size="12">' + escape(e.t) + '</text></g>';
}
function nodeMarkup(cx, n, look, chosen) {
  const { title, icon, color, captioned } = look;
  return '<g role="button" tabindex="0" transform="translate(' + n.x + ' ' + n.y + ')" data-pick="' + escape(n.id) + '"><title>' + escape(title) + ' · ' + cx.word('inspect') + '</title><circle r="' + (chosen ? 43 : 32) + '" fill="' + color + '" opacity="' + (chosen ? 0.12 : 0.045) + '"/><circle class="halo" r="' + (chosen ? 34 : 27) + '" fill="' + cx.color('raised') + '" stroke="' + color + '" stroke-width="' + (chosen ? 2 : 1.3) + '"/><circle r="24" fill="' + color + '" opacity=".13"/><svg x="-13" y="-13" width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="' + color + '" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="' + cx.iconPath(icon) + '"/></svg><g stroke="' + cx.color('chrome') + '" stroke-width="5" paint-order="stroke" text-anchor="middle"><text y="54" font-size="15" font-weight="650" fill="' + color + '">' + escape(n.label || n.id) + '</text>' + (captioned ? wrap(n.caption || title).map((line, i) => '<text y="' + (72 + 15 * i) + '" font-size="13" fill="' + cx.color('text_2') + '">' + escape(line) + '</text>').join('') : '') + '</g></g>';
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
  const scene = [ARROW(cx.color('text_3')),
    ...graph.edges.map((e, i) => (alone && e.a !== focus && e.b !== focus ? '' : edgeMarkup(cx, e, i, ends, i === edge))),
    ...graph.nodes.map((n) => (alone && !near.has(n.id) ? '' : nodeMarkup(cx, n, look(n), n.id === focus && edge < 0)))].join('');
  const net = svg({ id: 'network', 'aria-label': cx.word('name'), viewBox: '0 0 820 400' }, '<g id="scene">' + scene + '</g>');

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
  net.onpointermove = (ev) => { if (!from) return; const k = 1 / net.getScreenCTM().a; dx.set(from[2] + (ev.clientX - from[0]) * k); dy.set(from[3] + (ev.clientY - from[1]) * k); place(); };
  net.onpointerup = net.onpointercancel = () => { from = null; };

  const button = (label, act) => el('button', { type: 'button', onclick: act }, label);
  return el('div', { class: 'graph' }, net, el('div', { class: 'graph-zoom' }, button('−', () => zoomTo(within(zoom.get() * 0.8))),
    button(cx.word('fit'), () => { dx.set(0); dy.set(0); zoomTo(1); }), button('+', () => zoomTo(within(zoom.get() * 1.25)))));
}
