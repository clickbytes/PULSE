/* One icon in the colour of a tone. */

export default function Icon(cx) {
  const { class: cls, style } = cx.paint(cx.text('tone')), icon = cx.icon(cx.text('name'), cls);
  if (style) icon.setAttribute('style', style);
  return icon;
}
