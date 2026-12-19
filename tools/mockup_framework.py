"""Checks a mockup model against its framework registry (data root `framework`).

The registry names the contexts, places, panels, pages, kinds, relations and actions of the window
(docs/UI-FRAMEWORK-PL.md). `tools/mockup.py check` calls `check` for every model; a model without the
registry, such as the v1 copy, is left alone. Each message says what to change.
"""
from __future__ import annotations

import re

VAR = re.compile(r"\$(\w+)")
ROOT = re.compile(r"(?<![\w.$@'/-])([A-Za-z]\w*)(?=[.\[|}]|$)")
BRACES = re.compile(r"(?<!\{)\{([^{}]+)\}")
# keys of conditions and actions whose bare string may be a path; props add those the catalog types as a path
CONDITION = ("path", "eq", "ne", "in", "value")
DRAWN = ("shown", "by command")
STATES = (*DRAWN, "planned")


def _walk(node):
    if isinstance(node, dict):
        yield node
        for value in node.values():
            yield from _walk(value)
    elif isinstance(node, list):
        for value in node:
            yield from _walk(value)


def path_keys(model) -> set:
    """Keys whose whole value is a path. Other bare strings, such as ids and template names, are not read as paths."""
    props = (c.get("props") or {} for c in model.catalog.get("components", {}).values())
    return {*CONDITION, *(name for table in props for name, kind in table.items() if kind == "path")}


def _roots(node, known, found: set, paths: set, key: str = "") -> None:
    """Collect the data roots a template reads."""
    if isinstance(node, dict):
        for name, value in node.items():
            if name not in ("note", "plan", "source", "template", "id"):
                _roots(value, known, found, paths, name)
        if isinstance(node.get("template"), list):
            _roots(node["template"], known, found, paths)
    elif isinstance(node, list):
        for value in node:
            _roots(value, known, found, paths, key)
    elif isinstance(node, str):
        parts = BRACES.findall(node)
        # a lone word after eq, ne, in or value is a text, such as a panel called "checks"
        whole = node in known and key not in CONDITION[1:]
        if not parts and key in paths and (whole or re.match(r"\w+[.\[]", node)):
            parts = [node]
        for part in parts:
            found.update(name for name in ROOT.findall(part.split("|")[0]) if name in known)


def _touches(node, reads: set, writes: set, uses: set) -> None:
    """Collect the state variables a template reads and changes, and the templates it draws."""
    if isinstance(node, dict):
        props = node.get("props")
        if node.get("type") == "Use" and isinstance(props, dict):
            uses.add(props.get("template"))
        if node.get("do") in ("set", "toggle") and isinstance(node.get("state"), str):
            target = re.match(r"\$?(\w+)", node["state"])
            if target:
                writes.add(target.group(1))
            reads.update(VAR.findall(node["state"][1:]))
            node = {k: v for k, v in node.items() if k not in ("do", "state")}
        for key, value in node.items():
            if key not in ("note", "plan"):
                _touches(value, reads, writes, uses)
    elif isinstance(node, list):
        for value in node:
            _touches(value, reads, writes, uses)
    elif isinstance(node, str):
        reads.update(VAR.findall(node))


def place_state(model) -> set:
    """State variables that hold which panel a place shows and whether the place is open."""
    places = model.files[model.data_roots["framework"]]["framework"]["places"].values()
    return {name for place in places for name in (place["chosen"], place["open"]) if name}


def follows(model, template: str, call=None) -> tuple[set, set, set]:
    """State variables a template reads and changes and the data it reads, through every template it draws.

    `call` is what the frame itself adds: the node that draws the panel or page, with its arguments, and the badge.
    """
    reads, writes, roots, seen, todo, paths = set(), set(), set(), set(), [template], path_keys(model)
    _touches(call, reads, writes, set())
    _roots(call, model.data_roots, roots, paths)
    tabs = model.mockup.get("open", {}).get("current")
    while todo:
        name = todo.pop()
        if name in seen or name not in model.templates:
            continue
        seen.add(name)
        node, uses = model.templates[name]["node"], set()
        _touches(node, reads, writes, uses)
        _roots(node, model.data_roots, roots, paths)
        done = {n.get("do") for n in _walk(node)}
        if tabs and done & {"open", "close"}:
            writes.add(tabs)
        if "show" in done:
            writes |= place_state(model)
        todo.extend(uses)
    return reads, writes, roots


def _cases(model, node_id: str) -> dict:
    for entry in model.templates.values():
        for node in _walk(entry["node"]):
            if node.get("id") == node_id:
                return node.get("cases") or {}
    return {}


def check(model) -> None:
    rel = model.data_roots.get("framework")
    if rel is None:
        return
    reg = model.files[rel]["framework"]
    error = lambda text: model.rep.error(f"{rel}: {text}")
    contexts, places, panels = reg["contexts"], reg["places"], reg["panels"]
    pages, kinds, relations, actions = reg["pages"], reg["kinds"], reg["relations"], reg["actions"]
    icons = model.icons or set()

    # every variable lives in one context and something uses it
    used = place_state(model)
    for entry in model.templates.values():
        reads, writes = set(), set()
        _touches(entry["node"], reads, writes, set())
        used |= reads | writes
    for part in ("keys", "open"):
        for node in _walk(model.mockup.get(part)):
            used.update(v.lstrip("$") for v in node.values() if isinstance(v, str))
    for name, var in model.state.items():
        if var.get("context") not in contexts:
            error(f"state variable {name!r} needs a context: one of {', '.join(contexts)}")
        if name not in used:
            error(f"state variable {name!r} is not used by any template or key; remove it from state.json")

    # every data root that a template reads belongs to a context too
    roots, paths = set(), path_keys(model)
    for entry in model.templates.values():
        _roots(entry["node"], model.data_roots, roots, paths)
    _roots([[p["badge"], p["badgeHint"]] for p in panels.values()], model.data_roots, roots, paths)
    for name in sorted(roots):
        if reg["data"].get(name) not in contexts:
            error(f"data root {name!r} needs a context in framework.data: one of {', '.join(contexts)}")
    for name in sorted(set(reg["data"]) - roots):
        error(f"framework.data names {name!r}, which no template reads")

    cases = {"panel": _cases(model, "wb.panels"), "page": _cases(model, "wb.doc")}

    # panels and pages: a place, a template, and the contexts they really touch
    for what, table in (("panel", panels), ("page", pages)):
        for name, item in table.items():
            label = f"{what} {name!r}"
            if item["state"] not in STATES:
                error(f"{label} has state {item['state']!r}; use one of {', '.join(STATES)}")
            if what == "panel" and item["place"] not in places:
                error(f"{label} is put in the place {item['place']!r}, which is not in places")
            if what == "panel" and item["icon"] not in icons:
                error(f"{label} has the icon {item['icon']!r}, which is not in icons.json")
            if item["state"] == "planned":
                continue
            if item["template"] not in model.templates:
                error(f"{label} draws the template {item['template']!r}, which does not exist")
                continue
            call = [cases[what].get(name), item.get("badge"), item.get("badgeHint")]
            reads, writes, roots = follows(model, item["template"], call)
            for field, names in (("reads", reads), ("writes", writes)):
                real = {model.state[n].get("context") for n in names if n in model.state}
                if field == "reads":
                    real |= {reg["data"].get(root) for root in roots}
                want = [c for c in contexts if c in real]
                if item[field] != want:
                    error(f"{label} says {field} {item[field]}, but its template {field} {want}; "
                          f"correct the registry, or the template if the new dependency is not wanted")

    # the switches of the frame draw exactly what the registry lists
    drawn = lambda place: {n for n, p in panels.items() if p["place"] == place and p["state"] in DRAWN}
    choosing = {name: place["chosen"] for name, place in places.items() if place["chosen"]}
    for node_id, want in (("wb.panels", set().union(*map(drawn, choosing))),
                          ("wb.doc", {n for n, p in pages.items() if p["state"] in DRAWN})):
        have = set(_cases(model, node_id))
        for name in sorted(want - have):
            error(f"{node_id} has no case for {name!r}")
        for name in sorted(have - want):
            error(f"{node_id} draws {name!r}, which the registry does not list as shown")

    # a panel is shown by its name; only the registry and the default state know the place
    states = [("state.json", {n: v.get("default") for n, v in model.state.items()})]
    states += [(f"shot {name!r}", shot) for name, shot in model.mockup.get("shots", {}).items()]
    states += [(f"scenario {name!r}", step.get("state") or {}) for name, s in model.mockup.get("scenarios", {}).items() for step in s["steps"]]
    for where, state in states:
        for name in state.get("show", []):
            if name not in panels or panels[name]["state"] == "planned":
                error(f"{where} shows the panel {name!r}, which the registry does not list as shown")
        for place, name in choosing.items():
            if name not in state:
                continue
            if where != "state.json":
                error(f"{where} sets {name!r}; use show with a list of panels, so that the panels can move")
            elif state[name] not in drawn(place):
                error(f"{where} sets {name!r} to {state[name]!r}, which is not a panel of the place {place!r}")
    parts = [*(entry["node"] for entry in model.templates.values()), model.mockup.get("keys")]
    for node in (n for part in parts for n in _walk(part)):
        if node.get("do") == "show":
            name = str(node.get("panel"))
            if name[:1] not in "$@{" and (name not in panels or panels[name]["state"] == "planned"):
                error(f"an action shows the panel {name!r}, which the registry does not list as shown")
        if node.get("do") == "set" and str(node.get("state")).lstrip("$") in choosing.values():
            error(f"an action sets {node['state']!r}; use show with the name of the panel, so that the panel can move")

    # keys are written in mockup.json and repeated in the registry for the bars
    bound = {k["key"] for k in model.mockup.get("keys", [])}
    for name, item in [*panels.items(), *actions.items()]:
        if item["key"] and item["key"] not in bound:
            error(f"{name!r} has the key {item['key']}, which mockup.json does not bind")

    # every open document names a page
    docs = model.files.get(model.data_roots.get("docinfo", ""), {}).get("docinfo", {})
    for name, info in docs.items():
        if info.get("page") not in pages:
            error(f"docinfo {name!r} opens the page {info.get('page')!r}, which is not in pages")

    for name, item in kinds.items():
        if item["page"] not in pages:
            error(f"kind {name!r} opens the page {item['page']!r}, which is not in pages")
        for icon in item["icons"]:
            if icon not in icons:
                error(f"kind {name!r} has the icon {icon!r}, which is not in icons.json")
        if model.tokens and item["color"] not in model.tokens.get("colors", {}):
            error(f"kind {name!r} has the colour {item['color']!r}, which is not in tokens.json")
    for name, item in relations.items():
        for end in (*item["a"], *item["b"]):
            if end not in kinds:
                error(f"relation {name!r} connects {end!r}, which is not in kinds")
        if not item["forward"] or not item["back"]:
            error(f"relation {name!r} needs a name in both directions")
    for name, item in actions.items():
        if item["needs"] not in contexts:
            error(f"action {name!r} needs the context {item['needs']!r}, which is not in contexts")
        for end in (*item["on"], *([item["makes"]] if item["makes"] else [])):
            if end not in kinds:
                error(f"action {name!r} names {end!r}, which is not in kinds")

    # rows of the lab tree and the nodes of Details use the words and icons of the registry
    looks = {(word, icon) for item in kinds.values() for word in item["names"] for icon in item["icons"]}
    words = {word for word, _ in looks}
    for root in ("tree", "nodes"):
        for node in _walk(model.files.get(model.data_roots.get(root, ""), {}).get(root)):
            word, icon = node.get("kind"), node.get("icon")
            if not isinstance(word, str) or not isinstance(icon, str) or word == "Group":
                continue
            where = node.get("key") or node.get("label") or node.get("name")
            if word not in words:
                error(f"{root}: {where!r} is a {word!r}, which is not a name in kinds")
            elif (word, icon) not in looks:
                error(f"{root}: {where!r} is drawn with the icon {icon!r}, which its kind {word!r} does not have")
