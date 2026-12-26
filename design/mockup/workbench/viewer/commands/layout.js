/* Places of the window and the panels in them. framework.json says which panel lives where. */

/** below this width there is room for one side panel only */
export const narrow = () => globalThis.innerWidth < 1200;
function openPlace(app, place) {
  app.places[place].open = true;
  if (place === 'left' && narrow()) app.places.right.open = false;
}

export function show({ app, content, ask }, { panel, view }) {
  const { place, component } = content.app.framework.panels[panel];
  app.places[place].panel = panel;
  openPlace(app, place);
  if (view) ask(component, {}, view);
}
export function togglePlace({ app }, { place }) {
  const covered = place === 'left' && narrow() && app.places.right.open;
  if (app.places[place].open && !covered) app.places[place].open = false;
  else openPlace(app, place);
}
export function enlarge({ app }, { place }) { app.places[place].large = !app.places[place].large; }
export function resetLayout({ app, lab, run }) {
  app.places.right.open = false;
  Object.assign(app.places.bottom, { panel: 'problems', open: false, large: false });
  app.dialog = null;
  lab.split = false;
  lab.group = 0;
  run('show', { panel: 'explorer' });
}
export function showParts({ app }) { app.parts = !app.parts; }
