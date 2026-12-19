/* Colours, icons and signs by name. Nothing else in the viewer holds a colour or a drawing. */

import { classes, svg } from './dom.js';

export function createTheme({ tokens, icons }) {
  const { colors, tones, kinds } = tokens;

  /** a colour by its name, by a tone or by the kind of a thing; null when there is none. Its value is in the style sheet. */
  function color(name) {
    const known = colors[name] ? name : tones[name] || kinds[name];
    return known ? 'var(--' + known + ')' : null;
  }
  const draw = (name, cls, markup) => {
    if (markup === undefined) throw new Error('no drawing ' + name);
    return svg({ class: classes('glyph', cls), viewBox: '0 0 24 24', 'aria-hidden': 'true' }, markup);
  };
  const line = (name) => (icons.icons[name] ? '<path d="' + icons.icons[name].path + '"/>' : undefined);
  return {
    color,
    icon: (name, cls) => draw(name, cls, line(name)),
    iconPath: (name) => icons.icons[name].path,
    sign: (name, cls) => draw(name, cls, icons.signs[name]),
    hasSign: (name) => name in icons.signs,
    mark: (name) => tokens.marks[name],
    origin: (name) => tokens.origins[name] || tokens.origins.static,
    origins: tokens.origins,
  };
}
