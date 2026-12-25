/* Places of the window and the panels in them. framework.json says which panel lives where. */

export function show({ app, content, ask }, { panel, view }) {
  const { place, component } = content.app.framework.panels[panel];
  Object.assign(app.places[place], { panel, open: true });
  if (view) ask(component, {}, view);
}
export function togglePlace({ app }, { place }) { app.places[place].open = !app.places[place].open; }
export function enlarge({ app }, { place }) { app.places[place].large = !app.places[place].large; }
export function resetLayout({ app, lab, run }) {
  app.places.right.open = true;
  app.places.bottom.large = false;
  app.dialog = null;
  lab.split = false;
  lab.group = 0;
  run('show', { panel: 'explorer' });
  run('show', { panel: 'problems' });
}
export function showParts({ app }) { app.parts = !app.parts; }
