/* The context of one widget: everything a widget may know or do, and nothing more.
   A widget never sees the shared state, the content, the other components or the page it stands on.
   In Rust this is `WidgetCx<'_>`, the one argument of every widget next to `&mut egui::Ui`. */

import { pressable } from './dom.js';

import { evaluate, fill, getIn, holds, MISSING, PathError, read } from './paths.js';
import { ownCell } from './actions.js';

export class WidgetCx {
  #node; #env; #frame; #ui;

  /** node: what the component wrote; env: what it may read; frame: what ancestors hand down; ui: the services */
  constructor(node, env, frame, ui) {
    this.#node = node;
    this.#env = env;
    this.#frame = frame;
    this.#ui = ui;
  }
  get #props() { return this.#node.props || {}; }
  #with(vars) { return vars ? { ...this.#env, scope: { ...this.#env.scope, ...vars } } : this.#env; }

  /* ---- reading the props ---- */
  has(prop) { return this.#props[prop] !== undefined; }
  /** the prop as written: numbers, lists of columns or options */
  raw(prop, otherwise) { return this.has(prop) ? this.#props[prop] : otherwise; }
  text(prop) { return this.has(prop) ? fill(this.#props[prop], this.#env) : ''; }
  number(prop) { return this.has(prop) ? Number(fill(this.#props[prop], this.#env)) : 0; }
  flag(prop) { return this.has(prop) && holds(this.#props[prop], this.#env); }
  /** the value a path prop points at, or null */
  value(prop) { return this.has(prop) ? read(this.#props[prop], this.#env) : null; }
  /** a prop bound to the component's own state, for widgets that change it; in Rust `&mut T` */
  bound(prop) { return ownCell(this.#props[prop], this.#env); }
  /** the person changed a value: an own one changes at once, for any other the component runs a command */
  change(prop, value) {
    if (this.raw(prop).startsWith('$')) this.bound(prop).set(value);
    this.fire('change', { value });
  }
  /** texts, conditions and arguments nested in a list prop, with extra variables such as the row */
  fill(text, vars) { return fill(text, this.#with(vars)); }
  holds(cond, vars) { return holds(cond, this.#with(vars)); }
  evaluate(arg, vars) { return evaluate(arg, this.#with(vars)); }
  get id() { return this.#node.id ? this.#env.id + '.' + this.#node.id : ''; }

  /* ---- drawing what is inside ---- */
  children(given) { return this.#draw(this.#node.children, given); }
  hasSlot(name) { return !!(this.#node.slots || {})[name]; }
  slot(name, given) { return this.#draw((this.#node.slots || {})[name], given); }
  #draw(nodes, given) { return this.#ui.nodes(nodes, this.#env, given ? { ...this.#frame, given: { ...this.#frame.given, ...given } } : this.#frame); }
  /** what a widget around this one handed down, such as "you are inside a tree" */
  given(name) { return this.#frame.given[name]; }

  /* ---- telling what happened ---- */
  hears(event) { return !!(this.#node.on || {})[event]; }
  /** whether the event would do anything now */
  can(event) { return this.hears(event) && this.#ui.actions.applies(this.#node.on[event], this.#env); }
  fire(event, args) { this.#ui.actions.run((this.#node.on || {})[event], args ? this.#with({ event: args }) : this.#env); }
  /** makes an element answer clicks with the events click and dblclick */
  clickable(e) {
    if (this.hears('click')) e.addEventListener('click', (ev) => { ev.preventDefault(); ev.stopPropagation(); this.fire('click'); });
    if (this.hears('click')) pressable(e);
    if (this.hears('dblclick')) e.addEventListener('dblclick', (ev) => { ev.preventDefault(); this.fire('dblclick'); });
    if (this.hears('click') || this.hears('dblclick')) e.style.cursor = 'pointer';
    return e;
  }

  /* ---- its own memory and the next frame ---- */
  memory(name, initial) { return this.#ui.store.cell((this.id || this.#frame.place) + '/' + name, initial); }
  redraw() { this.#ui.redraw(); }
  /** runs when the elements are on the page */
  after(f) { this.#ui.after(f); }
  modal(dialog) { this.#ui.modal(dialog); return dialog; }
  /** a card that opens next to the element; `now` opens it at once */
  popup(anchor, make, now) {
    this.#ui.popups.attach(anchor, make);
    if (now) this.after(() => this.#ui.popups.open(anchor, make));
  }
  closePopup() { return this.#ui.popups.close(); }

  /* ---- looks and words, always by name ---- */
  color(name) { return this.#ui.theme.color(name); }
  icon(name, cls) { return this.#ui.theme.icon(name, cls); }
  iconPath(name) { return this.#ui.theme.iconPath(name); }
  sign(name, cls) { return this.#ui.theme.sign(name, cls); }
  hasSign(name) { return this.#ui.theme.hasSign(name); }
  mark(name) {
    const m = this.#ui.theme.mark(name);
    if (!m) throw new PathError('unknown mark ' + name);
    return m;
  }
  origin(name) { return this.#ui.theme.origin(name); }
  /** a word of this widget or of one it draws, such as word('OriginBadge.recorded') */
  word(key) {
    const [widget, name] = key.includes('.') ? key.split('.') : [this.#node.type, key];
    const w = getIn(getIn(this.#ui.words, widget), name);
    if (w === MISSING) throw new PathError('no word ' + key + ' for the widget ' + widget);
    return w;
  }
  hasWord(key) { return getIn(getIn(this.#ui.words, this.#node.type), key) !== MISSING; }
}
