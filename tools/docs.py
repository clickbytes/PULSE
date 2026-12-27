"""Keep the documents in order: `python tools/docs.py check` and `python tools/docs.py index`.

Every document in docs/ says under its title what it is: current (true today), a plan, or a record
of the past. `index` builds docs/README.md from the titles and these lines, so the index is never
edited by hand. `check` changes nothing and refuses:

  - a document without that line, or one that is in no group of the index below;
  - a relative link to a file or a heading that does not exist;
  - a decision number used twice in docs/DECISIONS.md;
  - an index that differs from the documents;
  - a path of somebody's own computer in a document that is current.
"""
import re
import sys
import urllib.parse
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# Where a current document stands in the index. Plans and records are listed by their state.
GROUPS = (
    ("Start here", "PRODUCT ARCHITECTURE RESEARCH-SOLUTION-PL UI-WALKTHROUGH CLI LOCAL-CI"),
    ("The window", "UX UI-FRAMEWORK-PL EXPLORER-PL SHELL PLAIN-LANGUAGE-PL PAGE-SENTENCES-PL THEME "
     "THEME-READABLE-PL LAYOUT-ANALYSIS-PL CONTROL-CHANNEL"),
    ("Studies, experiments and claims", "SOLUTION-AUTHORING SOLUTION-INVENTORY SOLUTION-RECOVERY EXPERIMENTS "
     "EXPERIMENT-AUTHORING EXPERIMENT-CHECKS EXPERIMENT-HANDOFF EXPERIMENT-HISTORY EXPERIMENT-LINEAGE "
     "EXPERIMENT-REPLAY DATA-TYPES-PL CLAIM-DRAFTS CLAIM-COMPARISON DRAFT-ORIGINS SAVED-PINS "
     "RELATIONSHIP-PATHS DOCUMENT-COMPARISON DASHBOARD-AUTHORING WIZARD-VISUAL"),
    ("Checks, judgements and the inbox", "LOCAL-VERIFICATION VERIFICATION-RECOVERY EDITORIAL-CLI "
     "EDITORIAL-CONTEXT EDITORIAL-DESIGN EDITORIAL-RECOVERY CHALLENGE-CLI CHALLENGE-CONTEXT RESEARCH-CHALLENGES "
     "RESEARCH-INBOX INBOX-CLI RETAINED-EVIDENCE STARTUP-REVIEW REVIEW-TIME OFFLINE-RESEARCH OFFLINE-WINDOW"),
    ("Decisions and rules", "DECISIONS OWNER-DECISIONS OPEN-ITEMS DOMAIN INTEGRATIONS ACCEPTANCE TRACEABILITY"),
)
STATES = {"current": "current", "plan": "plan", "record": "record",
          "aktualny": "current", "zapis": "record"}
LINE = re.compile(r"^\*\*(?:Status|Stan): (current|plan|record|aktualny|zapis)\*\*(.*)$")
LINK = re.compile(r"\]\(([^)\s]+)\)")
OWN_PATH = re.compile(r"[A-Za-z]:[\\/]+(?:Users|Git|Build)\b|/(?:home|Users)/\w+")
INDEX = "README.md"


def documents(root):
    return sorted(p for p in (root / "docs").glob("*.md") if p.name != INDEX)


def title(text):
    found = re.search(r"^# +(.+)$", text, re.M)
    return found.group(1).strip() if found else None


def state(text):
    """The state and the words after it, from the first line under the title that is not empty."""
    lines = [line.strip() for line in text.splitlines()]
    heads = [n for n, line in enumerate(lines) if line.startswith("# ")]
    below = [line for line in lines[heads[0] + 1:] if line] if heads else []
    found = LINE.match(below[0]) if below else None
    return (STATES[found.group(1)], found.group(2).strip(" ·")) if found else (None, "")


def slug(heading):
    heading = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", heading).replace("`", "").replace("*", "")
    return re.sub(r"\s", "-", re.sub(r"[^\w\s-]", "", heading.strip().lower()))


def anchors(text):
    seen, out = {}, set(re.findall(r'<a id="([^"]+)"', text))
    for heading in re.findall(r"^#+\s+(.*)$", without_code(text), re.M):
        name = slug(heading)
        again = seen.get(name, 0)
        seen[name] = again + 1
        out.add(f"{name}-{again}" if again else name)
    return out


def without_code(text):
    return re.sub(r"^```.*?^```", "", text, flags=re.S | re.M)


def broken_links(path, root):
    text = path.read_text(encoding="utf-8")
    for link in LINK.findall(without_code(text)):
        if re.match(r"\w+:", link):
            continue
        name, _, anchor = link.partition("#")
        target = path if not name else (path.parent / urllib.parse.unquote(name)).resolve()
        if not target.exists():
            yield f"{path.relative_to(root).as_posix()}: no file for the link {link}"
        elif anchor and target.suffix.lower() == ".md" and anchor not in anchors(target.read_text(encoding="utf-8")):
            yield f"{path.relative_to(root).as_posix()}: no heading for the link {link}"


def index(root, groups=GROUPS):
    """The text of docs/README.md."""
    held = {}
    for path in documents(root):
        text = path.read_text(encoding="utf-8")
        held[path.stem] = (title(text) or path.stem, *state(text))
    out = ["# Documents of PULSE", "",
           "Built by `python tools/docs.py index` from the documents themselves; do not edit it by hand.", "",
           "- **current**: true today, checked against the code.",
           "- **plan**: intended; its first line says how much is done. Open work is in the "
           "[issues](https://github.com/clickbytes/PULSE/issues).",
           "- **record**: a review, a measurement or a log of its day; not updated.", ""]

    def row(stem, note=False):
        name, _, words = held[stem]
        return f"- [{name}]({stem}.md)" + (f": {words}" if note and words else "")

    for head, stems in groups:
        rows = [row(stem) for stem in stems.split() if stem in held and held[stem][1] == "current"]
        if rows:
            out += [f"## {head}", "", *rows, ""]
    for head, wanted in (("Plans and proposals", "plan"), ("Records", "record")):
        rows = [row(stem, wanted == "plan") for stem in held if held[stem][1] == wanted]
        if rows:
            out += [f"## {head}", "", *rows, ""]
    return "\n".join(out)


def problems(root, groups=GROUPS):
    placed = {stem for _, stems in groups for stem in stems.split()}
    for path in documents(root):
        text = path.read_text(encoding="utf-8")
        name = f"docs/{path.name}"
        now = state(text)[0]
        if title(text) is None:
            yield f"{name}: no title"
        if now is None:
            yield f"{name}: the first line under the title does not say Status: current, plan or record"
        if now == "current":
            if path.stem not in placed:
                yield f"{name}: is current and stands in no group of tools/docs.py"
            for own in sorted(set(OWN_PATH.findall(text))):
                yield f"{name}: names a folder of one computer ({own})"
    for path in [*sorted(root.glob("*.md")), *sorted(root.glob("*.MD")), *sorted((root / "docs").rglob("*.md"))]:
        yield from broken_links(path, root)
    register = root / "docs" / "DECISIONS.md"
    if register.exists():
        numbers = re.findall(r"^\| (D\d+) \|", register.read_text(encoding="utf-8"), re.M)
        for number in sorted({n for n in numbers if numbers.count(n) > 1}):
            yield f"docs/DECISIONS.md: {number} stands for two decisions"
    built = root / "docs" / INDEX
    if not built.exists() or built.read_text(encoding="utf-8") != index(root, groups):
        yield f"docs/{INDEX}: differs from the documents; run python tools/docs.py index"


def main(argv):
    sys.stdout.reconfigure(encoding="utf-8")
    if argv == ["index"]:
        (ROOT / "docs" / INDEX).write_text(index(ROOT), encoding="utf-8", newline="\n")
        print(f"docs/{INDEX} written")
        return 0
    if argv == ["check"]:
        found = list(dict.fromkeys(problems(ROOT)))
        print("\n".join(found) or f"{len(documents(ROOT))} documents in order")
        return 1 if found else 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
