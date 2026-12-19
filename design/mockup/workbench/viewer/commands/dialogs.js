/* Boxes on top of the window. */

export function dialog({ app, ask }, { id, args, view }) {
  app.dialog = { id, args: args || {} };
  ask('dialogs.' + id, {}, view, true);
}
export function hide({ app }) { app.dialog = null; }
/** Esc: closes whatever lies on top */
export function dismiss({ app, selection }) {
  app.dialog = null;
  Object.assign(selection, { peek: null, hover: null, fixes: null });
}
