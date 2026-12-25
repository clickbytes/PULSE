/* Steering the work of the AI. The mockup runs no AI: each stage of its work is an example in content/project/followups.json. */

export function steer({ project, run }, { text, reason }) {
  Object.assign(project, { note: text, reason, deferredReason: '' });
  run('showStage', { stage: 'noted' });
}

export function deferReview({ project, run }, { reason }) {
  const text = reason.trim();
  if (project.followup !== 'measured' || !text) return;
  project.deferredReason = text;
  run('showStage', { stage: 'deferred' });
}

export function showStage({ project }, { stage }) { project.followup = stage; }
