"""Checks the structured mockup: every part says what it needs, and needs nothing else.

    shape       every file has the form schema.json gives it
    components  a view reads only its props, its inputs, its loops and its own state; what it declares it uses
    widgets     a widget gets the props, slots and events of widgets.json
    commands    an action is a change of the own state, or a command with the arguments of commands.json
    words       a view holds no text for people: texts live in words/en.json
    content     a path of a view finds something in the content, and something reads every content file

The code of the viewer has its own rules in mockup_code.py, framework.json in mockup_registry.py.
"""
from __future__ import annotations

import re
from pathlib import Path

import mockup_bundle
import mockup_code
import mockup_styles
import mockup_registry
from mockup_language import MISSING, PathError, Report, check_filter, parse_path, parse_text, schema_validate
from mockup_registry import SHOWN, walk

LOCAL = {"set": ("state", "value"), "toggle": ("state",), "reset": ("state",), "run": ("commands",)}
FLOW = {"Switch": ("on",), "Repeat": ("over", "as", "where", "reverse", "limit"), "Use": ("component", "part", "args", "slot")}
PARTS = ("view", "tools", "badge")
OPERANDS = ("eq", "ne", "gt", "lt")
MOST = 300  # sample values kept for one name
UNKNOWN = None  # the samples of a value that only a running window knows

SHAPES = {
    "mockup.json": "manifest", "framework.json": "framework", "commands.json": "commands", "widgets.json": "widgets",
    "contexts": "context", "content": "content", "components": "component", "words": "words",
    "theme/tokens.json": "tokens", "theme/icons.json": "icons",
}


def letters(text: str) -> bool:
    return any(c.isalpha() for c in re.sub(r"\{[^{}]*\}", "", text))


def children(value) -> list:
    return list(value.values()) if isinstance(value, dict) else value if isinstance(value, list) else []


def pick(value, key):
    if isinstance(value, dict):
        return value.get(str(key), MISSING)
    if isinstance(value, list) and re.fullmatch(r"-?\d+", str(key)) and -len(value) <= int(key) < len(value):
        return value[int(key)]
    return MISSING


def listed(names) -> str:
    names = sorted(names)
    return ", ".join(names[:12]) + (" and more" if len(names) > 12 else "")


class Place:
    """Where the checker is: the component, the names it may read with sample values, and a label for messages."""

    def __init__(self, component: str, label: str, names: dict, own: dict, words: dict, given: dict | None = None, event: tuple | None = None) -> None:
        self.component, self.label, self.names, self.own, self.words, self.event = component, label, names, own, words, event
        self.given = names if given is None else given  # the props and inputs alone, without the loops

    def at(self, label: str) -> "Place":
        return Place(self.component, label, self.names, self.own, self.words, self.given, self.event)

    def plus(self, names: dict) -> "Place":
        return Place(self.component, self.label, {**self.names, **names}, self.own, self.words, self.given, self.event)

    def inside(self, part: str, args: dict) -> "Place":
        return Place(self.component, f"{self.component}.{part}", {**self.given, **args}, self.own, self.words, self.given)

    def during(self, name: str, gives: list) -> "Place":
        return Place(self.component, f"{self.label} on {name}", self.names, self.own, self.words, self.given, tuple(gives))


class Checker:
    def __init__(self, folder: Path, model: dict, rep: Report) -> None:
        self.folder, self.model, self.rep = folder, model, rep
        self.components, self.commands, self.content = model["components"], model["commands"], model["content"]
        self.contexts, self.words = model["contexts"], model["words"]["components"]
        self.widgets = mockup_bundle.read_json(folder / "widgets.json")["widgets"]
        self.framework = self.content["app"]["framework"]
        tokens, icons = model["theme"]["tokens"], model["theme"]["icons"]
        self.colors = {*tokens["colors"], *tokens["tones"], *tokens["kinds"]}
        self.named = {"icon": set(icons["icons"]), "color": self.colors, "mark": set(tokens["marks"]), "origin": set(tokens["origins"])}
        self.examples = self._examples()
        self.messages: set = set()
        self.done: set = set()             # components and parts already checked with such arguments
        self.found: dict = {}              # (place, path) -> whether it ever found a value
        self.read: set = set()             # content that an input reads, as context.root
        self.names_read: dict = {}         # component -> its props, inputs and $state that its view reads
        self.words_read: set = set()
        self.parts_used: set = set()
        self.widgets_used: set = set()
        self.commands_of: dict = {}        # component -> commands its view runs
        self.commands_run: set = set()

    def error(self, where: str, message: str) -> None:
        text = f"{where}: {message}"
        if text not in self.messages:
            self.messages.add(text)
            self.rep.error(text)

    def _examples(self) -> re.Pattern:
        """Names of things of the example project. A component that holds one works for the example only."""
        lab = self.content["lab"]
        names = {*lab["documents"], *lab["aliases"], *self.content["project"]["objects"], *lab["projects"]}
        names = {n for n in names if n.isupper() or not n.isalpha()}  # Help and Data are pages of the window itself
        return re.compile(r"(?<![\w-])(" + "|".join(sorted(map(re.escape, names), key=len, reverse=True)) + r")(?![\w-])")

    # --- paths: which values a path may have -----------------------------------------------------

    def samples(self, ast, place: Place, shared: bool = False):
        """Values the path may have; `shared` lets an input name a context. UNKNOWN when only a running window knows; [] when the content has none."""
        (kind, name), steps = ast
        for what, step in steps:
            if what == "index" and step[0] == "path":
                self.samples(step[1], place, shared)
        if kind == "state":
            if name not in place.own:
                raise PathError(f"${name} is not declared in the state of {place.component}")
            self.names_read.setdefault(place.component, set()).add("$" + name)
            return UNKNOWN
        if kind == "data":
            if not shared or name not in self.contexts:
                raise PathError(f"{name!r} is not @given and not $own; only an input names a context ({', '.join(self.contexts)})")
            return self._from_context(name, steps)
        if name == "w":
            return self._word(steps, place)
        if name == "event":
            if place.event is None:
                raise PathError("@event exists only in the actions of an event")
            if not steps or steps[0][1] not in place.event:
                raise PathError("the event gives " + (", ".join(f"@event.{e}" for e in place.event) or "nothing"))
            return UNKNOWN
        if name not in place.names:
            raise PathError(f"@{name} is not a prop, an input or a loop variable here")
        self.names_read.setdefault(place.component, set()).add(name)
        return self._follow(place.names[name], steps)

    @staticmethod
    def _follow(values, steps):
        for what, step in steps:
            if values is UNKNOWN:
                return UNKNOWN
            if what == "index" and step[0] == "path":
                values = [c for v in values for c in children(v)]
            else:
                values = [x for x in (pick(v, step if what == "key" else step[1]) for v in values) if x is not MISSING]
            values = values[:MOST]
        return values

    def _from_context(self, name: str, steps):
        if not steps or steps[0][0] != "key":
            raise PathError(f"say what of the context {name} is read, such as {name}.{next(iter(self.contexts[name]['state']))}")
        root = steps[0][1]
        if root in self.contexts[name]["state"]:
            return UNKNOWN
        if root not in self.content.get(name, {}):
            raise PathError(f"the context {name} has no {root!r}")
        self.read.add(f"{name}.{root}")
        return self._follow([self.content[name][root]], steps[1:])

    def _word(self, steps, place: Place):
        key = steps[0][1] if len(steps) == 1 else None
        if key not in place.words:
            raise PathError(f"words/en.json has no text {key!r} for {place.component}")
        self.words_read.add((place.component, key))
        self.text(place.words[key], place, plain=False)
        return UNKNOWN

    # --- values ----------------------------------------------------------------------------------

    def path(self, src, place: Place, optional: bool = False, shared: bool = False):
        """Checks a path and gives its samples. A path that never finds anything is an error in the end."""
        try:
            found = self.samples(parse_path(src), place, shared)
        except PathError as e:
            self.error(place.label, str(e))
            return UNKNOWN
        if not optional:
            key = (place.label, src)
            self.found[key] = self.found.get(key, False) or found is UNKNOWN or bool(found)
        return found

    def text(self, value, place: Place, plain: bool = True, names: set | None = None) -> None:
        """A text with {paths}. `plain` refuses letters; `names` are the only names allowed."""
        if not isinstance(value, str):
            self.error(place.label, f"expected a text, got {value!r}")
            return
        if plain and letters(value):
            self.error(place.label, f"the text {value!r} belongs in words/en.json")
        try:
            parts = parse_text(value)
        except PathError as e:
            self.error(place.label, str(e))
            return
        if names is not None and "{" not in value and value not in names:
            self.error(place.label, f"{value!r} is not one of {listed(names)}")
        for part in parts:
            if isinstance(part, str):
                continue
            _, _, filters, src = part
            for problem in filter(None, (check_filter(*f) for f in filters)):
                self.error(place.label, problem)
            found = self.path(src, place, optional=any(name == "maybe" for name, _ in filters))
            if names is not None and len(parts) == 1:
                for x in sorted({v for v in found or () if isinstance(v, str) and v} - names):
                    self.error(place.label, f"{{{src}}} may be {x!r}, which is not one of {listed(names)}")

    def condition(self, cond, place: Place) -> None:
        if isinstance(cond, bool):
            return
        if not isinstance(cond, dict) or not cond:
            self.error(place.label, f"bad condition {cond!r}")
            return
        for key, value in cond.items():
            if key in ("all", "any"):
                for part in value:
                    self.condition(part, place)
            elif key == "not":
                self.condition(value, place)
            elif key == "path":
                self.path(value, place)
            elif key in OPERANDS or key == "in":
                for x in value if key == "in" else [value]:
                    if isinstance(x, str) and x[:1] in ("$", "@"):
                        self.path(x, place)
            elif key != "truthy":
                self.error(place.label, f"a condition has no {key!r}")

    def argument(self, value, place: Place):
        """Any argument: a literal, a path, a text, a list or an object. Gives samples when they are known."""
        if isinstance(value, (list, dict)):
            for x in children(value):
                self.argument(x, place)
            return UNKNOWN
        if isinstance(value, str) and value[:1] in ("$", "@"):
            return self.path(value, place, optional=True)
        if isinstance(value, str) and "{" in value:
            self.text(value, place, plain=False)
            return UNKNOWN
        return [value]

    # --- widgets ---------------------------------------------------------------------------------

    def prop(self, kind: str, value, place: Place) -> None:
        kind = kind.rstrip("!")
        if kind == "text":
            self.text(value, place)
        elif kind in self.named:
            self.text(value, place, plain=False, names=self.named[kind])
        elif "|" in kind:
            self.text(value, place, plain=False, names=set(kind.split("|")))
        elif kind == "name":
            self.text(value, place, plain=False)
        elif kind == "cond":
            self.condition(value, place)
        elif kind == "flag":
            if not isinstance(value, bool):
                self.error(place.label, f"expected true or false, got {value!r}")
        elif kind == "number":
            if isinstance(value, str):
                self.text(value, place)
            elif isinstance(value, bool) or not isinstance(value, (int, float)):
                self.error(place.label, f"expected a number, got {value!r}")
        elif kind in ("path", "state"):
            if not isinstance(value, str) or value[:1] not in (("$",) if kind == "state" else ("$", "@")):
                self.error(place.label, f"expected a path to {'the own state, such as $name' if kind == 'state' else 'a value, such as @name'}, got {value!r}")
            else:
                self.path(value, place)
        elif kind in ("options", "columns", "series") and not (isinstance(value, list) and all(isinstance(x, dict) for x in value)):
            self.error(place.label, f"expected a list written in the view, got {value!r}")
        elif kind == "options":
            for option in value:
                self.text(option["label"], place)
        elif kind in ("columns", "series"):
            for item in value:
                self.listed_item(kind, item, place)
        elif kind != "list":
            self.error("widgets.json", f"unknown type {kind!r}")

    def listed_item(self, kind: str, item: dict, place: Place) -> None:
        """One column of a table or one line of a plot."""
        known = ("align", "wrap") if kind == "columns" else ("field", "curve", "every")
        for key, x in item.items():
            if key in (("title", "text") if kind == "columns" else ("name",)):
                self.text(x, place)
            elif key == "when":
                self.condition(x, place)
            elif key == "tone" and kind == "columns":
                self.text(x, place, plain=False, names=self.colors)
            elif key == "a" and kind == "series":
                self.argument(x, place)
            elif key not in known:
                self.error(place.label, f"one of the {kind} has {key!r}, which no widget reads")

    def widget(self, node: dict, place: Place) -> None:
        spec, kind, props = self.widgets.get(node["type"]), node["type"], node.get("props", {})
        if spec is None:
            self.error(place.label, f"widgets.json has no widget {kind!r}")
            return
        self.widgets_used.add(kind)
        inner = place
        if kind == "Table":  # the one widget that names a loop variable, for its columns
            inner = place.plus(self.loop(props.get("as", "row"), self.path(props.get("rows", "@"), place)))
        for name, wanted in spec["props"].items():
            if name in props:
                self.prop(wanted, props[name], inner)
            elif wanted.endswith("!"):
                self.error(place.label, f"{kind} needs {name}")
        for name in sorted(set(props) - set(spec["props"])):
            self.error(place.label, f"{kind} has no prop {name!r}")
        for slot, nodes in node.get("slots", {}).items():
            if slot not in spec.get("slots", []):
                self.error(place.label, f"{kind} has no slot {slot!r}")
            self.nodes(nodes, place)
        if node.get("children") and not spec.get("children"):
            self.error(place.label, f"{kind} holds no children")
        for event, actions in node.get("on", {}).items():
            if event not in spec.get("events", {}):
                self.error(place.label, f"{kind} has no event {event!r}")
            else:
                self.actions(actions, place.during(event, spec["events"][event]))

    # --- actions ---------------------------------------------------------------------------------

    def actions(self, actions: list, place: Place) -> None:
        for action in actions:
            name = action["do"]
            if "when" in action:
                self.condition(action["when"], place)
            if name in LOCAL:
                self.local(name, action, place)
            else:
                self.commands_of.setdefault(place.component, set()).add(name)
                self.command(action, place.label, place)

    def local(self, name: str, action: dict, place: Place) -> None:
        """A change of the own state, or the commands a row of the content holds."""
        for key in sorted(set(action) - {"do", "when", *LOCAL[name]}):
            self.error(place.label, f"{name} has no {key!r}")
        if name == "run":
            self.path(action["commands"], place)
        elif name == "reset":
            for key, value in action.get("state", {}).items():
                if key not in place.own:
                    self.error(place.label, f"${key} is not declared in the state of {place.component}")
                self.argument(value, place)
        elif not action["state"].startswith("$"):
            self.error(place.label, f"{name} changes the own state, such as $name; a shared context is changed by a command")
        else:
            self.path(action["state"], place)
            if name == "set":
                self.argument(action["value"], place)

    def command(self, action: dict, where: str, place: Place | None = None) -> None:
        """One command with its arguments: in a view (then `place` is known), a key, a shot or the content."""
        name, spec = action["do"], self.commands.get(action["do"])
        if spec is None:
            self.error(where, f"commands.json has no command {name!r}")
            return
        self.commands_run.add(name)
        given = {k: v for k, v in action.items() if k not in ("do", "when")}
        for key in sorted(set(given) - set(spec["args"])):
            self.error(where, f"the command {name} has no argument {key!r}")
        for key, kind in spec["args"].items():
            if key in given:
                self.command_argument(name, kind.rstrip("?"), given[key], given, where, place)
            elif not kind.endswith("?"):
                self.error(where, f"the command {name} needs {key}")

    def command_argument(self, name: str, kind: str, value, given: dict, where: str, place: Place | None) -> None:
        if place and kind == "words":
            self.text(value, place)
            return
        if place:
            self.argument(value, place)
        if isinstance(value, dict):
            if kind == "selection":
                self.selection(value, where)
            elif kind == "target":
                self.target(value, where)
            elif kind == "view":
                self.view_state(name, value, given, where)
        elif isinstance(value, str) and value and value[0] not in "$@{":
            if kind == "document":
                self.document(value, where)
            elif kind == "place" and value not in self.framework["places"]:
                self.error(where, f"there is no place {value!r}")
            elif kind == "panel" and self.framework["panels"].get(value, {}).get("state") not in SHOWN:
                self.error(where, f"framework.json shows no panel {value!r}")
            elif kind == "dialog" and f"dialogs.{value}" not in self.components:
                self.error(where, f"there is no dialog {value!r}")

    def document(self, name: str, where: str) -> None:
        if name not in self.content["lab"]["documents"] and name not in self.content["lab"]["aliases"]:
            self.error(where, f"content/lab/documents.json has no page {name!r}")

    def selection(self, values: dict, where: str) -> None:
        for key in sorted(set(values) - set(self.contexts["selection"]["state"])):
            self.error(where, f"the context selection has no {key!r}")

    def view_state(self, command: str, values: dict, given: dict, where: str) -> None:
        """`view` sets the own state of the panel, dialog or page that the command shows."""
        if command == "show":
            component = self.framework["panels"].get(given.get("panel"), {}).get("component")
        elif command == "dialog":
            component = f"dialogs.{given.get('id')}"
        else:
            doc = self.content["lab"]["aliases"].get(given.get("doc"), given.get("doc"))
            page = self.content["lab"]["documents"].get(doc, {}).get("page")
            component = self.framework["pages"].get(page, {}).get("component")
        if component in self.components:
            for key in sorted(set(values) - set(self.components[component].get("state", {}))):
                self.error(where, f"{component} has no state {key!r}")

    def target(self, target: dict, where: str) -> None:
        """Where a row of the content leads (the command go)."""
        for key in sorted(set(target) - {"doc", "select", "view", "rows", "mode"}):
            self.error(where, f"a target has no {key!r}")
        self.selection(target.get("select", {}), where)
        if "doc" in target:
            self.document(target["doc"], where)
            self.view_state("open", target.get("view", {}), target, where)
        rows = {row["key"] for row in walk(self.content["lab"]["rows"]) if "key" in row}
        for row in target.get("rows", []):
            if row not in rows:
                self.error(where, f"content/lab/rows.json has no row {row!r}")

    # --- views -----------------------------------------------------------------------------------

    @staticmethod
    def loop(name: str, values) -> dict:
        """The loop variable with the items of every list or table it may run over."""
        if values is UNKNOWN:
            return {name: UNKNOWN, name + "_i": UNKNOWN}
        items = []
        for v in values:
            items += v if isinstance(v, list) else [{"key": k, "value": x} for k, x in v.items()] if isinstance(v, dict) else []
        return {name: items[:MOST], name + "_i": UNKNOWN}

    def nodes(self, nodes: list | None, place: Place) -> None:
        for i, node in enumerate(nodes or []):
            self.node(node, place.at(f"{place.label} > {node.get('id') or node['type'] + (str(i) if i else '')}"))

    def node(self, node: dict, place: Place) -> None:
        kind, props = node["type"], node.get("props", {})
        if "when" in node:
            self.condition(node["when"], place)
        if "origin" in node:
            self.text(node["origin"], place, plain=False, names=self.named["origin"])
        if kind not in FLOW:
            self.widget(node, place)
            self.nodes(node.get("children"), place)
            return
        for key in sorted(set(props) - set(FLOW[kind])):
            self.error(place.label, f"{kind} has no prop {key!r}")
        if kind == "Switch":
            self.path(props["on"], place)
            for case in (*node.get("cases", {}).values(), node.get("default")):
                self.nodes(case, place)
        elif kind == "Repeat":
            if props["as"] in ("w", "event") or props["as"] in place.names:
                self.error(place.label, f"the loop variable @{props['as']} hides another name; call it something else")
            inner = place.plus(self.loop(props["as"], self.path(props["over"], place)))
            if "where" in props:
                self.condition(props["where"], inner)
            self.nodes(node.get("template"), inner)
        else:
            self.use(props, place)

    def use(self, props: dict, place: Place) -> None:
        given = props.get("args", {})
        if isinstance(given, str):  # the arguments came with a command, such as those of a dialog
            self.path(given, place)
            given = {}
        args = {k: self.argument(v, place) for k, v in given.items()}
        if "part" in props:
            self.use_part(props["part"], args, place)
            return
        name = props["component"]
        if "{" in name:
            self.text(name, place, plain=False)
        for target in self.drawn_by(name, args):
            if target not in self.components:
                self.error(place.label, f"there is no component {target!r}")
                continue
            if not isinstance(props.get("args"), str):
                self.same_names(args, self.components[target].get("props", {}), place.label, target)
            self.enter(target, args, props.get("slot", "view"))

    def drawn_by(self, name: str, args: dict) -> list:
        """The components a name may mean. The frame draws whatever the registry lists: dialogs, pages, panels."""
        if "{" not in name:
            return [name]
        if name.startswith("dialogs."):
            return sorted(c for c in self.components if c.startswith("dialogs."))
        table = self.framework["pages" if "doc" in args else "panels"]
        return sorted({item["component"] for item in table.values() if item["state"] in SHOWN})

    def use_part(self, name: str, args: dict, place: Place) -> None:
        part = self.components[place.component].get("parts", {}).get(name)
        if part is None:
            self.error(place.label, f"{place.component} has no part {name!r}")
            return
        self.parts_used.add((place.component, name))
        self.same_names(args, part.get("props", {}), place.label, f"the part {name}")
        key = (place.component, name, self.shape(args), self.shape(place.given))
        if key not in self.done:
            self.done.add(key)
            self.nodes(part["view"], place.inside(name, args))

    @staticmethod
    def shape(args: dict) -> str:
        """Arguments with the same shape need no second check."""
        return repr(sorted((k, "?" if v is UNKNOWN else sorted({repr(x)[:60] for x in v[:40]})) for k, v in args.items()))

    def same_names(self, args: dict, props: dict, where: str, what: str) -> None:
        for name in sorted(set(props) - set(args)):
            self.error(where, f"{what} needs the prop {name}")
        for name in sorted(set(args) - set(props)):
            self.error(where, f"{what} has no prop {name!r}")

    def enter(self, name: str, args: dict, slot: str = "view") -> None:
        """Checks a component with the samples its caller gives."""
        key = (name, slot, self.shape(args))
        if key in self.done:
            return
        self.done.add(key)
        component = self.components[name]
        own = component.get("state", {})
        place = Place(name, name, {p: args.get(p, UNKNOWN) for p in component.get("props", {})}, own, self.words.get(name, {}))
        for n, src in component.get("input", {}).items():
            at = place.at(f"{name} input {n}")
            if n in place.names:
                self.error(at.label, "the name is already a prop or an input")
            if not re.match(r"[a-z]", src):
                self.error(at.label, f"an input begins with a context ({', '.join(self.contexts)}), got {src!r}")
            else:
                place = Place(name, name, {**place.names, n: self.path(src, at, shared=True)}, own, place.words)
        for n, var in own.items():
            if "from" in var:
                self.path(var["from"], place.at(f"{name} state {n}"))
        self.nodes(component.get(slot), place if slot == "view" else place.at(f"{name} {slot}"))

    # --- what is declared is used ------------------------------------------------------------------

    def manifest(self) -> None:
        manifest = self.model["manifest"]
        lists = [(f"key {k['key']}", k["do"]) for k in manifest["keys"]]
        lists += [(f"shot {n}", s["do"]) for n, s in manifest["shots"].items()]
        lists += [(f"scenario {n}, step {i}", step["do"]) for n, s in manifest["scenarios"].items() for i, step in enumerate(s["steps"], 1)]
        for where, commands in lists:
            for command in commands:
                self.command(command, f"mockup.json {where}")

    def declared(self) -> None:
        drawn = {key[0] for key in self.done if key[1] in PARTS}
        for name, c in self.components.items():
            if name not in drawn:
                self.error(name, "nothing draws it")
                continue
            used = self.names_read.get(name, set())
            for what, names, sign in (("prop", c.get("props", {}), ""), ("input", c.get("input", {}), ""), ("state", c.get("state", {}), "$")):
                for n in names:
                    if sign + n not in used and not (c["kind"] == "page" and n == "doc"):  # every page is given its document
                        self.error(name, f"the {what} {n} is declared but never read")
            have, want = c.get("commands", []), sorted(self.commands_of.get(name, ()))
            if have != want:
                self.error(name, f"says commands {have}, but its view runs {want}")
            for part in c.get("parts", {}):
                if (name, part) not in self.parts_used:
                    self.error(name, f"the part {part} is never used")
            for node in walk({k: v for k, v in c.items() if k in (*PARTS, "parts", "input", "state")}):
                about = ("note", "pulse", *(["doc"] if "default" in node else []))  # what a person wrote about a plan or a variable
                for key, value in node.items():
                    hit = self.examples.search(value) if isinstance(value, str) and key not in about else None
                    if hit:
                        self.error(name, f"names {hit.group(1)}, a thing of the example project; read it from the content")
        for name, table in self.words.items():
            for key, text in table.items():
                if (name, key) not in self.words_read:
                    self.error("words/en.json", f"no view uses the text {name}.{key}")
                hit = self.examples.search(text)
                if hit:
                    self.error("words/en.json", f"{name}.{key} names {hit.group(1)}, a thing of the example project; use a {{@path}}")
        for (where, src), found in self.found.items():
            if not found:
                self.error(where, f"{src} never finds a value in the content; write |maybe if it may be missing")
        for name in sorted(set(self.widgets) - self.widgets_used):
            self.error("widgets.json", f"no component uses {name}")
        inside = {r for spec in self.commands.values() for r in spec.get("runs", [])}
        for name in sorted(set(self.commands) - self.commands_run - inside):
            self.error("commands.json", f"nothing runs {name}")

    def contents(self) -> None:
        """Targets and commands inside the content, names that clash, content that nobody reads."""
        by_code = mockup_code.content_read(self.folder / "viewer")
        for context, roots in self.content.items():
            if context not in self.contexts:
                self.error(f"content/{context}", "the folder must have the name of a context")
                continue
            for root, value in roots.items():
                where = f"content/{context}/{root}.json"
                if root in self.contexts[context]["state"]:
                    self.error(where, f"the context {context} already has a state {root!r}")
                if f"{context}.{root}" not in self.read | by_code:
                    self.error(where, "no component and no command reads it")
                for node in walk(value):
                    for key, x in node.items():
                        if key in ("opens", "claimOpens", "locate") and isinstance(x, dict):
                            self.target(x, where)
                        elif key == "do" and isinstance(x, list):
                            for command in x:
                                self.command(command, where)

    def run(self) -> None:
        self.manifest()
        root = self.model["manifest"]["root"]
        if root not in self.components:
            self.error("mockup.json", f"the root {root!r} is not a component")
            return
        self.enter(root, {})
        self.contents()
        self.declared()


# --- the whole check -------------------------------------------------------------------------------

def shapes(folder: Path, rep: Report) -> bool:
    """Every file against schema.json. Nothing else is checked while a file has the wrong form."""
    try:
        schema = mockup_bundle.read_json(folder / "schema.json")
    except (OSError, ValueError) as e:
        rep.error(f"schema.json: {e}")
        return False
    for path in sorted(folder.rglob("*.json")):
        rel = path.relative_to(folder).as_posix()
        if rel == "schema.json":
            continue
        shape = SHAPES.get(rel) or SHAPES.get(rel.split("/")[0])
        if shape is None:
            rep.error(f"{rel}: no part of the mockup reads a file here")
            continue
        try:
            value = mockup_bundle.read_json(path)
        except ValueError as e:
            rep.error(f"{rel}: invalid JSON, {e}")
            continue
        for message in schema_validate(value, schema["$defs"][shape], schema):
            rep.error(rel + message)
        if shape == "component" and isinstance(value, dict) and value.get("id") != mockup_bundle.component_id(path):
            rep.error(f"{rel}: the id must be {mockup_bundle.component_id(path)}, as the place of the file says")
    return not rep.errors


def summary(model: dict) -> dict:
    """How many nodes there are, by type, origin and plan, and what is planned but not built."""
    out: dict = {"nodes": 0, "types": {}, "origin": {}, "status": {}, "phase": {}, "planned": []}

    def add(table: str, key: str) -> None:
        out[table][key] = out[table].get(key, 0) + 1
    for name, c in model["components"].items():
        for node in walk({k: c.get(k) for k in (*PARTS, "parts")}):
            if not (isinstance(node.get("type"), str) and node["type"][:1].isupper()):
                continue
            out["nodes"] += 1
            add("types", node["type"])
            if "origin" in node:
                add("origin", "from the content" if "{" in node["origin"] else node["origin"])
            plan = node.get("plan")
            if plan:
                add("status", plan["status"])
                add("phase", plan["phase"])
                if plan["status"] == "planned":
                    out["planned"].append({"id": f"{name}.{node.get('id')}", "type": node["type"], "phase": plan["phase"], "pulse": plan.get("pulse")})
    for table in ("types", "origin", "status", "phase"):
        out[table] = dict(sorted(out[table].items()))
    out["planned"].sort(key=lambda p: (p["phase"], p["id"]))
    return out


def check_loaded(folder: Path, model: dict, rep: Report) -> None:
    """Every rule on a loaded model; the code of the viewer and widgets.json come from the folder."""
    checker = Checker(folder, model, rep)
    checker.run()
    mockup_registry.check(model, mockup_registry.written(mockup_bundle.read_json(folder / "framework.json")), checker.error)
    mockup_code.check(folder, model, checker.widgets, checker.error)
    mockup_styles.check(folder, {**model, "widgets": checker.widgets}, checker.error)


def check(folder: Path) -> Report:
    rep = Report()
    if not shapes(folder, rep):
        return rep
    model = mockup_bundle.load(folder)
    check_loaded(folder, model, rep)
    rep.summary = summary(model)
    return rep
