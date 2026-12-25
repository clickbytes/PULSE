/* One icon in the colour of a tone. */

export default function Icon(cx) {
  const color = cx.color(cx.text('tone')), icon = cx.icon(cx.text('name'));
  if (color) icon.style.color = color;
  return icon;
}
