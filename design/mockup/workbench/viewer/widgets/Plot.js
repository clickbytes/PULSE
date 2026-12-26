/* Lines and points over one axis, with the limit and the chosen point. */

import { el, escape, svg } from '../core/dom.js';

// the inside of the drawing, in the units of its viewBox
const LEFT = 78, RIGHT = 703, TOP = 22, BOTTOM = 277, STEPS = 5, WORDS_APART = 212;
// the steps of an axis a person can read: 1, 2 or 5, and tens of them
const ROUND = [1, 2, 5, 10];
const LINES = ['blue', 'text_2', 'text_3'];
const CURVES = { exp: (x, a) => Math.exp(x * a) };
const short = (x) => Number(Number(x).toPrecision(4));

/** about `STEPS` round values between low and high */
function ticks(low, high) {
  const rough = (high - low) / STEPS || 1, ten = 10 ** Math.floor(Math.log10(rough));
  const step = ROUND.map((r) => r * ten).find((s) => s >= rough * 0.999), first = Math.ceil(low / step - 1e-9);
  return Array.from({ length: Math.floor(high / step + 1e-9) - first + 1 }, (_, i) => Number(((first + i) * step).toPrecision(10)));
}
/** the values of one series: a field of the rows, or a named curve with its slope */
function values(cx, s, rows, xs) {
  if (!s.curve) return rows.map((r, i) => (s.every && i % s.every ? NaN : Number(r[s.field])));
  const a = Number(cx.evaluate(s.a));
  return xs.map((x) => CURVES[s.curve](x, a));
}
export default function Plot(cx) {
  const rows = cx.value('rows') || [], xs = rows.map((r) => Number(r[cx.raw('x')])), limit = cx.number('limit'), at = cx.value('selected');
  // the first line has the first colour, whatever the others are
  const series = cx.raw('series').filter((s) => !s.when || cx.holds(s.when)).map((s, k) => ({ name: cx.fill(s.name), color: cx.color(LINES[k]), values: values(cx, s, rows, xs) }));
  const all = series.flatMap((s) => s.values).filter(Number.isFinite), left = Math.min(...xs), right = Math.max(...xs);
  let low = Math.min(...all, ...(limit ? [-limit * 1.2] : [])), high = Math.max(...all, ...(limit ? [limit * 1.2] : []));
  const room = (high - low || 1) * 0.12;
  low -= room;
  high += room;
  const X = (x) => LEFT + (RIGHT - LEFT) * (x - left) / (right - left || 1), Y = (y) => TOP + (BOTTOM - TOP) * (high - y) / (high - low);
  const ink = (name) => cx.color(name);

  const grid = [
    ...ticks(low, high).map((y) => '<path d="M78 ' + Y(y) + 'H703" stroke="' + ink('line') + '"/><text x="66" y="' + (Y(y) + 4) + '" text-anchor="end">' + short(y) + '</text>'),
    ...ticks(left, right).map((x) => '<text x="' + X(x) + '" y="300" text-anchor="middle">' + short(x) + '</text>'),
  ];
  const limits = limit ? [-limit, limit].map((y) => '<path d="M78 ' + Y(y) + 'H703" stroke="' + ink('amber') + '" stroke-dasharray="5 4"/><text fill="' + ink('amber') + '" x="655" y="' + (Y(y) - 6) + '">' + y + '%</text>') : [];
  const marker = Number.isFinite(xs[at]) ? ['<path d="M' + X(xs[at]) + ' 20V278" stroke="' + ink('blue') + '" stroke-dasharray="4 4"/>'] : [];
  const lines = series.flatMap((s, k) => {
    const points = s.values.map((v, i) => [X(xs[i]), Y(v), i, v]).filter((p) => Number.isFinite(p[1]));
    // the first series has full dots; the others have rings and a dashed line, so colour is not the only difference
    const ring = k > 0, over = (v) => limit && Math.abs(v) > limit;
    const dots = points.map(([x, y, i, v]) => '<circle cx="' + x + '" cy="' + y + '" r="' + (i === at ? 7 : rows.length > 80 ? 2.5 : ring ? 7 : 4.7) + '" fill="' + (ring ? 'transparent' : over(v) ? ink('rose') : s.color) + '" stroke="' + (ring ? (over(v) ? ink('rose') : s.color) : i === at ? ink('text') : ink('chrome')) + '" stroke-width="1.5" data-pt="' + i + '"><title>' + escape(s.name) + ' · ' + xs[i] + ' → ' + short(v) + '</title></circle>');
    return ['<polyline points="' + points.map(([x, y]) => x + ',' + y).join(' ') + '" fill="none" stroke="' + s.color + '" stroke-width="2.3" opacity=".92"' + (ring ? ' stroke-dasharray="7 5"' : '') + '/>', ...dots,
      '<text x="' + (80 + k * WORDS_APART) + '" y="330" fill="' + s.color + '">' + (ring ? '○ ' : '● ') + escape(s.name.slice(0, 24)) + '</text>'];
  });
  const drawing = svg({ class: 'plot', viewBox: '0 0 740 350', fill: ink('text_3'), 'font-size': '12' }, [...grid, ...limits, ...marker, ...lines].join(''));
  drawing.querySelectorAll('[data-pt]').forEach((p) => p.addEventListener('click', () => { const i = Number(p.getAttribute('data-pt')); cx.fire('point', { i, row: rows[i] }); }));
  return el('div', null, drawing);
}
