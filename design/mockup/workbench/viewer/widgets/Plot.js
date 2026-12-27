/* Lines and points over one axis, with the limit and the chosen point. */

import { el, escape, svg } from '../core/dom.js';

// the drawing is made in the pixels of the screen, for the width it gets: it grows, its letters do not
const HEIGHT = 336, TOP = 16, BOTTOM = 266, STEPS = 5, WORDS_APART = 212;
// room of a digit in the letters of the axis and the gap after the numbers of the left one; what is clicked at a
// point is at least 24 wide and high (control.target), larger than the dot that is drawn
const DIGIT = 7, AFTER = 8, HIT = 24, FIRST_WIDTH = 712, DENSE = 80;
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
  const ink = (name) => cx.color(name);
  const drawing = svg({ class: 'plot', height: HEIGHT, fill: ink('text_3') }, ''), frame = el('div', null, drawing);

  function draw(width) {
    const marks = ticks(low, high), LEFT = Math.max(...marks.map((y) => String(short(y)).length)) * DIGIT + AFTER;
    const X = (x) => LEFT + HIT / 2 + (width - LEFT - HIT) * (x - left) / (right - left || 1), Y = (y) => TOP + (BOTTOM - TOP) * (high - y) / (high - low);
    const under = (x) => Math.min(X(x), width - String(short(x)).length * DIGIT / 2);
    const grid = [
      ...marks.map((y) => '<path d="M' + LEFT + ' ' + Y(y) + 'H' + width + '" stroke="' + ink('line') + '"/><text x="0" y="' + (Y(y) + 4) + '">' + short(y) + '</text>'),
      ...ticks(left, right).map((x) => '<text x="' + under(x) + '" y="' + (BOTTOM + 22) + '" text-anchor="middle">' + short(x) + '</text>'),
    ];
    const limits = limit ? [-limit, limit].map((y) => '<path d="M' + LEFT + ' ' + Y(y) + 'H' + width + '" stroke="' + ink('amber') + '" stroke-dasharray="5 4"/><text fill="' + ink('amber') + '" x="' + width + '" y="' + (Y(y) - 6) + '" text-anchor="end">' + y + '%</text>') : [];
    const marker = Number.isFinite(xs[at]) ? ['<path d="M' + X(xs[at]) + ' ' + (TOP - 2) + 'V' + (BOTTOM + 1) + '" stroke="' + ink('blue') + '" stroke-dasharray="4 4"/>'] : [];
    const apart = Math.min(WORDS_APART, width / series.length);
    const lines = series.flatMap((s, k) => {
      const points = s.values.map((v, i) => [X(xs[i]), Y(v)]).filter((p) => Number.isFinite(p[1]));
      // the first series has full dots; the others have rings and a dashed line, so colour is not the only difference
      const ring = k > 0;
      return ['<polyline points="' + points.map(([x, y]) => x + ',' + y).join(' ') + '" fill="none" stroke="' + s.color + '" stroke-width="2.3" opacity=".92"' + (ring ? ' stroke-dasharray="7 5"' : '') + '/>',
        '<text x="' + k * apart + '" y="' + (BOTTOM + 52) + '" fill="' + s.color + '">' + (ring ? '○ ' : '● ') + escape(s.name.slice(0, 24)) + '</text>'];
    });
    // one field to click for each place on the axis, around the dots of all series there; it is wider and higher
    // than a dot, and as wide as the room allows where the places stand closer than that
    const room = Math.min(HIT, ...xs.slice(1).map((x, i) => Math.abs(X(x) - X(xs[i]))).filter((d) => d > 0));
    const places = xs.map((x, i) => {
      const here = series.map((s, k) => ({ s, ring: k > 0, v: s.values[i] })).filter((p) => Number.isFinite(p.v));
      if (!here.length) return '';
      const dots = here.map(({ s, ring, v }) => {
        const over = limit && Math.abs(v) > limit;
        return '<circle cx="' + X(x) + '" cy="' + Y(v) + '" r="' + (i === at ? 7 : rows.length > DENSE ? 2.5 : ring ? 7 : 4.7) + '" fill="' + (ring ? 'transparent' : over ? ink('rose') : s.color) + '" stroke="' + (ring ? (over ? ink('rose') : s.color) : i === at ? ink('text') : ink('chrome')) + '" stroke-width="1.5"/>';
      });
      const ys = here.map((p) => Y(p.v)), top = Math.min(...ys) - HIT / 2;
      const field = '<rect x="' + (X(x) - room / 2) + '" y="' + top + '" width="' + room + '" height="' + (Math.max(...ys) + HIT / 2 - top) + '" fill="transparent"/>';
      return '<g data-pt="' + i + '"><title>' + here.map(({ s, v }) => escape(s.name) + ' · ' + x + ' → ' + short(v)).join('; ') + '</title>' + dots.join('') + field + '</g>';
    });
    drawing.setAttribute('viewBox', '0 0 ' + width + ' ' + HEIGHT);
    drawing.innerHTML = [...grid, ...limits, ...marker, ...lines, ...places].join('');
    drawing.querySelectorAll('[data-pt]').forEach((p) => p.addEventListener('click', () => { const i = Number(p.getAttribute('data-pt')); cx.fire('point', { i, row: rows[i] }); }));
  }
  let drawn = 0;
  /** draws again when the room for the drawing is another: its box without its own border and padding */
  function fit() {
    if (!frame.clientWidth) return;
    const s = getComputedStyle(drawing), own = ['borderLeftWidth', 'borderRightWidth', 'paddingLeft', 'paddingRight'].reduce((sum, side) => sum + parseFloat(s[side]), 0);
    const width = Math.round(frame.clientWidth - own);
    if (width !== drawn) draw((drawn = width));
  }
  draw(FIRST_WIDTH);
  cx.after(() => { fit(); new ResizeObserver(fit).observe(frame); });
  return frame;
}
