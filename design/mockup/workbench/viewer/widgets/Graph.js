/* Things and the links between them. A thing or a link can be picked; the drawing can be moved and made larger. */

import { el, escape, svg } from '../core/dom.js';

const CENTER = [400, 225], SMALLEST = 0.5, LARGEST = 3, WHEEL = 1.1;
const ARROW = (color) => '<defs><marker id="arr" markerWidth="7" markerHeight="7" refX="6" refY="3" orient="auto"><path d="M0 0L6 3L0 6Z" fill="' + color + '"/></marker></defs>';
const within = (z) => Math.max(SMALLEST, Math.min(LARGEST, z));

function edgeMarkup(cx, e, i, ends, chosen) {
  const [x, y] = ends[e.a], [u, v] = ends[e.b], d = Math.hypot(u - x, v - y), cos = (u - x) / d, sin = (v - y) / d;
  // the word of an upright link stands next to it, not on it
  const aside = Math.abs(cos) < 0.15, mx = (x + u) / 2 + (aside ? 43 : 0) + (e.labelDx || 0), my = (y + v) / 2 + (aside ? 12 : 0) + (e.labelDy || 0);
  const color = cx.color(chosen ? 'edge-selected' : e.t === 'supports' || e.t === 'challenges' ? 'edge-' + e.t : 'edge');
  const line = 'M' + (x + cos * 31) + ' ' + (y + sin * 31) + ' L' + (u - cos * 34) + ' ' + (v - sin * 34);
  return '<g role="button" tabindex="0" data-edge="' + i + '"><title>' + escape(e.a + ' → ' + e.b + ' · ' + e.t) + '</title><path d="' + line + '" stroke="transparent" stroke-width="16"/><path d="' + line + '" stroke="' + color + '" stroke-width="' + (chosen ? 2.8 : 1.55) + '" marker-end="url(#arr)" ' + (e.t === 'challenges' ? 'stroke-dasharray="6 4"' : '') + '/><rect x="' + (mx - e.t.length * 3.6 - 6) + '" y="' + (my - 11) + '" width="' + (e.t.length * 7.2 + 12) + '" height="22" rx="5" fill="' + cx.color('edge-label-bg') + '"/><text x="' + mx + '" y="' + (my + 4) + '" text-anchor="middle" fill="' + color + '" font-size="12">' + escape(e.t) + '</text></g>';
}
function nodeMarkup(cx, n, look, chosen) {
  const { title, icon, color, captioned } = look;
  return '<g role="button" tabindex="0" transform="translate(' + n.x + ' ' + n.y + ')" data-pick="' + escape(n.id) + '"><title>' + escape(title) + ' · ' + cx.word('inspect') + '</title><circle r="' + (chosen ? 43 : 32) + '" fill="' + color + '" opacity="' + (chosen ? 0.12 : 0.045) + '"/><circle class="halo" r="' + (chosen ? 34 : 27) + '" fill="' + cx.color('graph-node') + '" stroke="' + color + '" stroke-width="' + (chosen ? 2 : 1.3) + '"/><circle r="24" fill="' + color + '" opacity=".13"/><svg x="-13" y="-13" width="26" height="26" viewBox="0 0 24 24" fill="none" stroke="' + color + '" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"><path d="' + cx.iconPath(icon) + '"/></svg><g stroke="' + cx.color('graph-stroke') + '" stroke-width="5" paint-order="stroke" text-anchor="middle"><text y="54" font-size="15" font-weight="650" fill="' + color + '">' + escape(n.id) + '</text>' + (captioned ? '<text y="72" font-size="13" fill="' + cx.color('graph-title') + '">' + escape(title.length > 30 ? title.slice(0, 29) + '…' : title) + '</text>' : '') + '</g></g>';
}
export default function Graph(cx) {
  const graph = cx.value('graph'), records = cx.value('records') || {}, focus = cx.value('focus'), edge = cx.value('edge'), alone = cx.flag('isolated');
  const zoom = cx.bound('zoom'), dx = cx.bound('panX'), dy = cx.bound('panY');
  const ends = Object.fromEntries(graph.nodes.map((n) => [n.id, [n.x, n.y]]));
  const near = new Set([focus, ...graph.edges.filter((e) => e.a === focus || e.b === focus).flatMap((e) => [e.a, e.b])]);
  const look = (n) => {
    const r = records[n.id] || {}, kind = r.kind || n.kind || '';
    return { title: r.title || n.title || '', icon: r.icon || 'cube', color: cx.color(r.color) || cx.color(kind) || cx.color('kind-project'), captioned: kind !== 'Project' };
  };
  const scene = [ARROW(cx.color('edge-arrow')),
    ...graph.edges.map((e, i) => (alone && e.a !== focus && e.b !== focus ? '' : edgeMarkup(cx, e, i, ends, i === edge))),
    ...graph.nodes.map((n) => (alone && !near.has(n.id) ? '' : nodeMarkup(cx, n, look(n), n.id === focus && edge < 0)))].join('');
  const net = svg({ id: 'network', 'aria-label': cx.word('name'), viewBox: '0 0 800 455' }, '<g id="scene">' + scene + '</g>');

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
  return el('div', { class: 'mesh' }, net, el('div', { class: 'zoom' }, button('−', () => zoomTo(within(zoom.get() * 0.8))),
    button(cx.word('fit'), () => { dx.set(0); dy.set(0); zoomTo(1); }), button('+', () => zoomTo(within(zoom.get() * 1.25)))));
}
