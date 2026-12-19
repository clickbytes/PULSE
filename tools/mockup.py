"""Check, build and screenshot the PULSE mockup models (design/mockup).

A model is a folder under design/mockup that holds a mockup.json: today `model`
(v1, the copy of the SEED prototype) and `workbench` (v2, the IDE-style
workbench). The files of a model are JSON (see design/mockup/README.md); a model
may share files of another one with a ../ path. This tool:

    check [--model DIR] [--summary] [--json]
        Validate every file against schema.json and catalog.json, resolve paths,
        templates, ids and origins, and print the translation backlog (--summary).
        Without --model every model is checked.
    build [--model DIR] [--out FILE] [--verify]
        Run check, then write one self-contained HTML per model: mockup.html for
        the folder `model`, <folder>.html for the others. --verify exits 1 when a
        committed file differs from a fresh build. --out needs --model.
    shots [NAME...] [--model DIR] [--scenario NAME|all] [--overlay] [--out DIR] [--errors]
        Build into the temp folder and screenshot each named start state
        (mockup.json "shots") headless, next to tools/prototype_shots.py. Files
        are named mockup_<name>.png for `model` and <folder>_<name>.png for the
        others. --scenario writes one picture per step of a scenario
        (<folder>_<scenario>_<n>.png) instead; "all" takes every scenario.

Standard library only. Browsers run headless (--headless=new) and one at a time.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import posixpath
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mockup_framework  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
MOCKUP = ROOT / "design" / "mockup"
DEFAULT_MODEL = MOCKUP / "model"
CATALOG_FILE = MOCKUP / "catalog.json"
SCHEMA_FILE = MOCKUP / "schema.json"
VIEWER = MOCKUP / "viewer"
DEFAULT_OUT = MOCKUP / "mockup.html"
V1_FOLDER = "model"  # the folder of mockup v1; its page and pictures keep the plain "mockup" name

# Names that are not data roots in a data file (README: "Data").
DATA_META = {"$schema", "id", "doc", "origin", "source"}
FILTERS = {"count", "fixed", "pct", "on_off", "upper", "lower", "join", "text"}

# Scope names the viewer adds on top of Repeat, Use and dialog arguments.
# (type, "on"|prop name) -> names readable as @name inside those actions.
IMPLICIT_SCOPE = {
    ("Graph", "on"): ("id", "kind", "i"),
    ("ProjectMap", "on"): ("p", "p_i", "e", "e_i", "i"),  # select: project; change: probe
    ("Plot", "pointAction"): ("i", "row"),
    ("Plot", "on"): ("i", "row"),
    ("Table", "on"): ("i", "row"),
    ("Select", "on"): ("value",),
    ("TextInput", "on"): ("value",),
    ("Slider", "on"): ("value",),
    ("Segmented", "on"): ("value",),
}

# ---------------------------------------------------------------------------
# Paths, text, conditions (the Python reference of what viewer.js implements)
# ---------------------------------------------------------------------------


class PathError(Exception):
    """A path, text template or condition that cannot be read."""


class _Missing:
    def __repr__(self) -> str:
        return "MISSING"

    def __bool__(self) -> bool:
        return False


MISSING = _Missing()

_IDENT = re.compile(r"[^\W\d]\w*")
_FIELD = re.compile(r"\w+")
_INT = re.compile(r"-?\d+")


class _PathParser:
    def __init__(self, src: str) -> None:
        self.s = src
        self.i = 0

    def peek(self) -> str:
        return self.s[self.i] if self.i < len(self.s) else ""

    def fail(self, msg: str):
        raise PathError(f"{msg} in path {self.s!r}")

    def ident(self, rx=_IDENT) -> str:
        m = rx.match(self.s, self.i)
        if not m:
            self.fail(f"expected a name at position {self.i}")
        self.i = m.end()
        return m.group(0)

    def path(self):
        c = self.peek()
        if c == "$":
            self.i += 1
            head = ("state", self.ident())
        elif c == "@":
            self.i += 1
            head = ("scope", self.ident())
        else:
            head = ("data", self.ident())
        steps = []
        while True:
            c = self.peek()
            if c == ".":
                self.i += 1
                steps.append(("key", self.ident(_FIELD)))
            elif c == "[":
                self.i += 1
                steps.append(("index", self.index()))
                if self.peek() != "]":
                    self.fail("expected ']'")
                self.i += 1
            else:
                break
        return head, steps

    def index(self):
        c = self.peek()
        if c in ("'", '"'):
            j = self.s.find(c, self.i + 1)
            if j < 0:
                self.fail("unclosed quote")
            lit = self.s[self.i + 1:j]
            self.i = j + 1
            return ("lit", lit)
        m = _INT.match(self.s, self.i)
        if m:
            self.i = m.end()
            return ("lit", int(m.group(0)))
        return ("path", self.path())


def parse_path(src: str):
    """Parse a path into (head, steps). head = (kind, name), kind state|scope|data."""
    if not isinstance(src, str) or not src.strip():
        raise PathError(f"empty path {src!r}")
    p = _PathParser(src.strip())
    ast = p.path()
    if p.i != len(p.s):
        p.fail(f"unexpected {p.s[p.i:]!r}")
    return ast


def _get(v, key):
    if v is MISSING or v is None:
        return MISSING
    if isinstance(v, dict):
        if key in v:
            return v[key]
        if str(key) in v:
            return v[str(key)]
        return MISSING
    if isinstance(v, list):
        if isinstance(key, str) and _INT.fullmatch(key):
            key = int(key)
        if isinstance(key, int) and not isinstance(key, bool) and -len(v) <= key < len(v):
            return v[key]
        return MISSING
    return MISSING


def resolve(ast, ctx: dict):
    """Read a parsed path. ctx = {"state": {...}, "scope": {...}, "data": {...}}.

    Returns MISSING for an absent key or index. Raises PathError for an unknown
    state variable, scope variable or data root."""
    (kind, name), steps = ast
    if kind == "state":
        space, what = ctx["state"], "state variable"
    elif kind == "scope":
        space, what = ctx.get("scope", {}), "scope variable"
    else:
        space, what = ctx.get("data", {}), "data root"
    if name not in space:
        raise PathError(f"unknown {what} {name!r}")
    v = space[name]
    for typ, step in steps:
        if typ == "key":
            v = _get(v, step)
        else:
            if step[0] == "lit":
                idx = step[1]
            else:
                idx = resolve(step[1], ctx)
                if idx is MISSING:
                    return MISSING
            v = _get(v, idx)
    return v


def read(src: str, ctx: dict, strict: bool = False):
    """Value of a path string; absent values read as None unless strict."""
    v = resolve(parse_path(src), ctx)
    if v is MISSING:
        if strict:
            raise PathError(f"{src!r} has no value")
        return None
    return v


def truthy(v) -> bool:
    """Set and not empty. Numbers (also 0) and True count as set."""
    if v is MISSING or v is None or v is False:
        return False
    if isinstance(v, (str, list, dict)) and len(v) == 0:
        return False
    return True


def to_text(v) -> str:
    if v is MISSING or v is None:
        return ""
    if v is True:
        return "true"
    if v is False:
        return "false"
    if isinstance(v, float) and v.is_integer():
        return str(int(v))
    if isinstance(v, (list, dict)):
        return json.dumps(v, ensure_ascii=False)
    return str(v)


def parse_text(s: str):
    """Split a text template into literal strings and ('ref', path_ast, filters, src)."""
    parts, buf, i, n = [], [], 0, len(s)
    while i < n:
        c = s[i]
        if c == "{":
            if s[i + 1:i + 2] == "{":
                buf.append("{")
                i += 2
                continue
            j = s.find("}", i + 1)
            if j < 0:
                raise PathError(f"unclosed '{{' in text {s!r}")
            if buf:
                parts.append("".join(buf))
                buf = []
            inner = s[i + 1:j]
            pieces = inner.split("|")
            src = pieces[0].strip()
            filters = []
            for f in pieces[1:]:
                name, _, arg = f.partition(":")
                filters.append((name.strip(), arg))
            parts.append(("ref", parse_path(src), filters, src))
            i = j + 1
        elif c == "}":
            if s[i + 1:i + 2] == "}":
                buf.append("}")
                i += 2
                continue
            raise PathError(f"stray '}}' in text {s!r}; write '}}}}' for a literal brace")
        else:
            buf.append(c)
            i += 1
    if buf:
        parts.append("".join(buf))
    return parts


def check_filter(name: str, arg: str) -> str | None:
    """Error message for a filter spec, or None."""
    if name not in FILTERS:
        return f"unknown filter {name!r}"
    if name == "fixed" and not re.fullmatch(r"\d+", arg or ""):
        return "filter fixed needs a digit count, e.g. fixed:4"
    if name == "count" and arg and not re.fullmatch(r"\w+(!=|=).*", arg):
        return "filter count takes field=value or field!=value"
    return None


def apply_filter(name: str, arg: str, v):
    if name == "count":
        items = list(v.values()) if isinstance(v, dict) else v if isinstance(v, list) else []
        if not arg:
            return len(items)
        m = re.fullmatch(r"(\w+)(!=|=)(.*)", arg)
        field, op, want = m.group(1), m.group(2), m.group(3)
        return sum(1 for it in items if (to_text(_get(it, field)) == want) == (op == "="))
    if name == "fixed":
        return f"{float(v):.{int(arg)}f}"
    if name == "pct":
        return f"{float(v):.1f}%"
    if name == "on_off":
        return "on" if truthy(v) else "off"
    if name == "upper":
        return to_text(v).upper()
    if name == "lower":
        return to_text(v).lower()
    if name == "join":
        sep = arg if arg != "" else ", "
        return sep.join(to_text(x) for x in (v if isinstance(v, list) else []))
    raise PathError(f"unknown filter {name!r}")


def interpolate(s: str, ctx: dict, raw: bool = False):
    """Fill {path|filter} references. With raw, a text that is one bare {path}
    returns the value itself (used for action and Use arguments)."""
    parts = parse_text(s)
    if raw and len(parts) == 1 and isinstance(parts[0], tuple) and not parts[0][2]:
        v = resolve(parts[0][1], ctx)
        return None if v is MISSING else v
    out = []
    for p in parts:
        if isinstance(p, str):
            out.append(p)
            continue
        v = resolve(p[1], ctx)
        if v is MISSING and not p[2]:
            raise PathError(f"{p[3]!r} has no value")
        if v is MISSING:
            v = None
        for name, arg in p[2]:
            v = (interpolate(to_text(v), ctx) if truthy(v) else "") if name == "text" else apply_filter(name, arg, v)
        out.append(to_text(v))
    return "".join(out)


def _same(a, b) -> bool:
    if isinstance(a, bool) or isinstance(b, bool):
        return a is b
    return a == b


def eval_cond(c, ctx: dict) -> bool:
    """Evaluate a condition object (a bool is itself)."""
    if isinstance(c, bool):
        return c
    if not isinstance(c, dict) or not c:
        raise PathError(f"bad condition {c!r}")
    ok = True

    def operand(x):
        # a string operand that starts with $ or @ is a path, e.g. {"path": "$devFile", "eq": "@f.i"}
        return read(x, ctx) if isinstance(x, str) and x[:1] in ("$", "@") else x

    if "all" in c:
        ok = ok and all(eval_cond(x, ctx) for x in c["all"])
    if "any" in c:
        ok = ok and any(eval_cond(x, ctx) for x in c["any"])
    if "not" in c:
        ok = ok and not eval_cond(c["not"], ctx)
    if "path" in c:
        v = read(c["path"], ctx)
        if "eq" in c:
            ok = ok and _same(v, operand(c["eq"]))
        if "ne" in c:
            ok = ok and not _same(v, operand(c["ne"]))
        if "in" in c:
            ok = ok and any(_same(v, operand(x)) for x in c["in"])
        if "gt" in c:
            g = operand(c["gt"])
            ok = ok and isinstance(v, (int, float)) and not isinstance(v, bool) and v > g
        if "lt" in c:
            g = operand(c["lt"])
            ok = ok and isinstance(v, (int, float)) and not isinstance(v, bool) and v < g
        if "truthy" in c:
            ok = ok and truthy(v) == bool(c["truthy"])
    return ok


def switch_key(v) -> str:
    """Key under which a Switch looks up the value at its 'on' path."""
    if v is MISSING or v is None:
        return "null"
    return to_text(v)


# ---------------------------------------------------------------------------
# A small JSON Schema validator (the subset schema.json uses)
# ---------------------------------------------------------------------------


def _type_ok(v, t: str) -> bool:
    if t == "object":
        return isinstance(v, dict)
    if t == "array":
        return isinstance(v, list)
    if t == "string":
        return isinstance(v, str)
    if t == "boolean":
        return isinstance(v, bool)
    if t == "null":
        return v is None
    if t == "integer":
        return isinstance(v, int) and not isinstance(v, bool)
    if t == "number":
        return isinstance(v, (int, float)) and not isinstance(v, bool)
    return True


def schema_validate(value, schema: dict, root: dict, ptr: str = "") -> list[str]:
    """Return messages 'ptr: problem'. Handles $ref, type, enum, const, pattern,
    required, properties, additionalProperties, items, minProperties, propertyNames."""
    errs: list[str] = []
    if "$ref" in schema:
        ref = schema["$ref"]
        if not ref.startswith("#/"):
            return [f"{ptr}: unsupported $ref {ref}"]
        target = root
        for part in ref[2:].split("/"):
            target = target[part]
        return schema_validate(value, target, root, ptr)
    where = ptr
    t = schema.get("type")
    if t is not None:
        types = t if isinstance(t, list) else [t]
        if not any(_type_ok(value, x) for x in types):
            return [f"{where}: expected {' or '.join(types)}, got {type(value).__name__}"]
    if "const" in schema and not _same(value, schema["const"]):
        errs.append(f"{where}: must be {schema['const']!r}")
    if "enum" in schema and not any(_same(value, x) for x in schema["enum"]):
        shown = ", ".join(json.dumps(x) for x in schema["enum"])
        errs.append(f"{where}: {json.dumps(value)} is not one of {shown}")
    if isinstance(value, str) and "pattern" in schema and not re.search(schema["pattern"], value):
        errs.append(f"{where}: {value!r} does not match {schema['pattern']}")
    if isinstance(value, dict):
        if "minProperties" in schema and len(value) < schema["minProperties"]:
            errs.append(f"{where}: needs at least {schema['minProperties']} key(s)")
        for k in schema.get("required", []):
            if k not in value:
                errs.append(f"{where}: missing required key {k!r}")
        props = schema.get("properties", {})
        addl = schema.get("additionalProperties", True)
        if "propertyNames" in schema:
            for k in value:
                errs += schema_validate(k, schema["propertyNames"], root, f"{ptr}/{k}")
        for k, v in value.items():
            if k in props:
                errs += schema_validate(v, props[k], root, f"{ptr}/{k}")
            elif addl is False:
                errs.append(f"{ptr}: unexpected key {k!r}")
            elif isinstance(addl, dict):
                errs += schema_validate(v, addl, root, f"{ptr}/{k}")
    if isinstance(value, list) and "items" in schema:
        for i, v in enumerate(value):
            errs += schema_validate(v, schema["items"], root, f"{ptr}/{i}")
    return errs


# ---------------------------------------------------------------------------
# Loading
# ---------------------------------------------------------------------------


class Report:
    def __init__(self) -> None:
        self.errors: list[str] = []
        self.warnings: list[str] = []
        self.summary: dict = {}

    def error(self, msg: str) -> None:
        self.errors.append(msg)

    def warn(self, msg: str) -> None:
        self.warnings.append(msg)


def load_json(path: Path, rep: Report, label: str):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        rep.error(f"{label}: file is missing")
    except json.JSONDecodeError as exc:
        rep.error(f"{label}: not valid JSON ({exc.msg} at line {exc.lineno} column {exc.colno})")
    except UnicodeDecodeError as exc:
        rep.error(f"{label}: not valid UTF-8 ({exc})")
    return None


def model_dirs(base: Path | None = None) -> list[Path]:
    """Every model: a folder under design/mockup with a mockup.json. v1 comes first."""
    base = Path(base) if base is not None else MOCKUP
    found = sorted(p.parent for p in base.glob("*/mockup.json"))
    return sorted(found, key=lambda d: (d.name != V1_FOLDER, d.name))


def page_stem(folder: str) -> str:
    """Name of the page and the pictures of a model folder: mockup for v1, else the folder."""
    return "mockup" if folder == V1_FOLDER else folder


def default_out(model_dir: Path) -> Path:
    """mockup.html for v1, <folder>.html next to it for the other models."""
    return Path(model_dir).parent / f"{page_stem(Path(model_dir).name)}.html"


def canonical(rel: str, own: str = "", siblings: frozenset | set = frozenset()) -> str | None:
    """The path of a listed file as the model conventions see it: what follows the last
    `model/` or `<model>/` folder, so ../model/data/x.json and data/x.json both start with
    data/. None when the path leaves the mockup folder or is empty."""
    parts = [p for p in posixpath.normpath(rel.replace("\\", "/")).split("/") if p not in ("", ".")]
    names = {V1_FOLDER, own, *siblings} - {""}
    dirs = parts[:-1]
    cut = max((i for i, p in enumerate(dirs) if p in names), default=-1)
    if cut >= 0:
        parts = parts[cut + 1:]
    elif parts and parts[0] == "..":
        while parts and parts[0] == "..":
            parts.pop(0)
        if len(parts) > 1:
            parts.pop(0)  # the sibling folder the path goes through
    if not parts or ".." in parts:
        return None
    return "/".join(parts)


def file_role(rel: str, own: str = "", siblings: frozenset | set = frozenset()) -> str | None:
    rel = canonical(rel, own, siblings) or ""
    if rel == "mockup.json":
        return "mockupFile"
    if rel == "tokens.json":
        return "tokensFile"
    if rel == "icons.json":
        return "iconsFile"
    if rel == "state.json":
        return "stateFile"
    if rel.startswith("data/"):
        return "dataFile"
    if rel.startswith("screens/") or rel.startswith("documents/"):
        return "screenFile"
    return None


class Model:
    """The loaded files with the lookup tables the checks need."""

    def __init__(self, directory: Path, root: Path = ROOT) -> None:
        self.dir = Path(directory)
        self.root = Path(root)
        self.rep = Report()
        self.catalog: dict = {}
        self.schema: dict = {}
        self.mockup: dict = {}
        self.files: dict[str, object] = {}
        self.order: list[str] = []
        self.state: dict = {}
        self.tokens: dict | None = None
        self.icons: set[str] | None = None
        self.data_roots: dict[str, str] = {}
        self.templates: dict[str, dict] = {}  # "file.name" -> {"node", "file", "rel"}
        self.params: dict[str, list[str]] = {}
        parent = self.dir.parent
        self.siblings = frozenset(d.name for d in parent.iterdir() if (d / "mockup.json").is_file()) if parent.is_dir() else frozenset()
        self.canon: dict[str, str] = {}  # listed path -> path after the last model/ or <model>/ folder
        self.single: dict[str, str] = {}  # tokens.json, icons.json, state.json -> the listed path

    def role(self, rel: str) -> str | None:
        return file_role(rel, self.dir.name, self.siblings)

    def canon_of(self, rel: str) -> str:
        return self.canon.get(rel) or rel

    # -- loading ------------------------------------------------------------
    def load(self) -> bool:
        rep = self.rep
        cat = load_json(CATALOG_FILE, rep, "catalog.json")
        sch = load_json(SCHEMA_FILE, rep, "schema.json")
        if cat is None or sch is None:
            return False
        self.catalog, self.schema = cat, sch
        for e in schema_validate(cat, {"$ref": "#/$defs/catalogFile"}, sch):
            rep.error(f"catalog.json{e}")
        mock = load_json(self.dir / "mockup.json", rep, "mockup.json")
        if mock is None:
            return False
        self.mockup = mock
        self.files["mockup.json"] = mock
        self._validate("mockup.json", mock)
        listed = mock.get("files", []) if isinstance(mock, dict) else []
        seen_paths: dict[Path, str] = {}
        for rel in listed:
            if not isinstance(rel, str):
                continue
            self.order.append(rel)
            canon = canonical(rel, self.dir.name, self.siblings)
            role = self.role(rel)
            if canon is None or role is None or role == "mockupFile":
                rep.error(f"{rel}: not a known model file (use tokens, icons, state, data/, screens/ or documents/)")
                continue
            self.canon[rel] = canon
            where = (self.dir / rel).resolve()
            if not where.is_relative_to(self.dir.parent.resolve()):
                rep.error(f"{rel}: the path leaves the mockup folder")
                continue
            if where in seen_paths:
                rep.error(f"{rel}: the same file as {seen_paths[where]}, listed twice")
                continue
            seen_paths[where] = rel
            if canon in ("tokens.json", "icons.json", "state.json"):
                if canon in self.single:
                    rep.error(f"{rel}: a model has one {canon}, and {self.single[canon]} is listed as well")
                    continue
                self.single[canon] = rel
            data = load_json(self.dir / rel, rep, rel)
            if data is None:
                continue
            self.files[rel] = data
            self._validate(rel, data)
        known = set(seen_paths) | {(self.dir / "mockup.json").resolve()}
        for p in sorted(self.dir.rglob("*.json")):
            if p.resolve() not in known:
                rep.warn(f"{p.relative_to(self.dir).as_posix()}: not listed in mockup.json files, so it is ignored")
        self._tables()
        return True

    def _validate(self, rel: str, data) -> None:
        role = self.role(rel)
        if role is None or not isinstance(data, dict):
            if not isinstance(data, dict):
                self.rep.error(f"{rel}: top level must be an object")
            return
        declared = data.get("$schema")
        if isinstance(declared, str) and "#/$defs/" in declared:
            want = declared.rsplit("#/$defs/", 1)[1]
            if want != role:
                self.rep.error(f"{rel}: $schema says {want} but the file is a {role}")
        for e in schema_validate(data, {"$ref": f"#/$defs/{role}"}, self.schema):
            self.rep.error(f"{rel}{e}")

    # -- lookup tables --------------------------------------------------------
    def _tables(self) -> None:
        rep = self.rep
        st = self.files.get(self.single.get("state.json", ""))
        if isinstance(st, dict) and isinstance(st.get("variables"), dict):
            self.state = st["variables"]
            for name, var in self.state.items():
                if isinstance(var, dict) and "values" in var and "default" in var:
                    d = var["default"]
                    if var.get("type") != "list" and not any(_same(d, x) for x in var["values"]):
                        rep.error(f"state.json: variable {name!r} default {d!r} is not in its values")
        tok = self.files.get(self.single.get("tokens.json", ""))
        if isinstance(tok, dict):
            self.tokens = tok
        ic = self.files.get(self.single.get("icons.json", ""))
        if isinstance(ic, dict) and isinstance(ic.get("icons"), dict):
            self.icons = set(ic["icons"])
        for rel in self.order:
            data = self.files.get(rel)
            role = self.role(rel)
            if not isinstance(data, dict):
                continue
            if role == "dataFile":
                for key in data:
                    if key in DATA_META:
                        continue
                    if key in self.data_roots:
                        rep.error(f"{rel}: data root {key!r} is also defined in {self.data_roots[key]}")
                    else:
                        self.data_roots[key] = rel
                self._check_real(rel, data, rel)
            elif role == "screenFile":
                fid = data.get("id")
                if not isinstance(fid, str):
                    continue
                params = data.get("params") if isinstance(data.get("params"), dict) else {}
                for name, node in (data.get("templates") or {}).items():
                    full = f"{fid}.{name}"
                    if full in self.templates:
                        rep.error(f"{rel}: template {full} is also defined in {self.templates[full]['rel']}")
                        continue
                    self.templates[full] = {"node": node, "file": data, "rel": rel}
                    if name in params:
                        self.params[full] = list(params[name])
                for name in params:
                    if name not in (data.get("templates") or {}):
                        rep.error(f"{rel}: params names template {name!r} that does not exist")

    def _check_real(self, rel: str, v, ptr: str) -> None:
        if isinstance(v, dict):
            for k, x in v.items():
                if k == "real" and isinstance(x, dict):
                    for e in schema_validate(x, {"$ref": "#/$defs/real"}, self.schema):
                        self.rep.error(f"{rel}{ptr[len(rel):]}/real{e}")
                else:
                    self._check_real(rel, x, f"{ptr}/{k}")
        elif isinstance(v, list):
            for i, x in enumerate(v):
                self._check_real(rel, x, f"{ptr}/{i}")

    def data_ctx(self) -> dict:
        return {"state": {k: v.get("default") for k, v in self.state.items() if isinstance(v, dict)}}


# ---------------------------------------------------------------------------
# Checks
# ---------------------------------------------------------------------------


class Ctx:
    """Where the walker is: file, template, pointer, scope names, origin and plan."""

    def __init__(self, rel, template, ptr, scope, origin, plan, in_repeat=False):
        self.rel, self.template, self.ptr = rel, template, ptr
        self.scope, self.origin, self.plan, self.in_repeat = scope, origin, plan, in_repeat

    def copy(self, **kw) -> "Ctx":
        c = Ctx(self.rel, self.template, self.ptr, self.scope, self.origin, self.plan, self.in_repeat)
        for k, v in kw.items():
            setattr(c, k, v)
        return c


def _scan(obj, fn) -> None:
    if isinstance(obj, dict):
        fn(obj)
        for v in obj.values():
            _scan(v, fn)
    elif isinstance(obj, list):
        for v in obj:
            _scan(v, fn)


class Checker:
    def __init__(self, model: Model) -> None:
        self.m = model
        self.rep = model.rep
        self.comps = model.catalog.get("components", {})
        self.actions = model.catalog.get("actions", {})
        self.ids: dict[str, str] = {}
        self.uses: dict[str, set[str]] = {}  # full template -> arg names used anywhere
        self.dialog_args: dict[str, set[str]] = {}
        self.dialog_ids: set[str] = set()
        self.edges: dict[str, set[str]] = {}
        self.cur_template = ""
        self.counts = {"types": {}, "origin": {}, "status": {}, "phase": {}, "nodes": 0}
        self.planned: list[dict] = []
        self.button_variants = self._variants()

    def _variants(self) -> set[str] | None:
        doc = self.comps.get("Button", {}).get("doc", "")
        m = re.search(r"Variants?:\s*([^.]*)\.", doc)
        if not m:
            return None
        return {w.strip() for w in m.group(1).split(",") if w.strip()}

    # -- helpers -------------------------------------------------------------
    def err(self, c: Ctx, node, msg: str) -> None:
        label = ""
        if isinstance(node, dict):
            label = f" ({node.get('id') or node.get('type')})"
        self.rep.error(f"{c.rel}#{c.ptr}{label}: {msg}")

    def warn(self, c: Ctx, node, msg: str) -> None:
        label = ""
        if isinstance(node, dict):
            label = f" ({node.get('id') or node.get('type')})"
        self.rep.warn(f"{c.rel}#{c.ptr}{label}: {msg}")

    def state_var(self, name: str):
        v = self.m.state.get(name)
        return v if isinstance(v, dict) else None

    def path_ok(self, src, c: Ctx, node, extra=()) -> bool | None:
        """Check a path string. Returns True when it reads data, False when not,
        None when it is broken (an error was recorded)."""
        try:
            ast = parse_path(src)
        except PathError as exc:
            self.err(c, node, str(exc))
            return None
        return self.ast_ok(ast, src, c, node, extra)

    def ast_ok(self, ast, src, c: Ctx, node, extra=()) -> bool | None:
        (kind, name), steps = ast
        reads = False
        ok = True
        if kind == "state":
            if name not in self.m.state:
                self.err(c, node, f"path {src!r} reads state variable ${name} that is not in state.json")
                ok = False
        elif kind == "scope":
            if name not in c.scope and name not in extra:
                known = ", ".join("@" + s for s in sorted(c.scope | set(extra))) or "none"
                self.err(c, node, f"path {src!r} reads @{name}, which is not in scope here (in scope: {known})")
                ok = False
        else:
            reads = True
            if name not in self.m.data_roots:
                roots = ", ".join(sorted(self.m.data_roots)) or "none"
                self.err(c, node, f"path {src!r} starts at unknown data root {name!r} (roots: {roots})")
                ok = False
        for typ, step in steps:
            if typ == "index" and step[0] == "path":
                sub = self.ast_ok(step[1], src, c, node, extra)
                if sub is None:
                    ok = False
                elif sub:
                    reads = True
        return reads if ok else None

    def text_ok(self, s: str, c: Ctx, node, extra=()) -> bool:
        """Check a text with {path|filter}; returns True when it reads data."""
        try:
            parts = parse_text(s)
        except PathError as exc:
            self.err(c, node, str(exc))
            return False
        reads = False
        for p in parts:
            if isinstance(p, str):
                continue
            r = self.ast_ok(p[1], p[3], c, node, extra)
            if r:
                reads = True
            for name, arg in p[2]:
                msg = check_filter(name, arg)
                if msg:
                    self.err(c, node, f"{msg} in {{{p[3]}}}")
        return reads

    def cond_ok(self, cond, c: Ctx, node, extra=()) -> bool:
        """Check a condition; returns True when it reads data."""
        if isinstance(cond, bool):
            return False
        if not isinstance(cond, dict):
            self.err(c, node, f"condition must be an object, got {type(cond).__name__}")
            return False
        reads = False
        has_leaf = any(k in cond for k in ("eq", "ne", "in", "gt", "lt", "truthy"))
        if has_leaf and "path" not in cond:
            self.err(c, node, f"condition {cond!r} compares without a 'path'")
        if "path" in cond:
            if not has_leaf:
                self.err(c, node, f"condition on {cond['path']!r} has no comparison (eq, ne, in, gt, lt or truthy)")
            r = self.path_ok(cond["path"], c, node, extra) if isinstance(cond["path"], str) else None
            if r:
                reads = True
        for key in ("eq", "ne", "gt", "lt"):
            if isinstance(cond.get(key), str) and cond[key][:1] in ("$", "@"):
                r = self.path_ok(cond[key], c, node, extra)
                reads = reads or bool(r)
        if isinstance(cond.get("in"), list):
            for x in cond["in"]:
                if isinstance(x, str) and x[:1] in ("$", "@"):
                    reads = bool(self.path_ok(x, c, node, extra)) or reads
        for key in ("all", "any"):
            if key in cond:
                if not isinstance(cond[key], list):
                    self.err(c, node, f"condition '{key}' must be a list")
                else:
                    for sub in cond[key]:
                        reads |= self.cond_ok(sub, c, node, extra)
        if "not" in cond:
            reads |= self.cond_ok(cond["not"], c, node, extra)
        for k in cond:
            if k not in {"path", "eq", "ne", "in", "gt", "lt", "truthy", "all", "any", "not"}:
                self.err(c, node, f"condition has unknown key {k!r}")
        return reads

    # -- actions -------------------------------------------------------------
    def value_arg(self, v, c: Ctx, node, extra=()) -> None:
        if isinstance(v, str):
            if v[:1] in ("$", "@"):
                self.path_ok(v, c, node, extra)
            elif "{" in v or "}" in v:
                self.text_ok(v, c, node, extra)
        elif isinstance(v, dict):
            for x in v.values():
                self.value_arg(x, c, node, extra)
        elif isinstance(v, list):
            for x in v:
                self.value_arg(x, c, node, extra)

    def state_target(self, src, c: Ctx, node, extra, action: str):
        """Check the 'state' argument of set/toggle; returns (var, has_steps)."""
        if not isinstance(src, str):
            self.err(c, node, f"action {action}: 'state' must be a string")
            return None, False
        text = src if src.startswith("$") else "$" + src
        try:
            ast = parse_path(text)
        except PathError as exc:
            self.err(c, node, f"action {action}: {exc}")
            return None, False
        if self.ast_ok(ast, src, c, node, extra) is None:
            return None, False
        return self.state_var(ast[0][1]), bool(ast[1])

    def actions_ok(self, acts, c: Ctx, node, extra=()) -> None:
        if not isinstance(acts, list):
            self.err(c, node, "an action list must be an array")
            return
        for i, a in enumerate(acts):
            if not isinstance(a, dict) or "do" not in a:
                self.err(c, node, f"action {i}: needs a 'do'")
                continue
            do = a["do"]
            spec = self.actions.get(do)
            if spec is None:
                self.err(c, node, f"action {i}: unknown action {do!r}")
                continue
            if "when" in a:
                self.cond_ok(a["when"], c, node, extra)
            allowed = set(spec.get("args", {}))
            for k in a:
                if k not in allowed and k not in ("do", "when"):
                    self.err(c, node, f"action {do}: unexpected argument {k!r} (allowed: {', '.join(sorted(allowed)) or 'none'})")
            optional = {("dialog", "args"), ("simulate", "text")}
            for k in allowed:
                if k not in a and (do, k) not in optional:
                    self.err(c, node, f"action {do}: missing argument {k!r}")
            if do == "go" and "view" in a:
                view = a["view"]
                values = (self.state_var("view") or {}).get("values")
                if isinstance(view, int) and values is not None and view not in values:
                    self.err(c, node, f"action go: view {view} is not in state.view.values {values}")
                elif isinstance(view, str):
                    self.value_arg(view, c, node, extra)
            elif do in ("set", "toggle"):
                var, steps = self.state_target(a.get("state"), c, node, extra, do)
                if "value" in a:
                    self.value_arg(a["value"], c, node, extra)
                    val = a["value"]
                    if (var is not None and not steps and "values" in var
                            and not isinstance(val, (dict, list))
                            and not (isinstance(val, str) and (val[:1] in "$@" or "{" in val))
                            and not any(_same(val, x) for x in var["values"])):
                        self.err(c, node, f"action set: {val!r} is not in the values of state variable {a['state']!r}: {var['values']}")
            elif do == "dialog":
                did = a.get("id")
                if isinstance(did, str) and not any(x in did for x in "{$@"):
                    self.dialog_ids.add(did)
                    if f"dialogs.{did}" not in self.m.templates:
                        self.err(c, node, f"action dialog: template dialogs.{did} does not exist")
                    self.dialog_args.setdefault(did, set()).update((a.get("args") or {}).keys())
                if "args" in a:
                    if not isinstance(a["args"], dict):
                        self.err(c, node, "action dialog: 'args' must be an object")
                    else:
                        self.value_arg(a["args"], c, node, extra)
            elif do == "show":
                if isinstance(a.get("panel"), str):
                    self.value_arg(a["panel"], c, node, extra)
            elif do in ("open", "close"):
                doc = a.get("doc")
                if isinstance(doc, str):
                    if any(x in doc for x in "{$@"):
                        self.value_arg(doc, c, node, extra)
                    else:
                        known = (self.state_var("doc") or {}).get("values")
                        if known is not None and doc not in known:
                            self.warn(c, node, f"action {do}: document {doc!r} is not in state.doc.values")
            elif do in ("toast", "simulate"):
                for k in ("text", "effect"):
                    if isinstance(a.get(k), str):
                        self.text_ok(a[k], c, node, extra)
            elif do == "focus" and isinstance(a.get("id"), str):
                if not c.rel.startswith(".."):  # a file shared from another model may name ids only that model has
                    self.focus_ids.append((a["id"], c.rel, c.ptr))

    # -- props ---------------------------------------------------------------
    def tone_ok(self, kind: str, v: str, c: Ctx, node) -> None:
        tok = self.m.tokens
        if not isinstance(tok, dict) or not isinstance(v, str) or "{" in v:
            return
        names = set((tok.get("tones") or {})) | set((tok.get("colors") or {}))
        if kind == "color":
            names |= set(tok.get("kinds") or {})
        if v.startswith("#"):
            return
        if v not in names:
            self.err(c, node, f"{kind} {v!r} is not in tokens.json ({', '.join(sorted(names))})")

    def prop_ok(self, key: str, spec: str, val, c: Ctx, node, extra) -> bool:
        """Check one prop; returns True when it reads data."""
        reads = False
        scalar = {"text", "string", "int", "number", "bool", "icon", "tone", "color"}
        if isinstance(val, str) and spec in scalar and ("{" in val or "}" in val):
            return self.text_ok(val, c, node, extra)
        if spec in ("text", "string", "icon", "tone", "color"):
            if not isinstance(val, str):
                self.err(c, node, f"prop {key}: expected text, got {json.dumps(val)}")
            elif spec == "icon":
                if self.m.icons is not None and val not in self.m.icons:
                    self.err(c, node, f"prop {key}: icon {val!r} is not in icons.json")
            elif spec in ("tone", "color"):
                self.tone_ok(spec, val, c, node)
        elif spec == "int":
            if not (isinstance(val, int) and not isinstance(val, bool)):
                self.err(c, node, f"prop {key}: expected an integer, got {json.dumps(val)}")
        elif spec == "number":
            if not (isinstance(val, (int, float)) and not isinstance(val, bool)):
                self.err(c, node, f"prop {key}: expected a number, got {json.dumps(val)}")
        elif spec == "bool":
            if not isinstance(val, bool):
                self.err(c, node, f"prop {key}: expected true or false, got {json.dumps(val)}")
        elif spec == "path":
            if not isinstance(val, str):
                self.err(c, node, f"prop {key}: expected a path string, got {json.dumps(val)}")
            else:
                r = self.path_ok(val, c, node, extra)
                reads = bool(r)
        elif spec == "cond":
            reads = self.cond_ok(val, c, node, extra)
        elif spec == "actions":
            self.actions_ok(val, c, node, extra)
        elif spec == "list":
            if not isinstance(val, list):
                self.err(c, node, f"prop {key}: expected a list, got {json.dumps(val)[:40]}")
            else:
                reads = self.leaf_texts(val, c, node, extra)
        elif spec == "object":
            if not isinstance(val, dict):
                self.err(c, node, f"prop {key}: expected an object, got {json.dumps(val)[:40]}")
            else:
                reads = self.leaf_texts(val, c, node, extra)
        elif spec in ("nodes", "any"):
            pass
        return reads

    def leaf_texts(self, v, c: Ctx, node, extra) -> bool:
        """Check text templates and nested conditions inside list and object props."""
        reads = False
        if isinstance(v, str):
            if re.fullmatch(r"[$@][\w.\[\]'\"$@-]*", v):
                reads = bool(self.path_ok(v, c, node, extra))  # a path in a list or object prop
            elif "{" in v or "}" in v:
                reads = self.text_ok(v, c, node, extra)
        elif isinstance(v, list):
            for x in v:
                reads |= self.leaf_texts(x, c, node, extra)
        elif isinstance(v, dict):
            for k, x in v.items():
                if k in ("when", "where") and isinstance(x, dict):
                    reads |= self.cond_ok(x, c, node, extra)
                elif k in ("do",):
                    pass
                else:
                    reads |= self.leaf_texts(x, c, node, extra)
        return reads

    # -- nodes ---------------------------------------------------------------
    def node(self, n, c: Ctx) -> None:
        if not isinstance(n, dict):
            self.err(c, None, "a node must be an object")
            return
        self.counts["nodes"] += 1
        typ = n.get("type")
        # effective origin and plan
        if "origin" in n:
            c = c.copy(origin=n["origin"])
        own_plan = n.get("plan") if isinstance(n.get("plan"), dict) else None
        if own_plan:
            c = c.copy(plan=own_plan)
        self.count(typ, c)
        if own_plan and own_plan.get("status") == "planned":
            self.planned.append({
                "id": n.get("id") or f"{c.rel}#{c.ptr}", "type": typ,
                "phase": own_plan.get("phase", "none"), "pulse": own_plan.get("pulse", ""),
                "target": own_plan.get("target", ""), "file": c.rel,
            })
        nid = n.get("id")
        if isinstance(nid, str):
            if not c.in_repeat:
                if nid in self.ids:
                    self.err(c, n, f"id {nid!r} is also used at {self.ids[nid]}")
                else:
                    self.ids[nid] = f"{c.rel}#{c.ptr}"
        elif "on" in n and not c.in_repeat and typ not in ("Use", "Switch", "Repeat"):
            self.warn(c, n, "interactive node outside a Repeat has no id")
        comp = self.comps.get(typ) if isinstance(typ, str) else None
        if comp is None:
            self.err(c, n, f"unknown component type {typ!r}")
            self.walk_children(n, c, None, extra_scope=set())
            return
        props = n.get("props", {})
        if not isinstance(props, dict):
            self.err(c, n, "props must be an object")
            props = {}
        spec = comp.get("props", {})
        reads = False
        # a node with an 'as' prop (Table, Repeat) names its item for its own props and actions
        as_name = props.get("as") if isinstance(props.get("as"), str) else None
        if typ == "Repeat":
            as_name = props.get("as") if isinstance(props.get("as"), str) else None
        node_scope_extra: set[str] = set()
        if typ != "Repeat":
            # Table and ProjectMap name the item they draw (as, probeAs) for their own props and actions
            for key in ("as", "probeAs"):
                nm = props.get(key)
                if isinstance(nm, str) and _IDENT.fullmatch(nm):
                    node_scope_extra |= {nm, nm + "_i"}
        cc = c.copy(scope=c.scope | node_scope_extra) if node_scope_extra else c
        for key, val in props.items():
            if key not in spec:
                self.err(c, n, f"prop {key!r} is not listed for {typ} in catalog.json (listed: {', '.join(spec) or 'none'})")
                continue
            extra = IMPLICIT_SCOPE.get((typ, key), ())
            if typ == "Repeat" and key == "where":
                scope = c.scope | ({as_name, as_name + "_i"} if as_name else set())
                r = self.prop_ok(key, spec[key], val, c.copy(scope=scope), n, extra)
            elif typ == "Use" and key == "args":
                r = False
                if isinstance(val, dict):
                    self.value_arg(val, c, n)
                    r = self.args_read(val, c, n)
            else:
                r = self.prop_ok(key, spec[key], val, cc, n, extra)
            reads |= bool(r)
        if typ == "Button" and self.button_variants and isinstance(props.get("variant"), str):
            v = props["variant"]
            if "{" not in v and v not in self.button_variants:
                self.err(c, n, f"Button variant {v!r} is not one of {', '.join(sorted(self.button_variants))}")
        if "when" in n:
            reads |= self.cond_ok(n["when"], c, n)
        if "on" in n:
            if not comp.get("actions"):
                self.err(c, n, f"{typ} does not take actions ('on'); catalog.json lists none")
            on = n["on"]
            if isinstance(on, dict):
                for ev, acts in on.items():
                    extra = IMPLICIT_SCOPE.get((typ, "on"), ())
                    self.actions_ok(acts, cc, n, extra)
        # structural fields
        for field, label in (("slots", "slots"), ("cases", "cases"), ("template", "template")):
            if field in n and not comp.get(field):
                self.err(c, n, f"{typ} does not allow '{label}' (catalog.json)")
        if "default" in n and not comp.get("cases"):
            self.err(c, n, f"{typ} does not allow 'default'")
        if "children" in n and not comp.get("children"):
            self.err(c, n, f"{typ} does not take 'children' (catalog.json lists none); use a slot or a Stack")
        slots = n.get("slots") if isinstance(n.get("slots"), dict) else {}
        for sname in slots:
            if comp.get("slots") and sname not in comp["slots"]:
                self.err(c, n, f"{typ} has no slot {sname!r} (slots: {', '.join(comp['slots'])})")
        # reading data needs an origin
        if reads and c.origin in (None, "static"):
            what = "no origin" if c.origin is None else "origin static"
            self.err(c, n, f"reads data but has {what}; set 'origin' on this node or an ancestor")
        if typ == "Switch":
            self.switch_ok(n, c, props)
        elif typ == "Repeat":
            if not isinstance(n.get("template"), list):
                self.err(c, n, "Repeat needs a 'template' list")
            for need in ("over", "as"):
                if need not in props:
                    self.err(c, n, f"Repeat needs prop {need!r}")
            if as_name and not _IDENT.fullmatch(as_name):
                self.err(c, n, f"Repeat 'as' {as_name!r} is not a plain name")
        elif typ == "Use":
            self.use_ok(n, c, props)
        self.walk_children(n, c, comp, extra_scope=set(), as_name=as_name)

    def args_read(self, args: dict, c: Ctx, n) -> bool:
        reads = False

        def one(v):
            nonlocal reads
            if isinstance(v, str):
                if v[:1] in ("$", "@"):
                    try:
                        ast = parse_path(v)
                    except PathError:
                        return
                    if ast[0][0] == "data":
                        reads = True
                elif "{" in v:
                    try:
                        for p in parse_text(v):
                            if isinstance(p, tuple) and p[1][0][0] == "data":
                                reads = True
                    except PathError:
                        pass
            elif isinstance(v, dict):
                for x in v.values():
                    one(x)
            elif isinstance(v, list):
                for x in v:
                    one(x)
        one(args)
        return reads

    def switch_ok(self, n, c: Ctx, props) -> None:
        cases = n.get("cases")
        if not isinstance(cases, dict):
            self.err(c, n, "Switch needs 'cases'")
            return
        if "on" not in props:
            self.err(c, n, "Switch needs prop 'on'")
            return
        src = props["on"]
        if isinstance(src, str) and re.fullmatch(r"\$\w+", src):
            var = self.state_var(src[1:])
            if var and "values" in var:
                allowed = {to_text(x) for x in var["values"]}
                for k in cases:
                    if k not in allowed:
                        self.err(c, n, f"case {k!r} is not among the values of {src}: {sorted(allowed)}")

    def use_ok(self, n, c: Ctx, props) -> None:
        name = props.get("template")
        args = props.get("args") if isinstance(props.get("args"), dict) else {}
        if not isinstance(name, str):
            self.err(c, n, "Use needs prop 'template'")
            return
        if "{" in name:
            self.err(c, n, "Use template must be a plain name (file.template)")
            return
        if name not in self.m.templates:
            near = [t for t in self.m.templates if t.split(".")[-1] == name.split(".")[-1]]
            hint = f"; did you mean {', '.join(near)}?" if near else ""
            self.err(c, n, f"template {name!r} does not exist{hint}")
            return
        self.edges.setdefault(c.template, set()).add(name)
        declared = self.m.params.get(name)
        file_id = name.split(".")[0]
        if declared is not None and file_id != "dialogs":
            missing = [p for p in declared if p not in args]
            extra = [a for a in args if a not in declared]
            if missing:
                self.err(c, n, f"Use {name}: missing args {missing} (params: {declared})")
            if extra:
                self.err(c, n, f"Use {name}: unexpected args {extra} (params: {declared})")

    def walk_children(self, n, c: Ctx, comp, extra_scope, as_name=None) -> None:
        for i, ch in enumerate(n.get("children", []) if isinstance(n.get("children"), list) else []):
            self.node(ch, c.copy(ptr=f"{c.ptr}/children/{i}"))
        slots = n.get("slots")
        if isinstance(slots, dict):
            for sname, lst in slots.items():
                if isinstance(lst, list):
                    for i, ch in enumerate(lst):
                        self.node(ch, c.copy(ptr=f"{c.ptr}/slots/{sname}/{i}"))
        cases = n.get("cases")
        if isinstance(cases, dict):
            for k, lst in cases.items():
                if isinstance(lst, list):
                    for i, ch in enumerate(lst):
                        self.node(ch, c.copy(ptr=f"{c.ptr}/cases/{k}/{i}"))
        for key in ("default", "template"):
            lst = n.get(key)
            if isinstance(lst, list):
                scope = c.scope
                in_rep = c.in_repeat
                if key == "template" and n.get("type") == "Repeat":
                    in_rep = True
                    if as_name:
                        scope = scope | {as_name, as_name + "_i"}
                for i, ch in enumerate(lst):
                    self.node(ch, c.copy(ptr=f"{c.ptr}/{key}/{i}", scope=scope, in_repeat=in_rep))

    def count(self, typ, c: Ctx) -> None:
        t = self.counts
        t["types"][str(typ)] = t["types"].get(str(typ), 0) + 1
        o = c.origin or "none"
        t["origin"][o] = t["origin"].get(o, 0) + 1
        st = (c.plan or {}).get("status", "none")
        t["status"][st] = t["status"].get(st, 0) + 1
        ph = (c.plan or {}).get("phase", "none")
        t["phase"][ph] = t["phase"].get(ph, 0) + 1

    # -- whole model -----------------------------------------------------------
    def prescan(self) -> None:
        """Collect Use argument names and dialog arguments across all templates."""
        for full, t in self.m.templates.items():
            def see(d):
                if d.get("type") == "Use" and isinstance(d.get("props"), dict):
                    tpl = d["props"].get("template")
                    if isinstance(tpl, str):
                        args = d["props"].get("args")
                        self.uses.setdefault(tpl, set()).update(args.keys() if isinstance(args, dict) else [])
                if d.get("do") == "dialog" and isinstance(d.get("id"), str):
                    self.dialog_args.setdefault(d["id"], set()).update((d.get("args") or {}).keys()
                                                                      if isinstance(d.get("args"), dict) else [])
            _scan(t["node"], see)
        _scan(self.m.mockup.get("keys", []), lambda d: d.get("do") == "dialog" and isinstance(d.get("id"), str)
              and self.dialog_args.setdefault(d["id"], set()).update(
                  (d.get("args") or {}).keys() if isinstance(d.get("args"), dict) else []))

    def run(self) -> None:
        m, rep = self.m, self.rep
        self.focus_ids: list = []
        self.prescan()
        root = m.mockup.get("root")
        if isinstance(root, str) and root not in m.templates:
            rep.error(f"mockup.json: root template {root!r} does not exist")
        for full, t in m.templates.items():
            rel, file = t["rel"], t["file"]
            name = full.split(".", 1)[1]
            if full in m.params:
                scope = set(m.params[full])
            else:
                scope = set(self.uses.get(full, set()))
            if file.get("id") == "dialogs":
                scope = set(scope)
                scope |= self.dialog_args.get(name, set())
            self.cur_template = full
            c = Ctx(rel, full, f"/templates/{name}", scope, file.get("origin"), file.get("plan"))
            if not isinstance(file.get("plan"), dict):
                rep.error(f"{rel}: screen file has no plan")
            self.node(t["node"], c)
        self.keys_and_shots()
        self.source_hash()
        self.reachability()
        for fid, rel, ptr in self.focus_ids:
            if fid not in self.ids:
                rep.warn(f"{rel}#{ptr}: action focus names id {fid!r}, which no node has")

    ORIGIN_NAMES = ("recorded", "computed", "declared", "simulated", "absent", "static")

    def origins_config(self) -> None:
        """Manifest 'origins': words (badge text) must name real origins and be non-empty text."""
        o = self.m.mockup.get("origins")
        if not isinstance(o, dict):
            return
        words = o.get("words")
        if isinstance(words, dict):
            for k, v in words.items():
                if k not in self.ORIGIN_NAMES:
                    self.rep.error(f"mockup.json#/origins/words: '{k}' is not an origin ({', '.join(self.ORIGIN_NAMES)})")
                elif not isinstance(v, str) or not v.strip():
                    self.rep.error(f"mockup.json#/origins/words/{k}: the badge text must not be empty")

    def keys_and_shots(self) -> None:
        m, rep = self.m, self.rep
        c = Ctx("mockup.json", "", "/keys", set(), None, None)
        for i, k in enumerate(m.mockup.get("keys", []) if isinstance(m.mockup.get("keys"), list) else []):
            if isinstance(k, dict) and isinstance(k.get("do"), list):
                self.actions_ok(k["do"], c.copy(ptr=f"/keys/{i}"), None)
        self.open_config()
        self.origins_config()
        shots = m.mockup.get("shots")
        if isinstance(shots, dict):
            for name, over in shots.items():
                if isinstance(over, dict):
                    self.state_overrides(over, f"shot {name!r}")
        scenarios = m.mockup.get("scenarios")
        if isinstance(scenarios, dict):
            for name, sc in scenarios.items():
                steps = sc.get("steps") if isinstance(sc, dict) else None
                if not isinstance(steps, list):
                    continue
                if not steps:
                    rep.error(f"mockup.json: scenario {name!r} has no steps")
                for i, step in enumerate(steps, 1):
                    if isinstance(step, dict) and isinstance(step.get("state"), dict):
                        self.state_overrides(step["state"], f"scenario {name!r} step {i}")

    def state_overrides(self, over: dict, label: str) -> None:
        """Check the state a shot or a scenario step applies: names are state variables, values are allowed ones."""
        rep = self.m.rep
        tabs = (self.m.mockup.get("open") or {}).get("tabs") if isinstance(self.m.mockup.get("open"), dict) else None
        cur = (self.m.mockup.get("open") or {}).get("current") if isinstance(self.m.mockup.get("open"), dict) else None
        cur_values = (self.state_var(cur) or {}).get("values") if isinstance(cur, str) else None
        for var, val in over.items():
            if var == "show":  # names of panels, checked against the registry by mockup_framework
                if "framework" not in self.m.data_roots or not isinstance(val, list):
                    rep.error(f"mockup.json: {label}: show is a list of panels of framework.panels")
                continue
            spec = self.state_var(var)
            if spec is None:
                rep.error(f"mockup.json: {label} sets {var!r}, which is not a state variable")
            elif "values" in spec and spec.get("type") != "list" and not any(_same(val, x) for x in spec["values"]):
                rep.error(f"mockup.json: {label} sets {var}={val!r}, not in {spec['values']}")
            elif var == tabs and isinstance(val, list) and cur_values is not None:
                for item in val:
                    if not any(_same(item, x) for x in cur_values):
                        rep.error(f"mockup.json: {label} sets {var} with {item!r}, which is not an allowed value of {cur}: {cur_values}")

    def open_config(self) -> None:
        """The manifest 'open' block: state names and the documents it mentions must exist."""
        cfg = self.m.mockup.get("open")
        if not isinstance(cfg, dict):
            return
        rep = self.m.rep
        for key in ("tabs", "current"):
            name = cfg.get(key)
            if name is None:
                rep.error(f"mockup.json: open needs '{key}'")
            elif not isinstance(name, str) or self.state_var(name) is None:
                rep.error(f"mockup.json: open.{key} {name!r} is not a state variable")
        cur = cfg.get("current")
        values = (self.state_var(cur) or {}).get("values") if isinstance(cur, str) else None
        if isinstance(cfg.get("tabs"), str) and self.state_var(cfg["tabs"]) is not None \
                and self.state_var(cfg["tabs"]).get("type") != "list":
            rep.error(f"mockup.json: open.tabs {cfg['tabs']!r} must be a list variable")
        if values is not None:
            for k in cfg.get("pinned") or []:
                if not any(_same(k, x) for x in values):
                    rep.error(f"mockup.json: open.pinned {k!r} is not an allowed value of {cur}: {values}")
            for src, dst in (cfg.get("redirect") or {}).items():
                if not any(_same(dst, x) for x in values):
                    rep.error(f"mockup.json: open.redirect sends {src!r} to {dst!r}, which is not an allowed value of {cur}: {values}")
        view = cfg.get("view")
        vv = (self.state_var("view") or {}).get("values")
        if isinstance(view, int) and vv is not None and view not in vv:
            rep.error(f"mockup.json: open.view {view} is not in state.view.values {vv}")
        elif isinstance(view, int) and self.state_var("view") is None:
            rep.error("mockup.json: open.view is set but the model has no state variable 'view'")

    def source_hash(self) -> None:
        src = self.m.mockup.get("source")
        if not isinstance(src, dict) or "file" not in src or "sha256" not in src:
            return
        path = self.m.root / src["file"]
        try:
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
        except OSError:
            self.rep.error(f"mockup.json: source file {src['file']} cannot be read")
            return
        if digest != src["sha256"]:
            self.rep.error(f"mockup.json: {src['file']} has sha256 {digest}, the model was written against {src['sha256']}")

    def reachability(self) -> None:
        root = self.m.mockup.get("root")
        if not isinstance(root, str):
            return
        # dialog actions reach dialogs.<id>
        for did in self.dialog_ids | set(self.dialog_args):
            self.edges.setdefault("__dialogs__", set()).add(f"dialogs.{did}")
        seen: set[str] = set()
        stack = [root, "__dialogs__"]
        while stack:
            t = stack.pop()
            if t in seen:
                continue
            seen.add(t)
            stack.extend(self.edges.get(t, ()))
        for full, t in self.m.templates.items():
            if full not in seen and not t["rel"].startswith(".."):
                self.rep.warn(f"{t['rel']}: template {full} is not reached from {root}")


def check_model(directory: Path | None = None, root: Path | None = None) -> Report:
    """Run every check; the returned Report holds errors, warnings and the summary."""
    model = Model(directory if directory is not None else DEFAULT_MODEL, root if root is not None else ROOT)
    if model.load():
        chk = Checker(model)
        chk.run()
        mockup_framework.check(model)
        model.rep.summary = {
            "nodes": chk.counts["nodes"],
            "types": dict(sorted(chk.counts["types"].items())),
            "origin": dict(sorted(chk.counts["origin"].items())),
            "status": dict(sorted(chk.counts["status"].items())),
            "phase": dict(sorted(chk.counts["phase"].items())),
            "planned": sorted(chk.planned, key=lambda p: (str(p["phase"]), str(p["id"]))),
        }
        model.checker = chk
    model.rep.model = model  # type: ignore[attr-defined]
    return model.rep


def print_summary(s: dict) -> None:
    def table(title, d):
        print(f"{title}: " + ", ".join(f"{k} {v}" for k, v in d.items()))
    print(f"nodes: {s['nodes']}")
    for key, title in (("types", "by type"), ("origin", "by origin"), ("status", "by plan status"), ("phase", "by phase")):
        table(title, s[key])
    print(f"planned nodes ({len(s['planned'])}), the translation backlog:")
    for p in s["planned"]:
        extra = f"  [{p['pulse']}]" if p["pulse"] else ""
        print(f"  {p['phase']:<6} {p['type']:<12} {p['id']}{extra}")


def selected_models(args) -> list[Path]:
    """The models a command works on: the one named by --model, else every model."""
    if getattr(args, "model", None):
        return [Path(args.model)]
    found = model_dirs()
    if not found:
        raise SystemExit(f"no model found: no mockup.json under {MOCKUP}")
    return found


def cmd_check(args) -> int:
    dirs = selected_models(args)
    many = len(dirs) > 1
    reports = [(d, check_model(d)) for d in dirs]
    if args.json:
        one = lambda r: {"errors": r.errors, "warnings": r.warnings, "summary": r.summary}
        out = {d.name: one(r) for d, r in reports} if many else one(reports[0][1])
        print(json.dumps(out, indent=2, ensure_ascii=False))
        return 1 if any(r.errors for _, r in reports) else 0
    for d, rep in reports:
        tag = f"[{d.name}] " if many else ""
        for w in rep.warnings:
            print(f"warning: {tag}{w}")
        for e in rep.errors:
            print(f"error: {tag}{e}")
        if args.summary and rep.summary:
            if many:
                print(f"== {d.name} ==")
            print_summary(rep.summary)
        print(f"{tag}{len(rep.errors)} error(s), {len(rep.warnings)} warning(s)")
    return 1 if any(r.errors for _, r in reports) else 0


# ---------------------------------------------------------------------------
# Build
# ---------------------------------------------------------------------------


def _read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8").replace("\r\n", "\n")


def _json_for_script(obj) -> str:
    text = json.dumps(obj, ensure_ascii=False, separators=(",", ":"))
    return (text.replace("</", "<\\/").replace("<!--", "<\\!--")
            .replace("\u2028", "\\u2028").replace("\u2029", "\\u2029"))


def render_html(model_dir: Path) -> str:
    """The self-contained page for a model folder (no check here; build does it).

    The bundle is keyed by the paths as listed in mockup.json (so ../model/tokens.json
    stays distinct from a tokens.json of this model); "@canon" maps each key to its path
    after the last model/ or <model>/ folder, which is how the viewer finds tokens, icons,
    state, data, screens and documents."""
    model_dir = Path(model_dir)
    mock = json.loads((model_dir / "mockup.json").read_text(encoding="utf-8"))
    siblings = frozenset(d.name for d in model_dir.parent.iterdir() if (d / "mockup.json").is_file())
    bundle = {"mockup.json": mock}
    canon = {}
    for rel in mock.get("files", []):
        if rel in bundle:
            raise SystemExit(f"{rel} is listed twice in {model_dir.name}/mockup.json")
        bundle[rel] = json.loads((model_dir / rel).read_text(encoding="utf-8"))
        canon[rel] = canonical(rel, model_dir.name, siblings) or rel
    bundle["@canon"] = canon
    template = _read_text(VIEWER / "template.html")
    css = _read_text(VIEWER / "viewer.css")
    js = _read_text(VIEWER / "viewer.js")
    title = mock.get("title", "PULSE mockup").replace("&", "&amp;").replace("<", "&lt;")
    for token in ("@@TITLE@@", "@@CSS@@", "@@MODEL@@", "@@JS@@"):
        if template.count(token) != 1:
            raise SystemExit(f"viewer/template.html must contain {token} exactly once")
    # the script text goes last: it must not be scanned for the other markers
    html = template.replace("@@TITLE@@", title)
    html = html.replace("@@CSS@@", "\n" + css.rstrip("\n") + "\n")
    html = html.replace("@@MODEL@@", _json_for_script(bundle))
    html = html.replace("@@JS@@", "\n" + js.rstrip("\n") + "\n")
    return html


def cmd_build(args) -> int:
    dirs = selected_models(args)
    out_arg = getattr(args, "out", None)
    if out_arg and len(dirs) > 1:
        print("--out names one file, so it needs --model", file=sys.stderr)
        return 2
    status = 0
    for model_dir in dirs:
        rep = check_model(model_dir)
        tag = f"[{model_dir.name}] " if len(dirs) > 1 else ""
        for w in rep.warnings:
            print(f"warning: {tag}{w}")
        if rep.errors:
            for e in rep.errors:
                print(f"error: {tag}{e}", file=sys.stderr)
            print(f"build stopped: {len(rep.errors)} error(s) in the model {model_dir.name}", file=sys.stderr)
            status = 1
            continue
        html = render_html(model_dir)
        out = Path(out_arg) if out_arg else default_out(model_dir)
        if args.verify:
            try:
                have = _read_text(out)
            except OSError:
                print(f"{out} is missing; run: py -3 tools/mockup.py build", file=sys.stderr)
                status = 1
                continue
            if have != html:
                print(f"{out} is out of date; run: py -3 tools/mockup.py build", file=sys.stderr)
                status = 1
                continue
            print(f"{out} is up to date")
            continue
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(html.encode("utf-8"))
        print(f"{out} ({len(html.encode('utf-8')):,} bytes)")
    return status


# ---------------------------------------------------------------------------
# Shots
# ---------------------------------------------------------------------------


def _prototype_shots():
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import prototype_shots  # noqa: E402  (reuse its browser handling)
    return prototype_shots


def shoot_url(ps, browser: str, url: str, png: Path, size: str, work: Path) -> bool:
    """One headless render of a URL; one browser profile per try, retried, size-checked."""
    width, height = size.lower().split("x")
    for attempt in range(1, ps.TRIES + 1):
        png.unlink(missing_ok=True)
        profile = work / f"profile-{png.stem}-{attempt}"
        argv = [browser, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--no-first-run",
                "--no-default-browser-check", f"--window-size={width},{height}",
                "--virtual-time-budget=3000", f"--user-data-dir={profile}", f"--screenshot={png}", url]
        try:
            subprocess.run(argv, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                           timeout=ps.TIMEOUT_S, check=False)
        except subprocess.TimeoutExpired:
            continue
        if png.is_file() and png.stat().st_size >= ps.MIN_BYTES:
            return True
    return False


def dump_errors(ps, browser: str, url: str, size: str, work: Path, tag: str) -> list[str]:
    """Render headless and return the viewer's error boxes (data-mockup-error)."""
    width, height = size.lower().split("x")
    argv = [browser, "--headless=new", "--disable-gpu", "--no-first-run", "--no-default-browser-check",
            f"--window-size={width},{height}", "--virtual-time-budget=3000",
            f"--user-data-dir={work / ('profile-err-' + tag)}", "--dump-dom", url]
    try:
        res = subprocess.run(argv, capture_output=True, timeout=ps.TIMEOUT_S, check=False)
    except subprocess.TimeoutExpired:
        return ["timed out"]
    dom = res.stdout.decode("utf-8", "replace")
    found = re.findall(r'data-mockup-error="([^"]*)"', dom)
    title = re.search(r"<title>(ERR[^<]*)</title>", dom)
    if title:
        found.append(title.group(1))
    return found


def shot_jobs(mockup: dict, names: list[str], scenarios: list[str], stem: str, overlay: bool = False) -> tuple[list[tuple[str, str, str]], list[str]]:
    """What to render for one model: (label, url fragment, picture name) per picture.

    Named shots come from "shots", scenario steps from "scenarios" (the viewer opens step n of
    a scenario with #scenario=NAME&step=n). Returns the jobs and the requested names this
    model does not have. overlay switches the origin overlay (Alt+O) on and adds _ov to the picture names."""
    shots, scs = mockup.get("shots") or {}, mockup.get("scenarios") or {}
    jobs, missing = [], []
    if scenarios:
        want = list(scs) if "all" in scenarios else scenarios
        for name in want:
            if name not in scs:
                missing.append(name)
                continue
            for n in range(1, len(scs[name].get("steps", [])) + 1):
                jobs.append((f"{name} step {n}", f"scenario={name}&step={n}", f"{stem}_{name}_{n}.png"))
    if names or not scenarios:
        for name in names or list(shots):
            if name not in shots:
                missing.append(name)
                continue
            jobs.append((name, f"shot={name}", f"{stem}_{name}.png"))
    if overlay:
        jobs = [(label + " (overlay)", frag + "&overlay=1", name[:-4] + "_ov.png") for label, frag, name in jobs]
    return jobs, missing


def cmd_shots(args) -> int:
    dirs = selected_models(args)
    many = len(dirs) > 1
    checked = []
    for d in dirs:
        rep = check_model(d)
        if rep.errors:
            for e in rep.errors:
                print(f"error: [{d.name}] {e}", file=sys.stderr)
            print(f"shots stopped: fix the model {d.name} first", file=sys.stderr)
            return 1
        checked.append((d, rep.model.mockup))
    scenarios = list(args.scenario or [])
    plan, unknown = [], set(args.names) | set(n for n in scenarios if n != "all")
    for d, mock in checked:
        jobs, _ = shot_jobs(mock, args.names, scenarios, page_stem(d.name), bool(getattr(args, "overlay", False)))
        have = set(mock.get("shots") or {}) | set(mock.get("scenarios") or {})
        unknown -= have
        plan.append((d, mock, jobs))
    if unknown:
        known = sorted({n for _, m in checked for n in list(m.get("shots") or {}) + list(m.get("scenarios") or {})})
        print(f"unknown shot or scenario {', '.join(sorted(unknown))}; choose from {', '.join(known)}", file=sys.stderr)
        return 2
    ps = _prototype_shots()
    browser = ps.find_browser(args.browser)
    out = Path(args.out) if args.out else Path(tempfile.gettempdir()) / "pulse-mockup-shots"
    out.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="pulse-mockup-"))
    failed: list[str] = []
    try:
        for d, mock, jobs in plan:
            if not jobs:
                continue
            vp = mock["viewport"]
            size = args.size or f"{vp['width']}x{vp['height']}"
            page = work / f"{d.name}.html"
            page.write_bytes(render_html(d).encode("utf-8"))
            for label, fragment, picture in jobs:
                url = page.as_uri() + "#" + fragment
                shown = f"{d.name}/{label}" if many else label
                if args.errors:
                    problems = dump_errors(ps, browser, url, size, work, f"{d.name}-{picture[:-4]}")
                    print(f"{shown}: " + ("; ".join(problems) if problems else "no error boxes"))
                    continue
                png = (out / picture).resolve()
                if shoot_url(ps, browser, url, png, size, work):
                    print(png)
                else:
                    failed.append(shown)
                    print(f"{shown}: no picture after {ps.TRIES} tries", file=sys.stderr)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return 1 if failed else 0


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="cmd", required=True)
    model_help = "a model folder (default: every folder under design/mockup with a mockup.json)"
    p = sub.add_parser("check", help="validate the models")
    p.add_argument("--model", help=model_help)
    p.add_argument("--summary", action="store_true", help="counts and the planned-node backlog")
    p.add_argument("--json", action="store_true", help="machine-readable output")
    p.set_defaults(fn=cmd_check)
    p = sub.add_parser("build", help="write the self-contained HTML of each model")
    p.add_argument("--model", help=model_help)
    p.add_argument("--out", help="output file; needs --model")
    p.add_argument("--verify", action="store_true", help="fail when a committed file is stale")
    p.set_defaults(fn=cmd_build)
    p = sub.add_parser("shots", help="headless screenshots of the named start states and scenario steps")
    p.add_argument("names", nargs="*", metavar="NAME")
    p.add_argument("--model", help=model_help)
    p.add_argument("--overlay", action="store_true", help="switch the origin overlay (Alt+O) on; pictures get the suffix _ov")
    p.add_argument("--scenario", action="append", metavar="NAME", help="one picture per step of this scenario (repeatable; 'all' for every scenario)")
    p.add_argument("--out")
    p.add_argument("--size")
    p.add_argument("--browser")
    p.add_argument("--errors", action="store_true", help="list the viewer's error boxes instead of taking pictures")
    p.set_defaults(fn=cmd_shots)
    args = parser.parse_args(argv)
    return args.fn(args)


if __name__ == "__main__":
    sys.exit(main())
