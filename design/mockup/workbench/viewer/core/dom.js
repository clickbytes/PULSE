/* Small helpers that make elements. The only file that knows how an element is made. */

const SVG = 'http://www.w3.org/2000/svg';

export function el(tag, attrs, ...kids) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v === null || v === undefined || v === false) continue;
    if (k === 'class') e.className = v;
    else if (k === 'style') e.style.cssText = v;
    else if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
    else e.setAttribute(k, v === true ? '' : v);
  }
  return put(e, kids);
}
export function put(e, ...kids) {
  for (const k of kids.flat(Infinity)) {
    if (k === null || k === undefined || k === false) continue;
    e.append(k.nodeType ? k : String(k));
  }
  return e;
}
/** an svg element from its markup */
export function svg(attrs, markup) {
  const s = document.createElementNS(SVG, 'svg');
  for (const [k, v] of Object.entries(attrs)) if (v !== null && v !== undefined) s.setAttribute(k, v);
  s.innerHTML = markup;
  return s;
}
export const escape = (v) => String(v).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
export const classes = (...names) => names.filter(Boolean).join(' ');
