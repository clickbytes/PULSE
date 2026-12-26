"""Rules of the theme "Readable" for the structured mockup (docs/THEME-READABLE-PL.md).

The numbers below are the rules of this check; "spec N" is the rule of the document.

    1 surfaces   spec 1     chrome/panel and panel/raised differ in contrast by at least 1.12
    2 text       spec 2     each text colour keeps its contrast on each surface
    3 hues       spec 3     only the accent colours and the picked row are violet; grounds, lines,
                            text greys and the colours of kinds (but the conflict) are neutral
    4 accent     spec 3     a sheet uses the accent only where ACCENT_ALLOWED says so; origins and
                            marks are never drawn in the accent
    5 sizes      spec 5, 6  no written size of type, no written spacing above 2 px
    6 mono       spec 9     the monospace face only where MONO_ALLOWED says so

From docs/UX-RESEARCH-PL.md, section 9:

    7 line       a line of running text of a page holds at most 80 characters on average: the column
                 page.reading over the size type.reading times the mean advance of Inter Regular in
                 SAMPLE. It reads the two tokens only: not whether a sheet uses them, not kerning,
                 not a box narrower than the column, not text in another language.
    8 headings   for each selector of HEADINGS a sheet states more space above than below. It judges
                 margins and, for a heading that no sheet gives a border, paddings, when both sides are
                 written as px or a --space/--page token; 0 above and 0 below is a reset. Not seen:
                 the gap of the parent, rules of other selectors that the cascade adds, calc(), the
                 first child, padding inside a bordered head, and headings not listed in HEADINGS.
    9 spacers    a Row with wrap holds no Spacer, also not through Switch, Repeat or Use. A count per
                 file that may only go down (SPACER_CEILING). Not seen: a component picked by a
                 template, and `when`: a conditional Spacer counts.

Run:     python -m unittest tools/test_mockup_readable.py
Report:  python tools/test_mockup_readable.py --report
"""
from __future__ import annotations

import colorsys
import json
import re
import sys
import unittest
from pathlib import Path
from typing import NamedTuple

sys.path.insert(0, str(Path(__file__).resolve().parent))
from font_widths import mean_advance  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
FOLDER = ROOT / "design" / "mockup" / "workbench"
TOKENS = "theme/tokens.json"
SHEETS = ("style/*.css", "widgets/*.css", "widgets/parts/*.css")

SURFACES = ("chrome", "panel", "raised", "overlay", "hover", "selected")
STEPS = (("chrome", "panel"), ("panel", "raised"))
STEP_MIN = 1.12
TEXT_MIN = {"text": 7.0, "text_2": 4.5, "text_3": 4.5, "text_disabled": 3.0}
ACCENTS = ("accent", "accent_text", "accent_soft", "selected")
NEUTRAL = ("chrome", "panel", "raised", "overlay", "hover", "line", "line_strong",
           "text", "text_2", "text_3", "text_disabled")
SPREAD_MAX = 6
VIOLET = (230.0, 300.0)  # degrees of hue

# Rule 4: (sheet, part of the selector, why). Every selector of a rule that uses the accent must hold
# one of the parts listed for its sheet. A new use fails until it is listed here.
ACCENT_ALLOWED = (
    ("style/base.css", ":focus", "the ring of the keyboard"),
    ("style/tools.css", "#player .player-next", "the primary button of the scenario player"),
    ("widgets/ActivityItem.css", ".activity-item.on", "the open entry of the icon bar"),
    ("widgets/Button.css", ".button.primary", "the primary button"),
    ("widgets/Button.css", ".button.soft", "the second button (the role of accent_soft in the spec)"),
    ("widgets/Button.css", ".button:is(.plain, .ghost).on", "a button that is switched on: a selection"),
    ("widgets/Button.css", ".button.link", "a link"),
    ("widgets/EditorTab.css", ".editor-tab.on", "the open tab"),
    ("widgets/PaletteList.css", "input[type=text]:focus", "the focused field"),
    ("widgets/parts/pieces.css", ".cite", "a link inside a sentence, and its ring of the keyboard"),
    ("widgets/PanelTab.css", ".panel-tab.on", "the open tab"),
    ("widgets/ProvenanceStack.css", ".provenance-step.on", "the picked step"),
    ("widgets/Segmented.css", ".segmented .on", "the chosen word of a switch"),
    ("widgets/Segmented.css", ".checks input", "a ticked box: a selected choice"),
    ("widgets/Term.css", ".term:focus", "the ring of the keyboard"),
    ("widgets/TimelineItem.css", ".timeline-item.on", "the picked entry"),
    ("widgets/TitleBar.css", ".button.icon.on", "a button that is switched on: a selection"),
)

# Rule 6: (sheet, part of the selector, why). Spec 9 allows checksums, paths and code; record
# identifiers are set in the ordinary face.
MONO_ALLOWED = (
    ("style/base.css", ".error-box", "the text of an error of the code"),
    ("widgets/CodeLens.css", ".code-lens", "lines that stand above code"),
    ("widgets/Disclosure.css", ".disclosure .key-value .token", "checksums and paths of a folded source"),
    ("widgets/Diff.css", ".diff", "a difference of files and code"),
    ("widgets/Formula.css", ".formula", "a formula is code"),
    ("widgets/parts/keys.css", "kbd", "a key of the keyboard, drawn as a key cap"),
)

# Rule 7: a fixed sample of ordinary English, and the face it is set in.
SAMPLE = ("The claim holds for the samples that were measured, but two of the runs disagree with the limit that the "
          "project declared. Nobody has repeated the second experiment with the newer calibration, so the result is "
          "still open. Each number on this page leads to the record it comes from, and a value that is missing is "
          "shown as missing rather than as zero. Read the limits before you rely on the answer, then decide what to "
          "check next.")
FONT = ROOT / "ui" / "assets" / "fonts" / "Inter-Regular.ttf"
LINE_MAX = 90  # the owner asked for a wider column on 2026-12-26; before that it was 80

# Rule 8: what counts as a heading. The last compound of a selector must name one of these.
HEADINGS = ("h1", "h2", "h3", ".label", ".section-title", ".card-head", ".dialog-head", ".hover-card-head",
            ".peek-head", ".quick-fix-head", ".panel-head", ".side-panel-head", ".player-head", ".tree-card-head",
            ".tree-card-label", ".panel-section", ".view-pane-head")

# Rule 9: rows that wrap and hold a Spacer, per file under components/, as counted on 2026-12-26.
# A number may only go down; a file that is not listed may hold none.
SPACER_CEILING = {
    "panels/details.json": 2, "panels/history.json": 1,
    "panels/problems.json": 1, "panels/work.json": 1, "parts/record.json": 1,
}

SPACING = re.compile(r"^(?:(?:padding|margin)(?:-[a-z-]+)?|(?:grid-)?(?:row-|column-)?gap)$")
LENGTH = re.compile(r"(?<![\w.#-])-?(\d*\.?\d+)(px|rem|em|pt)\b")
OWN_DRAWING = re.compile(r"/\*\s*own drawing:\s*[^*\s][^*]*\*/")
ACCENT_VAR = re.compile(r"var\(\s*--(?:accent|accent_text|accent_soft)\s*[,)]")
MONO = re.compile(r"var\(\s*--[\w-]*mono[\w-]*\s*[,)]|monospace|JetBrains Mono|Consolas|Cascadia Mono", re.I)


# ---------------------------------------------------------------- colours

def rgb(value: str) -> tuple[int, int, int]:
    """'#rgb', '#rrggbb' or '#rrggbbaa'; the alpha is left out."""
    h = value.strip().lstrip("#")
    if len(h) in (3, 4):
        h = "".join(c * 2 for c in h)
    if len(h) not in (6, 8):
        raise ValueError(f"not a colour: {value!r}")
    return int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16)


def luminance(value: str) -> float:
    def channel(c: int) -> float:
        s = c / 255
        return s / 12.92 if s <= 0.04045 else ((s + 0.055) / 1.055) ** 2.4

    r, g, b = map(channel, rgb(value))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a: str, b: str) -> float:
    """The contrast ratio of WCAG 2, from 1 to 21."""
    low, high = sorted((luminance(a), luminance(b)))
    return (high + 0.05) / (low + 0.05)


def spread(value: str) -> int:
    channels = rgb(value)
    return max(channels) - min(channels)


def violet(value: str) -> bool:
    """A visible violet hue: more than SPREAD_MAX between the channels and a hue in VIOLET."""
    if spread(value) <= SPREAD_MAX:
        return False
    hue = colorsys.rgb_to_hsv(*(c / 255 for c in rgb(value)))[0] * 360
    return VIOLET[0] <= hue <= VIOLET[1]


# ---------------------------------------------------------------- sheets

class Declaration(NamedTuple):
    prop: str
    value: str
    line: int
    own_drawing: bool


class Rule(NamedTuple):
    selectors: list
    line: int
    declarations: list


def blank_comments(css: str) -> str:
    """Comments become spaces, so that offsets and lines stay."""
    token = re.compile(r"/\*.*?(?:\*/|$)|\"(?:\\.|[^\"\\\n])*\"|'(?:\\.|[^'\\\n])*'", re.S)
    return token.sub(lambda m: re.sub(r"[^\n]", " ", m[0]) if m[0].startswith("/*") else m[0], css)


def split_selectors(head: str) -> list:
    return [" ".join(s.split()) for s in re.split(r",(?![^()]*\))", head) if s.strip()]


def parse(css: str) -> list:
    """Every style rule with its declarations and lines, also inside @media."""
    clean = blank_comments(css)
    excused: dict = {}  # line -> column where the last "own drawing" comment of the line starts
    for found in OWN_DRAWING.finditer(css):
        excused[css.count("\n", 0, found.start()) + 1] = found.start()
    line_of = lambda at: clean.count("\n", 0, at) + 1
    out: list = []
    stack: list = []  # the open blocks: a Rule, or None for a block that only holds rules
    start, depth, quote = 0, 0, ""

    def declare(end: int) -> None:
        text = clean[start:end]
        if not stack or stack[-1] is None or ":" not in text:
            return
        at = start + len(text) - len(text.lstrip())
        prop, value = text.strip().split(":", 1)
        line = line_of(at)
        last = line_of(start + len(text.rstrip()))
        comment = excused.get(last)
        stack[-1].declarations.append(Declaration(prop.strip().lower(), " ".join(value.split()), line,
                                                  comment is not None and comment > at))

    i = 0
    while i < len(clean):
        c = clean[i]
        if quote:
            if c == "\\":
                i += 1
            elif c == quote:
                quote = ""
        elif c in "\"'":
            quote = c
        elif c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
        elif depth == 0 and c == "{":
            head = clean[start:i]
            if head.strip().startswith("@"):
                stack.append(None)
            else:
                rule = Rule(split_selectors(head), line_of(start + len(head) - len(head.lstrip())), [])
                out.append(rule)
                stack.append(rule)
            start = i + 1
        elif depth == 0 and c == "}":
            declare(i)
            if stack:
                stack.pop()
            start = i + 1
        elif depth == 0 and c == ";":
            declare(i)
            start = i + 1
        i += 1
    return out


def sheets(folder: Path = FOLDER) -> dict:
    """Path inside viewer/ -> text, of every sheet the rules speak about."""
    viewer = folder / "viewer"
    return {p.relative_to(viewer).as_posix(): p.read_text(encoding="utf-8-sig")
            for pattern in SHEETS for p in sorted(viewer.glob(pattern))}


# ---------------------------------------------------------------- violations

class Violation(NamedTuple):
    rule: int
    file: str
    line: int
    selector: str
    found: str

    def __str__(self) -> str:
        where = f"{self.file}:{self.line}" + (f"  {self.selector}" if self.selector else "")
        return f"[rule {self.rule}] {where}\n      {self.found}"


class Tokens(NamedTuple):
    data: dict
    text: str

    def line(self, *path: str) -> int:
        """The line of the last key of `path`, looking for each key after the one before."""
        at = 0
        for key in path:
            found = self.text.find(f'"{key}":', at)
            if found < 0:
                return 1
            at = found
        return self.text.count("\n", 0, at) + 1


def tokens(folder: Path = FOLDER) -> Tokens:
    text = (folder / TOKENS).read_text(encoding="utf-8-sig")
    return Tokens(json.loads(text), text)


def colour(t: Tokens, name: str) -> str | None:
    entry = t.data["colors"].get(name)
    return entry["value"] if entry else None


def token_violation(t: Tokens, rule: int, found: str, *path: str) -> Violation:
    return Violation(rule, TOKENS, t.line(*path), ".".join(path), found)


def missing(t: Tokens, rule: int, names) -> list:
    return [token_violation(t, rule, f"the theme has no colour {n}", "colors", n) for n in names if colour(t, n) is None]


def surface_violations(t: Tokens) -> list:
    out = missing(t, 1, sorted({n for pair in STEPS for n in pair}))
    for a, b in STEPS:
        if colour(t, a) and colour(t, b):
            ratio = contrast(colour(t, a), colour(t, b))
            if ratio < STEP_MIN:
                out.append(token_violation(t, 1, f"contrast {a} {colour(t, a)} / {b} {colour(t, b)} is {ratio:.3f}, "
                                                 f"at least {STEP_MIN} needed", "colors", b))
    return out


def text_violations(t: Tokens) -> list:
    out = missing(t, 2, [*TEXT_MIN, *SURFACES])
    for name, least in TEXT_MIN.items():
        for ground in SURFACES:
            if colour(t, name) and colour(t, ground):
                ratio = contrast(colour(t, name), colour(t, ground))
                if ratio < least:
                    out.append(token_violation(t, 2, f"contrast {name} {colour(t, name)} on {ground} {colour(t, ground)} "
                                                     f"is {ratio:.2f}, at least {least} needed", "colors", name))
    return out


def hue_violations(t: Tokens) -> list:
    out = []
    for name, entry in t.data["colors"].items():
        value = entry["value"]
        neutral = name in NEUTRAL or (name.startswith("kind_") and name != "kind_conflict")
        if neutral and spread(value) > SPREAD_MAX:
            out.append(token_violation(t, 3, f"{name} {value} must be neutral: its channels differ by {spread(value)}, "
                                             f"at most {SPREAD_MAX} allowed", "colors", name))
        elif not neutral and name not in ACCENTS and violet(value):
            out.append(token_violation(t, 3, f"{name} {value} has a violet hue; only {', '.join(ACCENTS)} may",
                                       "colors", name))
    return out


def allowed(entries, file: str, selector: str) -> bool:
    return any(file == sheet and part in selector for sheet, part, _why in entries)


def accent_violations(t: Tokens, css: dict) -> list:
    out = []
    for group in ("origins", "marks"):
        for key, entry in t.data.get(group, {}).items():
            name = entry.get("color")
            value = colour(t, name) if name else None
            if name in ACCENTS or (value and violet(value)):
                out.append(token_violation(t, 4, f"drawn in {name} {value}, which is an accent or violet colour",
                                           group, key))
    for file, text in css.items():
        for rule in parse(text):
            stray = [s for s in rule.selectors if not allowed(ACCENT_ALLOWED, file, s)]
            for d in rule.declarations:
                if stray and ACCENT_VAR.search(d.value):
                    out.append(Violation(4, file, d.line, ", ".join(stray),
                                         f"{d.prop}: {d.value} - the accent outside link, focus, selection, open tab "
                                         f"and primary button (see ACCENT_ALLOWED)"))
    return out


def size_problem(d: Declaration) -> str | None:
    """What is wrong with the written size in one declaration, or None."""
    if d.prop.startswith("--"):
        return None  # the names themselves are where the numbers are written
    bare = re.sub(r"var\([^()]*(?:\([^()]*\))?[^()]*\)", "v", d.value)
    if d.prop in ("font-size", "line-height"):
        if bare.replace("!important", "").strip() in ("v", "inherit", "normal", "initial", "unset"):
            return None
        return "a size of type written in the sheet; use var(--...)"
    if d.prop == "font":
        if LENGTH.search(bare) or re.search(r"/\s*[\d.]", bare):
            return "a size or a line height written in the font shorthand; use var(--...)"
        return None
    if SPACING.match(d.prop) and not d.own_drawing:
        over = [m[0] for m in LENGTH.finditer(bare) if not (m[2] == "px" and float(m[1]) in (0, 1, 2)) and float(m[1])]
        if over:
            return (f"spacing {', '.join(over)} written in the sheet; use var(--...), or end the line with "
                    f"/* own drawing: <reason> */")
    return None


def size_violations(css: dict) -> list:
    return [Violation(5, file, d.line, ", ".join(rule.selectors), f"{d.prop}: {d.value} - {problem}")
            for file, text in css.items() for rule in parse(text) for d in rule.declarations
            if (problem := size_problem(d))]


def mono_violations(css: dict) -> list:
    out = []
    for file, text in css.items():
        for rule in parse(text):
            stray = [s for s in rule.selectors if not allowed(MONO_ALLOWED, file, s)]
            for d in rule.declarations:
                if stray and not d.prop.startswith("--") and MONO.search(d.value):
                    out.append(Violation(6, file, d.line, ", ".join(stray),
                                         f"{d.prop}: {d.value} - monospace is for checksums, paths and code "
                                         f"(see MONO_ALLOWED)"))
    return out


class MissingTokens(Exception):
    pass


def reading_measure(t: Tokens) -> tuple[float, float]:
    """(size of the reading type, column of the reading page) in px."""
    role, column = t.data.get("type", {}).get("reading"), t.data.get("page", {}).get("reading")
    absent = [name for name, value in (("type.reading.size", role and role.get("size")),
                                       ("page.reading", column)) if not value]
    if absent:
        raise MissingTokens(f"the theme has no token {' and no token '.join(absent)}")
    return role["size"], column


def characters_per_line(size: float, column: float, font: Path = FONT) -> float:
    return column / (size * mean_advance(font, SAMPLE))


def line_violations(t: Tokens) -> list:
    try:
        size, column = reading_measure(t)
    except MissingTokens as gone:
        return [token_violation(t, 7, f"{gone}; the line length cannot be checked", "page")]
    count = characters_per_line(size, column)
    if count <= LINE_MAX:
        return []
    return [token_violation(t, 7, f"{count:.1f} characters a line ({size} px type in {column} px), "
                                  f"at most {LINE_MAX} allowed", "page", "reading")]


def headings_of(selector: str) -> set:
    """The names of HEADINGS that the last compound of the selector holds."""
    last = re.split(r"[\s>+~]+", selector.strip())[-1]
    return {name for name in HEADINGS
            if re.search(("" if name.startswith(".") else r"(?<![\w.#-])") + re.escape(name) + r"(?![\w-])", last)}


def pixels(value: str, t: Tokens) -> float | None:
    """One written length in px, or None when the check cannot tell."""
    name = re.fullmatch(r"var\(--space-([a-z]+)\)", value)
    if name:
        return t.data.get("space", {}).get(name[1])
    name = re.fullmatch(r"var\(--page-(margin|gap)\)", value)
    if name:
        return t.data.get("page", {}).get(name[1])
    number = re.fullmatch(r"(-?\d*\.?\d+)(px)?", value)
    return float(number[1]) if number and (number[2] or float(number[1]) == 0) else None


def sides(declarations: list, kind: str, t: Tokens) -> dict:
    """'top'/'bottom' -> (px or None, line) as the declarations of one selector leave margin or padding."""
    out: dict = {}
    for d in declarations:
        value = d.value.replace("!important", "").strip()
        if d.prop == kind:
            parts = re.findall(r"(?:[^\s()]|\((?:[^()]|\([^()]*\))*\))+", value)
            if parts:
                out["top"] = (pixels(parts[0], t), d.line)
                out["bottom"] = (pixels(parts[2 if len(parts) > 2 else 0], t), d.line)
        elif d.prop in (f"{kind}-top", f"{kind}-bottom"):
            out[d.prop.rsplit("-", 1)[1]] = (pixels(value, t), d.line)
    return out


def heading_spaces(t: Tokens, css: dict) -> list:
    """(file, selector, margin or padding, above, below, line) of every heading the check can judge."""
    merged: dict = {}
    boxed: set = set()  # a border given by any sheet makes the padding of that heading the inside of a box
    for file, text in css.items():
        for rule in parse(text):
            border = any(d.prop in ("border", "border-top", "border-bottom") and d.value not in ("0", "none")
                         for d in rule.declarations)
            for selector in rule.selectors:
                names = headings_of(selector)
                if border:
                    boxed |= names
                if names and ":first-child" not in selector:
                    merged.setdefault((file, selector), []).extend(rule.declarations)
    out = []
    for (file, selector), declarations in merged.items():
        for kind in ("margin",) if headings_of(selector) & boxed else ("margin", "padding"):
            got = sides(declarations, kind, t)
            above, below = got.get("top", (None, 0)), got.get("bottom", (None, 0))
            if above[0] is not None and below[0] is not None and not above[0] == below[0] == 0:
                out.append((file, selector, kind, above[0], below[0], above[1]))
    return out


def heading_violations(t: Tokens, css: dict) -> list:
    return [Violation(8, file, line, selector,
                      f"{kind}: {above:g} px above the heading and {below:g} px below; above must be larger")
            for file, selector, kind, above, below, line in heading_spaces(t, css) if above <= below]


def components(folder: Path = FOLDER) -> dict:
    """Path inside components/ -> the component file as data."""
    root = folder / "components"
    return {p.relative_to(root).as_posix(): json.loads(p.read_text(encoding="utf-8-sig"))
            for p in sorted(root.glob("**/*.json"))}


def holds_spacer(nodes, data: dict, by_id: dict, seen: frozenset = frozenset()) -> bool:
    """Whether a Spacer comes to stand among these siblings; Switch, Repeat and Use draw no box."""
    for node in nodes or []:
        kind, props = node.get("type"), node.get("props", {})
        if kind == "Spacer":
            return True
        inner, home = [], data
        if kind == "Repeat":
            inner = node.get("template", [])
        elif kind == "Switch":
            inner = [n for case in node.get("cases", {}).values() for n in case] + node.get("default", [])
        elif kind == "Use":
            key = ("part", props["part"]) if props.get("part") else ("component", props.get("component"))
            if (data.get("id"), key) in seen:
                continue
            seen = seen | {(data.get("id"), key)}
            if key[0] == "part":
                inner = data.get("parts", {}).get(key[1], {}).get("view", [])
            elif key[1] in by_id:
                home = by_id[key[1]]
                inner = home.get(props.get("slot") or "view", [])
        if holds_spacer(inner, home, by_id, seen):
            return True
    return False


def spacer_rows(files: dict) -> dict:
    """File -> number of Rows with wrap that hold a Spacer; files with none are left out."""
    by_id = {data.get("id"): data for data in files.values()}

    def count(value, data: dict) -> int:
        if isinstance(value, list):
            return sum(count(v, data) for v in value)
        if not isinstance(value, dict):
            return 0
        own = (value.get("type") == "Row" and value.get("props", {}).get("wrap") is True
               and holds_spacer(value.get("children"), data, by_id))
        return int(own) + sum(count(v, data) for v in value.values())

    return {name: found for name, data in files.items() if (found := count(data, data))}


def spacer_violations(files: dict, ceiling: dict = SPACER_CEILING) -> list:
    return [Violation(9, f"components/{name}", 1, "", f"{found} wrapping rows hold a Spacer, "
                                                     f"at most {ceiling.get(name, 0)} recorded")
            for name, found in spacer_rows(files).items() if found > ceiling.get(name, 0)]


RULES = {7: "line length", 8: "headings", 9: "spacers in wrapping rows", 1: "surfaces", 2: "text contrast", 3: "hues", 4: "accent use", 5: "type and spacing sizes", 6: "monospace"}
RULES = dict(sorted(RULES.items()))


def violations(folder: Path = FOLDER) -> list:
    t, css = tokens(folder), sheets(folder)
    return [*surface_violations(t), *text_violations(t), *hue_violations(t),
            *accent_violations(t, css), *size_violations(css), *mono_violations(css),
            *line_violations(t), *heading_violations(t, css), *spacer_violations(components(folder))]


def report(found: list) -> str:
    out = [f"Theme \"Readable\": {len(found)} violations"]
    out += [f"  rule {n} ({name}): {sum(v.rule == n for v in found)}" for n, name in RULES.items()]
    for file in sorted({v.file for v in found}):
        mine = sorted((v for v in found if v.file == file), key=lambda v: (v.line, v.rule))
        out += ["", f"== {file} ({len(mine)})"] + [f"  {v}" for v in mine]
    return "\n".join(out) + "\n"


def measures(folder: Path = FOLDER) -> str:
    """What rules 7 and 9 count, also when nothing is violated."""
    try:
        size, column = reading_measure(tokens(folder))
        line = f"{characters_per_line(size, column):.1f} characters ({size} px in {column} px)"
    except MissingTokens as gone:
        line = f"not measured: {gone}"
    rows = spacer_rows(components(folder))
    judged = heading_spaces(tokens(folder), sheets(folder))
    out = ["", f"Line of running text: {line}", f"Headings judged: {len(judged)}"]
    out += [f"  {file}  {selector}: {kind} {above:g} above, {below:g} below" for file, selector, kind, above, below, _ in judged]
    out += [f"Wrapping rows with a Spacer: {sum(rows.values())}"]
    return "\n".join(out + [f"  {name}: {found}" for name, found in rows.items()]) + "\n"


# ---------------------------------------------------------------- tests of the theme

class ReadableTheme(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.tokens, cls.sheets = tokens(), sheets()

    def clean(self, found: list) -> None:
        if found:
            self.fail(f"{len(found)} violations\n" + "\n".join(f"  {v}" for v in found))

    def test_the_sheets_are_found(self) -> None:
        for name in ("style/base.css", "widgets/Button.css", "widgets/parts/keys.css"):
            self.assertIn(name, self.sheets)

    def test_rule_1_surfaces(self) -> None:
        self.clean(surface_violations(self.tokens))

    def test_rule_2_text_contrast(self) -> None:
        self.clean(text_violations(self.tokens))

    def test_rule_3_hues(self) -> None:
        self.clean(hue_violations(self.tokens))

    def test_rule_4_accent_use(self) -> None:
        self.clean(accent_violations(self.tokens, self.sheets))

    def test_rule_5_sizes(self) -> None:
        self.clean(size_violations(self.sheets))

    def test_rule_6_monospace(self) -> None:
        self.clean(mono_violations(self.sheets))

    def test_rule_7_line_length(self) -> None:
        try:
            reading_measure(self.tokens)
        except MissingTokens as gone:
            self.skipTest(f"RULE 7 NOT CHECKED: {gone}")
        self.clean(line_violations(self.tokens))

    def test_rule_8_headings(self) -> None:
        self.clean(heading_violations(self.tokens, self.sheets))

    def test_rule_9_spacers_in_wrapping_rows(self) -> None:
        self.clean(spacer_violations(components()))


# ---------------------------------------------------------------- tests of the helpers

def fake_tokens(colors: dict, **groups) -> Tokens:
    data = {"colors": {k: {"value": v} for k, v in colors.items()}, **groups}
    return Tokens(data, json.dumps(data, indent=1))


class Colours(unittest.TestCase):
    def test_contrast_of_known_pairs(self) -> None:
        self.assertAlmostEqual(contrast("#000000", "#ffffff"), 21.0, places=6)
        self.assertAlmostEqual(contrast("#ffffff", "#000"), 21.0, places=6)
        self.assertAlmostEqual(contrast("#777777", "#777777"), 1.0)
        self.assertAlmostEqual(contrast("#767676", "#ffffff"), 4.54, places=2)

    def test_alpha_is_left_out(self) -> None:
        self.assertEqual(rgb("#080913aa"), (8, 9, 19))
        with self.assertRaises(ValueError):
            rgb("#12")

    def test_violet(self) -> None:
        for value in ("#6d4fd2", "#b9a7ff", "#3a3558"):
            self.assertTrue(violet(value), value)
        for value in ("#3a3a3a", "#282a2e", "#79baff", "#ff8299", "#ffc476"):
            self.assertFalse(violet(value), value)

    def test_surfaces_text_and_hues(self) -> None:
        t = fake_tokens({"chrome": "#121212", "panel": "#131313", "raised": "#282828", "text": "#777777",
                         "kind_run": "#ffb96a", "kind_conflict": "#ff879f", "green": "#57deba", "blue": "#9a7aff"})
        self.assertEqual([v.selector for v in surface_violations(t)], ["colors.panel"])
        self.assertTrue(any("text #777777 on raised" in v.found for v in text_violations(t)))
        self.assertEqual([v.selector for v in hue_violations(t)], ["colors.kind_run", "colors.blue"])

    def test_origins_and_marks_in_the_accent(self) -> None:
        t = fake_tokens({"accent_text": "#b9a7ff", "kind_claim": "#b69afa", "amber": "#ffc476"},
                        origins={"declared": {"color": "accent_text"}, "simulated": {"color": "amber"}},
                        marks={"decision": {"color": "kind_claim"}})
        self.assertEqual([v.selector for v in accent_violations(t, {})], ["origins.declared", "marks.decision"])


class Sheets(unittest.TestCase):
    def test_rules_lines_media_comments_and_quotes(self) -> None:
        css = ("/* a { b: c } */\n"
               ".a, .b:is(.c, .d) { color: red; content: '};' }\n"
               "@media (max-width: 10px) {\n"
               "  .e {\n"
               "    gap: 4px;\n"
               "    margin: 0 }\n"
               "}\n")
        first, second = parse(css)
        self.assertEqual(first.selectors, [".a", ".b:is(.c, .d)"])
        self.assertEqual([(d.prop, d.value, d.line) for d in first.declarations],
                         [("color", "red", 2), ("content", "'};'", 2)])
        self.assertEqual((second.selectors, second.line), ([".e"], 4))
        self.assertEqual([(d.prop, d.line) for d in second.declarations], [("gap", 5), ("margin", 6)])

    def sizes(self, css: str) -> int:
        return len(size_violations({"widgets/X.css": css}))

    def test_written_sizes(self) -> None:
        for bad in ("font-size: 13px", "line-height: 1.4", "line-height: 20px", "font: 13px/1.4 var(--sans)",
                    "font: 600 var(--s)/1.5 var(--sans)", "gap: 7px", "padding: var(--s) 8px", "margin-left: -6px",
                    "row-gap: 0.5em", "padding-left: calc(8px + var(--level, 0) * 14px)"):
            self.assertEqual(self.sizes(f".x {{ {bad}; }}"), 1, bad)
        for good in ("font-size: var(--small)", "line-height: inherit", "font: var(--body)", "font: inherit",
                     "gap: 2px", "padding: 1px var(--s) 0 2px", "margin: -1px auto", "width: 40px",
                     "--body: 400 13px/20px var(--sans)", "padding-left: calc(var(--s) + var(--level, 0) * var(--m))"):
            self.assertEqual(self.sizes(f".x {{ {good}; }}"), 0, good)

    def test_own_drawing(self) -> None:
        self.assertEqual(self.sizes(".x { gap: 7px } /* own drawing: the teeth of the mark */"), 0)
        self.assertEqual(self.sizes(".x {\n  gap: 7px; /* own drawing: the teeth */\n  margin: 7px;\n}"), 1)
        self.assertEqual(self.sizes(".x { gap: 7px } /* own drawing: */"), 1)
        self.assertEqual(self.sizes("/* own drawing: above */\n.x { gap: 7px }"), 1)
        self.assertEqual(self.sizes(".x { font-size: 9px } /* own drawing: no excuse for type */"), 1)

    def test_accent_needs_a_listed_selector(self) -> None:
        none = fake_tokens({})
        fine = {"widgets/Button.css": ".button.link:hover { color: var(--accent_text); }"}
        self.assertEqual(accent_violations(none, fine), [])
        stray = {"widgets/Button.css": ".button.link, .badge { color: var(--accent_text, red); }",
                 "widgets/Other.css": ".button.link { background: color-mix(in srgb, var(--accent) 8%, black); }"}
        self.assertEqual([(v.file, v.selector) for v in accent_violations(none, stray)],
                         [("widgets/Button.css", ".badge"), ("widgets/Other.css", ".button.link")])

    def test_mono_needs_a_listed_selector(self) -> None:
        css = {"style/base.css": ":root { --mono: 'JetBrains Mono', monospace; }\n.error-box { font: var(--mono); }\n"
                                 "kbd { font-family: var(--mono); }\n.y { font: var(--type-mono); }"}
        self.assertEqual([(v.line, v.selector) for v in mono_violations(css)], [(3, "kbd"), (4, ".y")])


class LinesHeadingsSpacers(unittest.TestCase):
    def test_a_long_line(self) -> None:
        wide = fake_tokens({}, type={"reading": {"size": 13}}, page={"reading": 820})
        self.assertEqual([v.rule for v in line_violations(wide)], [7])
        self.assertIn("characters a line", line_violations(wide)[0].found)
        fine = fake_tokens({}, type={"reading": {"size": 17}}, page={"reading": 712})
        self.assertEqual(line_violations(fine), [])
        self.assertTrue(80 < characters_per_line(17, 712) <= LINE_MAX)
        self.assertEqual([v.rule for v in line_violations(fake_tokens({}, type={"reading": {"size": 17}}, page={"reading": 760}))], [7])

    def test_missing_reading_tokens_are_reported(self) -> None:
        found = line_violations(fake_tokens({}, type={}, page={}))
        self.assertIn("type.reading.size", found[0].found)
        self.assertIn("page.reading", found[0].found)

    def test_font_widths(self) -> None:
        self.assertTrue(350 <= len(SAMPLE) <= 450, len(SAMPLE))
        self.assertLess(mean_advance(FONT, "iiii"), mean_advance(FONT, "mmmm"))
        self.assertTrue(0.40 < mean_advance(FONT, SAMPLE) < 0.52)

    def test_a_heading_with_more_room_below(self) -> None:
        t = fake_tokens({}, space={"s": 8, "l": 16})
        css = {"widgets/X.css": "h2 { margin: var(--space-s) 0 var(--space-l); }\n"
                                ".card-head { padding-top: 4px; }\n.x .card-head { padding-bottom: 8px; }\n"
                                ".label { margin: var(--space-l) 0 var(--space-s); }\n"
                                ".label { margin-bottom: 16px; }\n"
                                "h1, h3 { margin: 0; }\n.peek-head { padding: 4px; border-bottom: 1px solid red; }\n"
                                ".card-header, .page h2 span { margin: 0 0 8px; }\n"
                                ".y .peek-head { padding: 8px; }"}
        self.assertEqual([v.selector for v in heading_violations(t, css)], ["h2", ".label"])

    def test_a_spacer_in_a_wrapping_row(self) -> None:
        spacer = {"type": "Spacer"}
        row = lambda wrap, *children: {"type": "Row", "props": {"wrap": wrap}, "children": list(children)}
        files = {
            "a.json": {"id": "a", "view": [row(True, spacer), row(False, spacer), row(True, {"type": "Text"}),
                                            row(True, {"type": "Repeat", "template": [spacer]}),
                                            row(True, {"type": "Use", "props": {"part": "p"}}),
                                            row(True, {"type": "Use", "props": {"component": "b"}})],
                       "parts": {"p": {"view": [spacer]}}},
            "b.json": {"id": "b", "view": [{"type": "Switch", "cases": {"k": [spacer]}}]},
        }
        self.assertEqual(spacer_rows(files), {"a.json": 4})
        self.assertEqual([v.file for v in spacer_violations(files, {"a.json": 3})], ["components/a.json"])
        self.assertEqual(spacer_violations(files, {"a.json": 4}), [])


if __name__ == "__main__":
    if "--report" in sys.argv[1:]:
        sys.stdout.reconfigure(encoding="utf-8")
        found = violations()
        print(report(found) + measures(), end="")
        sys.exit(1 if found else 0)
    unittest.main()
