/* One tab of the bottom panel, with a number. */

import { classes, el } from '../core/dom.js';

export default function PanelTab(cx) {
  const label = cx.text('label');
  return cx.clickable(el('button', { type: 'button', role: 'tab', title: cx.text('hint') || label, class: classes('panel-tab', cx.flag('active') && 'on') },
    el('span', { class: 'panel-tab-name clip' }, label), cx.slot('badge')));
}
