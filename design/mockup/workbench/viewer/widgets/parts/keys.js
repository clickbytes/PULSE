/* The keys of a shortcut, each in its own box. */

import { el } from '../../core/dom.js';

export const keys = (text) => el('span', { class: 'wb-kbds' }, text.split('+').map((k) => el('kbd', null, k.trim())));
