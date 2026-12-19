/* Colours, icons and signs by name. Nothing else in the viewer holds a colour or a drawing. */

import { svg } from './dom.js';

export function createTheme({ tokens, icons }) {
  const { colors, tones, kinds, classes } = tokens;

  /** a colour by its name, by a tone or by the kind of a thing; null when there is none */
  function color(name) {
    if (name === null || name === undefined || name === '') return null;
    name = String(name);
    if (colors[name]) return colors[name].value;
    const other = tones[name] || kinds[name];
    return other && other !== name ? color(other) : null;
  }
  /** class or style that gives a text the colour of a tone */
  function paint(tone) {
    if (!tone) return {};
    if (classes.includes(tone)) return { class: tone };
    const c = color(tone);
    return c ? { style: 'color:' + c } : {};
  }
  const draw = (name, cls, markup) => {
    if (markup === undefined) throw new Error('no drawing ' + name);
    return svg({ class: 'i ' + (cls || ''), viewBox: '0 0 24 24', 'aria-hidden': 'true' }, markup);
  };
  const line = (name) => (icons.icons[name] ? '<path d="' + icons.icons[name].path + '"/>' : undefined);
  return {
    color, paint,
    icon: (name, cls) => draw(name, cls, line(name)),
    iconPath: (name) => icons.icons[name].path,
    sign: (name, cls) => draw(name, cls, icons.signs[name]),
    hasSign: (name) => name in icons.signs,
    mark: (name) => tokens.marks[name],
    origin: (name) => tokens.origins[name] || tokens.origins.static,
    origins: tokens.origins,
  };
}
