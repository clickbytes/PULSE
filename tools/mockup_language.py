"""The small language of the mockup files: paths, texts with {paths}, conditions, and the JSON schema subset.

    $name.a[0]         the own state of a view
    @name.a[@key]      what the view was given: props, inputs, loop variables
    name.a['x']        shared data
    "{@name|fixed:2}"  a text with values in it
    {"path": "@name", "eq": "x"}   a condition; also ne, in, gt, lt, truthy, all, any, not

The viewers read the same language (workbench/viewer/core/paths.js, viewer/viewer.js). Shared by
tools/mockup.py and tools/mockup_contracts.py.
"""

from __future__ import annotations

import json
import re

FILTERS = {"count", "fixed", "pct", "on_off", "upper", "lower", "join", "text", "maybe"}

# ---------------------------------------------------------------------------
# Paths, text, conditions (the Python reference of what the viewers implement)
# ---------------------------------------------------------------------------


class PathError(Exception):
    """A path, text template or condition that cannot be read."""


class _Missing:
    def __repr__(self) -> str:
        return "MISSING"

    def __bool__(self) -> bool:
        return False


MISSING = _Missing()

IDENT = re.compile(r"[^\W\d]\w*")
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

    def ident(self, rx=IDENT) -> str:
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
    if name == "maybe":
        return "" if v is None else v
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


def same(a, b) -> bool:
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
            ok = ok and same(v, operand(c["eq"]))
        if "ne" in c:
            ok = ok and not same(v, operand(c["ne"]))
        if "in" in c:
            ok = ok and any(same(v, operand(x)) for x in c["in"])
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
    if "const" in schema and not same(value, schema["const"]):
        errs.append(f"{where}: must be {schema['const']!r}")
    if "enum" in schema and not any(same(value, x) for x in schema["enum"]):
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
# What a check found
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
