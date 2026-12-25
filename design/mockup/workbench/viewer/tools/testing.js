/* Hooks for headless tests: #clicks=sel;sel|N clicks elements in order (N says which match), #keys=Alt+S;F1
   presses keys; afterwards the state of the window stands in the data attributes of the body. */

export function pressTestInputs({ asked, snapshot }) {
  for (const step of (asked.get('clicks') || '').split(';').filter(Boolean)) {
    const [selector, which] = step.split('|');
    const target = document.querySelectorAll(selector)[Number(which || 0)];
    if (!target) throw new Error('clicks: nothing matches ' + step);
    target.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
  }
  for (const spec of (asked.get('keys') || '').replace(/ /g, '+').split(';').filter(Boolean)) {
    const parts = spec.split('+').map((x) => x.trim());
    const key = parts.pop(), held = parts.map((x) => x.toLowerCase());
    document.dispatchEvent(new KeyboardEvent('keydown', { key: key.length === 1 ? key.toLowerCase() : key, ctrlKey: held.includes('ctrl'),
      altKey: held.includes('alt'), shiftKey: held.includes('shift'), bubbles: true, cancelable: true }));
  }
  Object.assign(document.body.dataset, snapshot());
}
