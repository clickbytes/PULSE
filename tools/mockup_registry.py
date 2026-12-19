"""The registry of the window (design/mockup/workbench/framework.json) and what each part of it follows.

    check      panels, pages, kinds, relations and actions name things that exist
    follows    which contexts a component reads and changes, through every component it draws
    describe   writes that into the registry of a loaded model, so that the window can show it (Alt+F)

docs/UI-FRAMEWORK-PL.md describes the registry.
"""
from __future__ import annotations

import re

SHOWN = ("shown", "by command")  # the third state, "planned", is named here and not drawn


def walk(node):
    """Every object inside a value, the outer ones first."""
    if isinstance(node, dict):
        yield node
        for value in node.values():
            yield from walk(value)
    elif isinstance(node, list):
        for value in node:
            yield from walk(value)


# --- what a part follows ---------------------------------------------------------------------------

def changes(commands: dict, name: str, seen: tuple = ()) -> set:
    """The contexts a command changes, with those of the commands it runs."""
    spec = commands.get(name, {})
    out = set(spec.get("changes", []))
    for other in spec.get("runs", []):
        if other not in seen:
            out |= changes(commands, other, (*seen, name))
    return out


def follows(model: dict, component: str) -> tuple[set, set]:
    """The contexts a component reads and changes, through every component it draws."""
    context = re.compile(r"(?<![\w.@$'-])(" + "|".join(model["contexts"]) + r")\.")
    reads, writes, todo, seen = set(), set(), [component], set()
    while todo:
        name = todo.pop()
        if name in seen or name not in model["components"]:
            continue
        seen.add(name)
        c = model["components"][name]
        for src in c.get("input", {}).values():
            reads |= set(context.findall(src))
        if c["kind"] == "page" and c.get("state"):  # a page keeps its own state for each open tab
            reads.add("page")
            writes.add("page")
        for command in c.get("commands", []):
            writes |= changes(model["commands"], command) - {"page"}
        todo += [n["props"]["component"] for n in walk(c) if n.get("type") == "Use" and "component" in n.get("props", {})]
    return reads, writes


def describe(model: dict) -> dict:
    registry = model["content"]["app"]["framework"]
    order = list(registry["contexts"])
    for table in (registry["panels"], registry["pages"]):
        for item in table.values():
            if item["state"] == "planned":  # nothing is drawn yet, so the registry itself says what it will follow
                item.setdefault("reads", [])
                item["writes"] = []
                continue
            for field, names in zip(("reads", "writes"), follows(model, item["component"])):
                item[field] = [c for c in order if c in names]
    return model


def written(registry: dict) -> set:
    """Panels and pages whose own file lists what they read: "panel" or "page" and the name."""
    return {what + name for what in ("panel", "page") for name, item in registry[what + "s"].items() if "reads" in item}


# --- the check -------------------------------------------------------------------------------------

def check(model: dict, written: set, error) -> None:
    """`written` names the panels and pages whose file lists what they read; `error(where, message)` takes each finding."""
    reg = model["content"]["app"]["framework"]
    here = lambda message: error("framework.json", message)
    icons, tokens = set(model["theme"]["icons"]["icons"]), model["theme"]["tokens"]
    colors = {*tokens["colors"], *tokens["tones"], *tokens["kinds"]}
    contexts, places, kinds, pages = reg["contexts"], reg["places"], reg["kinds"], reg["pages"]

    for name in model["contexts"]:
        if name not in contexts:
            here(f"the context {name} of contexts/{name}.json is not described")

    for what, table in (("panel", reg["panels"]), ("page", pages)):
        for name, item in table.items():
            label = f"the {what} {name}"
            if what == "panel" and item["place"] not in places:
                here(f"{label} is put in {item['place']!r}, which is not a place")
            if what == "panel" and item["icon"] not in icons:
                here(f"{label} has the icon {item['icon']!r}, which theme/icons.json does not draw")
            if item["state"] == "planned" and item["component"]:
                here(f"{label} is planned, so it names no component yet")
            elif item["state"] != "planned" and what + name in written:
                here(f"{label} is drawn, so leave out reads; they are worked out from {item['component']}")
            elif item["state"] != "planned" and model["components"].get(item["component"], {}).get("kind") not in (what, "shell"):
                here(f"{label} is drawn by {item['component']!r}, which is not a component of the kind {what}")

    bound = {k["key"] for k in model["manifest"]["keys"]}
    for name, item in (*reg["panels"].items(), *reg["actions"].items()):
        if item["key"] and item["key"] not in bound:
            here(f"{name} has the key {item['key']}, which mockup.json does not bind")

    for name, doc in model["content"]["lab"]["documents"].items():
        if doc["page"] not in pages:
            error("content/lab/documents.json", f"{name} opens {doc['page']!r}, which framework.json does not list as a page")

    for name, item in kinds.items():
        if item["page"] not in pages:
            here(f"the kind {name} opens {item['page']!r}, which is not a page")
        if item["color"] not in colors:
            here(f"the kind {name} has the colour {item['color']!r}, which theme/tokens.json does not name")
        for icon in item["icons"]:
            if icon not in icons:
                here(f"the kind {name} has the icon {icon!r}, which theme/icons.json does not draw")

    for name, item in reg["relations"].items():
        for end in sorted({*item["a"], *item["b"]} - set(kinds)):
            here(f"the relation {name} connects {end!r}, which is not a kind")
        if not item["forward"] or not item["back"]:
            here(f"the relation {name} needs a name in both directions")

    for name, item in reg["actions"].items():
        if item["needs"] not in contexts:
            here(f"the action {name} needs {item['needs']!r}, which is not a context")
        for end in sorted({*item["on"], *filter(None, [item["makes"]])} - set(kinds)):
            here(f"the action {name} names {end!r}, which is not a kind")

    # the rows of the lab tree and the nodes of Details use the words and icons of the kinds
    looks = {(word, icon) for item in kinds.values() for word in item["names"] for icon in item["icons"]}
    for file in ("rows", "nodes"):
        for node in walk(model["content"]["lab"][file]):
            word, icon = node.get("kind"), node.get("icon")
            if isinstance(word, str) and isinstance(icon, str) and word != "Group" and (word, icon) not in looks:
                name = node.get("key") or node.get("name") or node.get("label")
                error(f"content/lab/{file}.json", f"{name!r} is a {word!r} with the icon {icon!r}; no kind of framework.json looks like that")
