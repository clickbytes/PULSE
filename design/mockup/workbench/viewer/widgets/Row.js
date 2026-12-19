/* Things next to each other. The look "inline" lets them flow as one paragraph. */

import { classes, el } from '../core/dom.js';

const LOOKS = { tools: 'tools', line: 'xrow', strip: 'stripx', head: 'xhead', marks: 'wb-marks', tag: 'wb-tag', context: 'wb-ctx' };

export default function Row(cx) {
  const look = cx.raw('style');
  if (look === 'inline') return el('div', { class: 'wb-inline' }, cx.children().flatMap((e, i) => (i ? [' ', e] : [e])));
  const style = [cx.has('align') && 'align-items:' + cx.raw('align'), cx.has('gap') && 'gap:' + cx.raw('gap') + 'px', cx.raw('wrap') && 'flex-wrap:wrap'].filter(Boolean).join(';');
  return el('div', { class: classes('flex', LOOKS[look]), style: style || null }, cx.children());
}
