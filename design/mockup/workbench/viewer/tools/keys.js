/* Keys of the window. mockup.json says which key runs which commands. */

export function matches(spec, ev) {
  const parts = spec.split('+').map((s) => s.trim().toLowerCase());
  const key = parts.pop();
  return parts.includes('ctrl') === (ev.ctrlKey || ev.metaKey) && parts.includes('alt') === ev.altKey
    && parts.includes('shift') === ev.shiftKey && ev.key.toLowerCase() === key;
}
/** listen(ev) gets the key first and may take it; then the keys of the manifest */
export function bindKeys({ keys, run, dialogOpen, listen }) {
  document.addEventListener('keydown', (ev) => {
    if (listen(ev)) { ev.preventDefault(); return; }
    const hit = keys.find((k) => matches(k.key, ev));
    if (!hit || (dialogOpen() && hit.key !== 'Escape')) return;
    ev.preventDefault();
    run(hit.do);
  });
}
