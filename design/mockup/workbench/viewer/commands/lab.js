/* The lab as the person sees it: its tree, its folders and what they have already seen. */

export function fold({ lab }, { row }) { lab.tree.folded[row] = !lab.tree.folded[row]; }
/** opens the rows around a thing and, when a mode is named, switches the tree to it */
export function reveal({ lab }, { rows, mode }) {
  for (const row of rows || []) if (row) lab.tree.folded[row] = false;
  if (mode) lab.tree.mode = mode;
}
export function setFolders({ lab }, { to }) { lab.folders = to; }
export function markSeen({ lab, content, run }) {
  lab.seenAt = content.lab.changes.seenAt;
  run('toast', { text: content.app.messages.seen });
}
export function viewAsOf({ project }, { step }) { project.asOf = step; }
/** the example of a data file that was read again with new values */
export function useData({ project }, { version }) { project.data = version; }
