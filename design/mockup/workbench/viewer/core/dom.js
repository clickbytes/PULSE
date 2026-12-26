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
/* A record id (C-017, R-041) is never broken at its hyphen. The text stays as written, so copying and searching
   see the same characters; a string with an id becomes one element, so a flex row still has one item for it. */
const ID = /\b([A-Z]{1,4}-\d+)\b/;
const NOT_TEXT = /^(option|textarea|title|style|script)$/i;
function words(text) {
  if (!ID.test(text)) return text;
  const run = document.createElement('x-run');
  run.append(...text.split(ID).map((part, i) => {
    if (i % 2 === 0) return part;
    const id = document.createElement('x-id');
    id.textContent = part;
    return id;
  }));
  return run;
}
export function put(e, ...kids) {
  for (const k of kids.flat(Infinity)) {
    if (k === null || k === undefined || k === false) continue;
    e.append(k.nodeType ? k : NOT_TEXT.test(e.tagName) ? String(k) : words(String(k)));
  }
  return e;
}
/** what answers a click answers the keyboard too: a native control does by itself, anything else is taught */
export function pressable(e) {
  if (/^(button|a|input|select|textarea|summary)$/i.test(e.tagName)) return e;
  if (!e.hasAttribute('tabindex')) e.setAttribute('tabindex', '0');
  e.addEventListener('keydown', (ev) => {
    if (ev.target !== e || (ev.key !== 'Enter' && ev.key !== ' ')) return;
    ev.preventDefault();
    ev.stopPropagation();
    e.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
  });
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
