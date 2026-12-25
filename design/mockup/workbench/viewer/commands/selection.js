/* What the person points at. A value that is not known leaves the old one in place. */

export function select({ selection }, values) {
  for (const [name, value] of Object.entries(values)) if (value !== null && value !== undefined) selection[name] = value;
}
export function peek({ selection }, { id }) { selection.peek = id; }
export function hover({ selection }, { id }) { selection.hover = id; }
/** the quick look and the card belong to the page they lie on, so they go when another page comes to the front */
export function uncover({ selection }) { selection.peek = selection.hover = null; }
/** the quick look and the search know the selected thing themselves, so a key needs no arguments */
export function openSelected({ selection, run }) { run('open', { doc: selection.id }); }
export function peekSelected({ selection, content, run }) {
  if (content.project.objects[selection.id]) run('peek', { id: selection.id });
  else run('toast', { text: content.app.messages.noCard });
}
export function findSelected({ selection, run }) { run('show', { panel: 'search', view: { query: selection.id } }); }
export function fixSelected({ selection, run }) { run('offerFixes', { problem: selection.problem }); }
export function offerFixes({ selection }, { problem }) { selection.fixes = problem; }
