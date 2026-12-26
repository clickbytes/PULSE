"""Puts a structured mockup (design/mockup/workbench) into one page that needs no server.

The folder holds one thing per file; the page holds them all:

    load(folder)    every model file, as the viewer wants it
    bundle(viewer)  the ES modules of the viewer as one script, in the order of their imports
    render(folder)  the page, which carries the fonts of the program (mockup_fonts)

The modules may use only what `bundle` reads: one import per line, `import name from` or
`import { a, b } from`, and `export default` with a function or an expression, `export function`,
`export const`, `export class`. Two module names are made up: `@all/widgets` is every file of viewer/widgets by
its name, `@all/commands` is every function of viewer/commands.
"""
from __future__ import annotations

import json
import posixpath
import re
from pathlib import Path

import mockup_fonts
import mockup_registry

IMPORT = re.compile(r"^import (?:(\w+)|\{ ([\w, ]+) \}) from '([^']+)';$")
EXPORT = re.compile(r"^export (default )?(?:async )?(?:function|const|class) (\w+)")
EVERY = {"@all/widgets": "widgets", "@all/commands": "commands"}


class BundleError(Exception):
    """A module the bundler cannot read; the message names the file and the line."""


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8").replace("\r\n", "\n")


def read_json(path: Path):
    return json.loads(read_text(path))


# --- the model -----------------------------------------------------------------------------------

def component_files(folder: Path) -> list[Path]:
    return sorted((folder / "components").glob("*/*.json"))


def content_files(folder: Path) -> list[Path]:
    return sorted((folder / "content").glob("*/*.json"))


def component_id(path: Path) -> str:
    return f"{path.parent.name}.{path.stem}"


def load(folder: Path) -> dict:
    """What the page knows. The place of a file gives its name: content/lab/rows.json is lab.rows."""
    content: dict = {}
    for path in content_files(folder):
        content.setdefault(path.parent.name, {})[path.stem] = read_json(path)["content"]
    content.setdefault("app", {})["framework"] = {k: v for k, v in read_json(folder / "framework.json").items() if k not in ("$schema", "doc")}
    words = read_json(folder / "words" / "en.json")
    return mockup_registry.describe({
        "manifest": read_json(folder / "mockup.json"),
        "contexts": {p.stem: read_json(p) for p in sorted((folder / "contexts").glob("*.json"))},
        "content": content,
        "components": {component_id(p): read_json(p) for p in component_files(folder)},
        "words": {"components": words["components"], "widgets": words["widgets"]},
        "commands": read_json(folder / "commands.json")["commands"],
        "theme": {"tokens": read_json(folder / "theme" / "tokens.json"), "icons": read_json(folder / "theme" / "icons.json")},
    })


# --- the viewer ----------------------------------------------------------------------------------

class Module:
    def __init__(self, name: str, text: str) -> None:
        self.name, self.needs, self.names, self.default = name, [], [], None
        body = []
        for number, line in enumerate(text.split("\n"), 1):
            if line.startswith("import "):
                found = IMPORT.match(line)
                if not found:
                    raise BundleError(f"{name}:{number}: write the import on one line, as import {{ a, b }} from './file.js';")
                whole, names, target = found.groups()
                target = target if target in EVERY else posixpath.normpath(posixpath.join(posixpath.dirname(name), target))
                self.needs.append((target, number))
                body.append(f"const {whole} = $modules['{target}'].default;" if whole else f"const {{ {names} }} = $modules['{target}'];")
            elif line.startswith("export "):
                found = EXPORT.match(line)
                if not found and line.startswith("export default "):
                    self.default = "$default"
                    body.append("const $default = " + line[len("export default "):])
                    continue
                if not found:
                    raise BundleError(f"{name}:{number}: export a function, a const or a class by its name")
                if found.group(1):
                    self.default = found.group(2)
                else:
                    self.names.append(found.group(2))
                body.append(re.sub(r"^export (default )?", "", line))
            else:
                body.append(line)
        self.body = "\n".join(body).strip("\n")

    def script(self) -> str:
        out = [f"default: {self.default}"] if self.default else []
        back = ", ".join(out + self.names)
        end = f"\nreturn {{ {back} }};" if back else ""
        return f"// --- {self.name}\n$modules['{self.name}'] = (() => {{\n{self.body}{end}\n}})();\n"


def every(kind: str, modules: dict[str, Module]) -> tuple[list[str], str]:
    """The made-up module that gathers a folder: the files it needs and its script."""
    folder = EVERY[kind]
    files = [m for n, m in sorted(modules.items()) if posixpath.dirname(n) == folder]
    if folder == "widgets":
        inside = ", ".join(f"{posixpath.basename(m.name)[:-3]}: $modules['{m.name}'].default" for m in files)
    else:
        inside = ", ".join(f"...$modules['{m.name}']" for m in files)
    return [m.name for m in files], f"$modules['{kind}'] = {{ default: {{ {inside} }} }};\n"


def bundle(viewer: Path) -> str:
    modules = {}
    for path in sorted(viewer.rglob("*.js")):
        name = path.relative_to(viewer).as_posix()
        modules[name] = Module(name, read_text(path))
    out, done, open_now = [], set(), []

    def add(name: str, wanted_by: str) -> None:
        if name in done:
            return
        if name in open_now:
            raise BundleError("modules import each other in a circle: " + " > ".join([*open_now[open_now.index(name):], name]))
        if name in EVERY:
            needs, script = every(name, modules)
            needs = [(n, 0) for n in needs]
        elif name in modules:
            needs, script = modules[name].needs, modules[name].script()
        else:
            raise BundleError(f"{wanted_by}: there is no module {name}")
        open_now.append(name)
        for need, number in needs:
            add(need, f"{name}:{number}")
        open_now.pop()
        done.add(name)
        out.append(script)

    add("main.js", "the page")
    unused = sorted(set(modules) - done)
    if unused:
        raise BundleError("no module imports " + ", ".join(unused))
    return "'use strict';\nconst $modules = {};\n" + "".join(out)


def variables(tokens: dict) -> dict:
    """The CSS variable of every colour and measure of theme/tokens.json, without the two dashes.

    A colour is --<name>. A measure is --type-<role>-<size|line|weight|strong|spacing|case>,
    --space-<name>, --page-<name>, --row-<name> or --control-<name>.
    """
    out = {name: c["value"] for name, c in tokens["colors"].items()}
    for role, parts in tokens.get("type", {}).items():
        if role == "doc":
            continue
        for part, value in parts.items():
            if part == "uppercase":
                out[f"type-{role}-case"] = "uppercase" if value else "none"
            else:
                out[f"type-{role}-{part}"] = str(value) if part in ("weight", "strong") else f"{value}px"
    for group, prefix in (("space", "space"), ("page", "page"), ("rows", "row"), ("controls", "control")):
        out.update({f"{prefix}-{name}": f"{value}px" for name, value in tokens.get(group, {}).items() if name != "doc"})
    return out


def styles(folder: Path, tokens: dict) -> str:
    """The colours and measures by name, the ground, one sheet per widget, and last how a place changes its widgets."""
    viewer = folder / "viewer"
    names = "".join(f"--{name}:{value};" for name, value in variables(tokens).items())
    files = [viewer / "style" / "base.css", *sorted((viewer / "widgets").rglob("*.css"), key=lambda p: p.as_posix()), viewer / "style" / "places.css", viewer / "style" / "tools.css"]
    return "\n".join([f":root{{{names}}}", *(f"/* {p.relative_to(viewer).as_posix()} */\n{read_text(p).strip()}" for p in files)])


# --- the page ------------------------------------------------------------------------------------

def json_for_script(value) -> str:
    text = json.dumps(value, ensure_ascii=False, separators=(",", ":"))
    return text.replace("</", "<\\/").replace("<!--", "<\\!--").replace("\u2028", "\\u2028").replace("\u2029", "\\u2029")


def render(folder: Path) -> str:
    folder, model = Path(folder), load(Path(folder))
    viewer = folder / "viewer"
    page = read_text(viewer / "page.html")
    title = model["manifest"]["title"].replace("&", "&amp;").replace("<", "&lt;")
    parts = {"@@TITLE@@": title, "@@CSS@@": mockup_fonts.face_css() + "\n" + styles(folder, model["theme"]["tokens"]), "@@MODEL@@": json_for_script(model), "@@JS@@": bundle(viewer).rstrip("\n")}
    pieces = re.split(r"(@@[A-Z]+@@)", page)
    if sorted(p for p in pieces if p in parts) != sorted(parts):
        raise BundleError("viewer/page.html must hold each of " + ", ".join(parts) + " once")
    return "".join(parts.get(p, p) for p in pieces)
