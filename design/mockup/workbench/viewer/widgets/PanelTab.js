/* One tab of the bottom panel, with a number. */

import { classes, el } from '../core/dom.js';

export default function PanelTab(cx) {
  const label = cx.text('label'), badge = cx.slot('badge');
  // what the number says about the list is said by the whole tab, before what a click does
  const about = badge.map((b) => b.title).filter(Boolean).join(' · ');
  badge.forEach((b) => { b.removeAttribute('title'); b.removeAttribute('aria-label'); });
  return cx.clickable(el('button', { type: 'button', role: 'tab', title: [about, cx.text('hint')].filter(Boolean).join(' · ') || label, class: classes('panel-tab', cx.flag('active') && 'on') },
    el('span', { class: 'panel-tab-name clip' }, label), badge));
}
