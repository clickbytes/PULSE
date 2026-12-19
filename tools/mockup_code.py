"""Rules for the code of the structured viewer (design/mockup/workbench/viewer).

    layers     only main.js knows every part; a widget knows its context and core/dom.js, not the page
    looks      no colour is written in the code; theme/tokens.json names them
    widgets    the code of a widget reads exactly the props, slots, events and words of its contract
    commands   the code of a command takes exactly the contexts and arguments of commands.json
"""
from __future__ import annotations

import re
from pathlib import Path

import mockup_bundle

IMPORTS = re.compile(r"^import .* from '([^']+)';$", re.M)
COMMENTS = re.compile(r"/\*.*?\*/|(?m:(?<![:'\"])//[^\n]*$)", re.S)
COLOUR = re.compile(r"""['" :]#[0-9a-fA-F]{3}(?:[0-9a-fA-F]{3})?(?:[0-9a-fA-F]{2})?['" ;]""")
WIDGET_MAY_IMPORT = re.compile(r"(?:\.\./)+core/dom\.js|\./(?:parts/)?\w+\.js")
THE_PAGE = re.compile(r"(?<![\w.'-])(document|window|localStorage|location)\b(?!['-])")
# export function name({ a, b }, { c, d }) { ... }    or    ..., values) { ... }
COMMAND = re.compile(r"^export function (\w+)\(\{([^}]*)\}(?:, (?:\{([^}]*)\}|(\w+)))?\) (\{[^\n]*\}$|\{.*?^\})", re.M | re.S)


def names(text: str | None) -> set:
    return {n.strip() for n in (text or "").split(",") if n.strip()}


def sources(viewer: Path) -> dict:
    return {p.relative_to(viewer).as_posix(): mockup_bundle.read_text(p) for p in sorted(viewer.rglob("*.js"))}


def content_read(viewer: Path) -> set:
    """The content that commands read, as context.root."""
    code = "".join(text for name, text in sources(viewer).items() if name.startswith("commands/"))
    return {f"{a}.{b}" for a, b in re.findall(r"content\.(\w+)\.(\w+)", code)}


def check(folder: Path, model: dict, contracts: dict, error) -> None:
    """`error(where, message)` takes each finding."""
    viewer = folder / "viewer"
    files = sources(viewer)
    try:
        mockup_bundle.bundle(viewer)
    except mockup_bundle.BundleError as e:
        error("viewer", str(e))
    for name, text in files.items():
        layers(f"viewer/{name}", text, error)
    in_folder = lambda start: {n[len(start):-3]: t for n, t in files.items() if n.startswith(start)}
    widgets(in_folder("widgets/"), contracts, model["words"]["widgets"], error)
    commands("\n".join(in_folder("commands/").values()), model, error)


def layers(where: str, text: str, error) -> None:
    group = where.split("/")[1]
    code = COMMENTS.sub("", text)
    if COLOUR.search(code):
        error(where, "a colour is written in the code; give it a name in theme/tokens.json")
    for target in IMPORTS.findall(text):
        if group == "widgets" and not WIDGET_MAY_IMPORT.fullmatch(target):
            error(where, f"imports {target}; a widget knows only its context and core/dom.js")
        elif group != "main.js" and re.search(r"^@all/|/(widgets|commands|tools)/", target):
            error(where, f"imports {target}; only main.js knows every part")
    if group in ("widgets", "commands"):
        found = THE_PAGE.search(code)
        if found:
            error(where, f"uses {found.group(1)}; a {group[:-1]} asks its context instead")


def widgets(files: dict, contracts: dict, words: dict, error) -> None:
    """files: code by name; names that begin with parts/ are pieces shared by widgets."""
    shared = "".join(text for name, text in files.items() if name.startswith("parts/"))
    files = {name: text for name, text in files.items() if not name.startswith("parts/")}
    for name in sorted(set(files) - set(contracts)):
        error("widgets.json", f"the widget {name} has code but no contract")
    for name in sorted(set(contracts) - set(files)):
        error("widgets.json", f"the widget {name} has a contract but no code")
    for name in sorted(set(files) & set(contracts)):
        text, spec, where = files[name], contracts[name], f"viewer/widgets/{name}.js"
        events = set(spec.get("events", {}))
        fired = set(re.findall(r"cx\.(?:fire|hears|can)\('(\w+)'", text))
        if "cx.clickable(" in text:
            fired |= events & {"click", "dblclick"}
        if "cx.change(" in text:
            fired.add("change")
        for what, used, listed in (
            ("prop", set(re.findall(r"cx\.(?:has|raw|text|number|flag|value|bound|change)\('(\w+)'", text)), set(spec["props"])),
            ("slot", set(re.findall(r"cx\.(?:slot|hasSlot)\('(\w+)'", text)), set(spec.get("slots", []))),
            ("event", fired, events),
        ):
            for x in sorted(used - listed):
                error(where, f"uses the {what} {x}, which widgets.json does not list")
            for x in sorted(listed - used):
                error(where, f"never uses the {what} {x} of widgets.json")
        if ("cx.children(" in text) != bool(spec.get("children")):
            error(where, "widgets.json and the code disagree on whether it holds children")
        for key in sorted(set(re.findall(r"cx\.word\('(\w+)'\)", text)) - set(words.get(name, {}))):
            error("words/en.json", f"the widget {name} needs the text {key}")
    for name in sorted(words):
        if name not in contracts:
            error("words/en.json", f"there is no widget {name}")
        elif not re.search(r"cx\.(?:word|hasWord)\(", files.get(name, "")) and f"'{name}." not in shared:
            error("words/en.json", f"the widget {name} uses no texts")


def commands(code: str, model: dict, error) -> None:
    specs, found = model["commands"], {m.group(1): m for m in COMMAND.finditer(code)}
    for name in sorted(set(re.findall(r"^export function (\w+)", code, re.M)) - set(found)):
        error("viewer/commands", f"write {name} as export function {name}({{ contexts }}, {{ arguments }}) {{ ... }}")
    for name in sorted(set(found) - set(specs)):
        error("commands.json", f"the command {name} has code but no entry")
    for name in sorted(set(specs) - set(found)):
        error("commands.json", f"the command {name} has an entry but no code")
    for name in sorted(set(found) & set(specs)):
        _, needs, args, whole, body = found[name].groups()
        spec, where = specs[name], f"viewer/commands: {name}"
        touched = {"page" if n == "ask" else n for n in names(needs) if n == "ask" or n in model["contexts"]}
        for label, used, listed in (
            ("the contexts", touched, set(spec["changes"])),
            ("the arguments", set(spec["args"]) if whole else names(args), set(spec["args"])),
            ("the commands", set(re.findall(r"\brun\('(\w+)'", body)) | set(re.findall(r"\blater\([^,]+, '(\w+)'", body)), set(spec.get("runs", []))),
        ):
            if used != listed:
                error(where, f"uses {label} {sorted(used)}, but commands.json says {sorted(listed)}")
