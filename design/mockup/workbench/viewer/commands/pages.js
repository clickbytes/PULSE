/* Open pages: which documents are open, in which of the two groups, and which is in front. */

const focused = (lab) => lab.groups[lab.split ? lab.group : 0];

export function open({ lab, app, content, components, run, ask }, { doc, select, view, fresh }) {
  const id = content.lab.aliases[doc] || doc;
  const info = content.lab.documents[id];
  if (!info) { run('toast', { text: content.app.messages.noPage }); return; }
  const group = focused(lab);
  if (!group.docs.includes(id)) group.docs.push(id);
  group.doc = id;
  app.dialog = null;
  run('uncover');
  if (select) run('select', select);
  if (view) ask(content.app.framework.pages[info.page].component, { doc: id }, view, fresh);
}
/** a target of the content: which rows of the tree open, which page, what is selected there */
export function go({ run }, { to }) {
  if (to.rows || to.mode) run('reveal', { rows: to.rows, mode: to.mode });
  if (to.doc) run('open', { doc: to.doc, select: to.select, view: to.view });
  else if (to.select) run('select', to.select);
}
export function close({ lab, content }, { doc }) {
  if ((content.lab.documents[doc] || {}).pinned) return;
  const near = lab.groups[lab.group], group = [near, ...lab.groups].find((g) => g.docs.includes(doc));
  if (!group) return;
  const at = group.docs.indexOf(doc);
  group.docs.splice(at, 1);
  if (group.doc === doc) group.doc = group.docs[at - 1] || group.docs[0] || null;
}
/** gives the keyboard to a group and, when a document is named, brings it to the front there */
export function activate({ lab, run }, { group, doc, select }) {
  lab.group = group;
  if (doc && doc !== lab.groups[group].doc) { lab.groups[group].doc = doc; run('uncover'); }
  if (select) run('select', select);
}
export function split({ lab, run }) {
  lab.split = !lab.split;
  if (!lab.split) lab.group = 0;
  else if (!lab.groups[1].doc) { lab.group = 1; run('open', { doc: lab.groups[0].doc }); }
}
