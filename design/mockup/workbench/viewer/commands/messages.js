/* Short messages at the bottom of the window. */

const SHOWN_FOR = 3200;

export function toast({ app, later }, { text }) {
  app.toast = text;
  later(SHOWN_FOR, 'clearToast');
}
export function clearToast({ app }) { app.toast = null; }
/** something PULSE would do and the mockup only names */
export function simulate({ run, content }, { effect }) { run('toast', { text: content.app.messages.simulated + effect }); }
