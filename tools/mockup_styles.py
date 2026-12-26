"""Rules for the style sheets of the structured viewer and for the theme they use.

    place      viewer/widgets/X.css belongs to the widget X: each of its rules names something that X draws
    classes    a class that no code draws has no rule
    colours    no colour is written in a sheet; theme/tokens.json names them, the sheets say var(--name)
    measures   theme/tokens.json also names the text roles, gaps and row heights (mockup_bundle.variables)
    theme      every colour and every icon of theme/ is used by something
"""
from __future__ import annotations

import json
import re
from pathlib import Path

import mockup_bundle

COMMENTS = re.compile(r"/\*.*?\*/", re.S)
RULE = re.compile(r"([^{}]+)\{([^{}]*)\}")
CLASS = re.compile(r"\.([a-zA-Z][\w-]*)")
QUOTED = re.compile(r"'([^'\n]*)'|\"([^\"\n]*)\"")
WORD = re.compile(r"[a-zA-Z][\w-]*")
COLOUR = re.compile(r"#[0-9a-fA-F]{3,8}\b|\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch)\(|(?<![\w-])(?:white|black|red|green|blue|gr[ae]y|orange|yellow|purple|pink)(?![\w-])")
OUTSIDE = re.compile(r",(?![^()]*\))")


def rules(css: str) -> list:
    """(selectors, declarations) of every rule, also of those inside @media."""
    return [([s.strip() for s in OUTSIDE.split(head.split(";")[-1])], body) for head, body in RULE.findall(COMMENTS.sub("", css))]


def words(text: str) -> set:
    """The words inside the quotes of a piece of code."""
    return {w for pair in QUOTED.findall(text) for w in WORD.findall(pair[0] or pair[1])}


def strings(value) -> set:
    """Every text in a piece of JSON; the keys are not texts."""
    if isinstance(value, dict):
        return set().union(*map(strings, value.values())) if value else set()
    if isinstance(value, list):
        return set().union(*map(strings, value)) if value else set()
    return {value} if isinstance(value, str) else set()


def keys(value) -> set:
    return {k for k in value} | {k for v in value.values() for k in keys(v)} if isinstance(value, dict) else set()


def check(folder: Path, model: dict, error) -> None:
    """`error(where, message)` takes each finding."""
    viewer = folder / "viewer"
    read = lambda kind: {p.relative_to(viewer).as_posix(): mockup_bundle.read_text(p) for p in sorted(viewer.rglob(f"*.{kind}"))}
    sheets, code = read("css"), read("js")
    tokens, icons = model["theme"]["tokens"], model["theme"]["icons"]
    looks(sheets, code, model["widgets"], tokens, icons.get("signs", {}), error)
    said = strings({k: v for k, v in model.items() if k not in ("theme", "widgets", "words")})
    # a state that a contract allows or that has its word is drawn when the data say so
    allowed = {w for text in strings(model["widgets"]) for w in WORD.findall(text)} | {key for texts in model["words"]["widgets"].values() for key in keys(texts)}
    theme(tokens, icons, sheets, code, said, allowed, error)


def looks(sheets: dict, code: dict, contracts: dict, tokens: dict, signs: dict, error) -> None:
    everything = "\n".join(code.values())
    # a widget also draws the values its contract allows, such as the tone or the state of a row
    drawn = words(everything) | {w for text in strings(contracts) for w in WORD.findall(text)} | {*tokens["marks"], *tokens["origins"], *signs}
    inner = set(re.findall(r"(--[\w-]+)\s*:", "\n".join([*sheets.values(), everything])))
    known = {*(f"--{name}" for name in mockup_bundle.variables(tokens)), *inner}
    for name, css in sheets.items():
        where, own = f"viewer/{name}", code.get(name[:-4] + ".js")
        if name.startswith("widgets/") and own is None:
            error(where, "there is no widget of this name next to it")
            continue
        mine = words(own) if name.startswith("widgets/") else None
        for selectors, body in rules(css):
            for s in selectors:
                classes = set(CLASS.findall(s))
                for c in sorted(classes - drawn):
                    error(where, f"{s!r} styles the class {c}, which no code draws")
                if mine is not None and classes and not classes & mine:
                    error(where, f"{s!r} names nothing that this widget draws; its rule belongs to another sheet")
            found = COLOUR.search(re.sub(r"var\([^()]*\)", "", body))
            if found:
                error(where, f"the colour {found.group(0)!r} is written in the sheet; give it a name in theme/tokens.json")
            for v in sorted(set(re.findall(r"var\((--[\w-]+)", body)) - known):
                error(where, f"uses {v}, which theme/tokens.json does not name")


def theme(tokens: dict, icons: dict, sheets: dict, code: dict, said: set, allowed: set, error) -> None:
    quoted = words("\n".join(code.values()))
    in_sheets = set(re.findall(r"var\(--([\w-]+)", "\n".join(sheets.values())))
    inside = strings([tokens[k] for k in ("tones", "kinds", "marks", "origins")])
    for name in sorted(set(tokens["colors"]) - in_sheets - quoted - said - inside):
        error("theme/tokens.json", f"nothing uses the colour {name}")
    for name in sorted(set(icons["icons"]) - quoted - said):
        error("theme/icons.json", f"nothing draws the icon {name}")
    signs = {m["sign"] for m in tokens["marks"].values()}
    for name in sorted(set(icons.get("signs", {})) - quoted - said - signs - allowed):
        error("theme/icons.json", f"nothing draws the sign {name}")
    for name, drawing in {**icons["icons"], **icons.get("signs", {})}.items():
        if COLOUR.search(re.sub(r"var\([^()]*\)", "", " ".join(strings(drawing)))):
            error("theme/icons.json", f"{name} holds a colour; use currentColor or a name of theme/tokens.json")
