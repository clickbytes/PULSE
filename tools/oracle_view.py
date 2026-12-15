#!/usr/bin/env python3
"""Independent oracle for the view layer (iteration 2, T3).

It reads the half-life-3 bundle with git subprocesses and plain regular expressions, and writes
fixtures/real/expected_view.json. It shares no code with the Rust crate. Rules are those of
docs/PLAN-IT2.md, section 5 (P0 contract and T3 card).

Usage:  py -3 -B tools/oracle_view.py [--work DIR]
        py -3 -B tools/oracle_view.py --live DIR

--work DIR is where the bundle is cloned (a temporary directory is created inside it and removed at
the end). It defaults to the system temporary directory.

--live DIR reads a live checkout (for example the fate-of-carbon repository) with read-only git
commands at its HEAD, and writes fixtures/real/expected_view_live.json. The checkout is not bundled,
not cloned and not written to; the JSON records the commit that was read. This mode is not run in CI.
"""
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
BUNDLE = os.path.join(ROOT, "fixtures", "real", "half-life-3.bundle")
OUT = os.path.join(ROOT, "fixtures", "real", "expected_view.json")
LIVE_OUT = os.path.join(ROOT, "fixtures", "real", "expected_view_live.json")
REPO_KEY = "half-life-3"
LIVE_KEY = "fate-of-carbon"
LIVE_HISTORY_IDS = ["Q-0001", "Q-0015", "T-0001", "T-0011", "Q-0009"]

RECORD_DIRS = ["claims", "questions", "decisions", "tasks", "iterations", "sources"]
QUEUE_DIRS = ["claims", "questions", "decisions", "tasks", "iterations"]
QUEUE_STATUSES = ("open", "proposed")
# Kind order of the queue rule (P0 card). "registry claim" is listed for completeness; no folder
# record has that kind. A queue member of any other folder is an error, not a silent last place.
KIND_ORDER = ["questions", "decisions", "tasks", "claims", "registry claim"]
SETTLED = {"done", "answered", "accepted", "closed", "superseded", "dropped", "withdrawn", "refuted"}
SUPPORT_FIELDS = ["assumes", "evidence", "sources", "needs"]
DEPENDANT_FIELDS = [
    "assumes", "evidence", "sources", "blocks", "blocked_by", "answered_by",
    "needs", "supersedes", "superseded_by", "question",
]
INSPECT_IDS = ["C-0013", "C-0012", "Q-0001"]
PARENT_CHECK = ("9444f6d", "C-0012")

# An identifier with no letter or digit glued on either side (plan rule for support).
ID_RE = re.compile(r"(?<![A-Za-z0-9])[A-Z]-\d{4}(?![A-Za-z0-9])")
KEY_RE = re.compile(r"^([A-Za-z_][A-Za-z0-9_]*):(.*)$")


class Git:
    def __init__(self, repo):
        self.repo = repo

    def run(self, *args):
        proc = subprocess.run(
            ["git", "-c", "safe.directory=*", "-C", self.repo, *args],
            capture_output=True,
        )
        if proc.returncode != 0:
            raise SystemExit(
                f"git {' '.join(args)} failed: {proc.stderr.decode('utf-8', 'replace').strip()}"
            )
        return proc.stdout.decode("utf-8")


def front_matter(text):
    """Front matter fields as {key: value}. Continuation lines are joined with newlines."""
    lines = text.split("\n")
    if not lines or lines[0].rstrip("\r") != "---":
        return {}
    fields, key = {}, None
    for raw in lines[1:]:
        line = raw.rstrip("\r")
        if line == "---":
            break
        if not line.strip() or line.startswith("#"):
            continue
        m = KEY_RE.match(line)
        if m:
            key = m.group(1)
            fields[key] = m.group(2).strip()
        elif key is not None and (line[:1] in (" ", "\t") or line.startswith("- ")):
            fields[key] = (fields[key] + "\n" + line.strip()).strip("\n")
    return fields


def unquote(value):
    value = value.strip()
    if len(value) >= 2 and value.startswith('"') and value.endswith('"'):
        value = value[1:-1]
    return value.strip()


def ids_of(value):
    return sorted(set(ID_RE.findall(value or "")))


def needs_items(value):
    items = []
    for part in re.split(r"[,\n]", value or ""):
        item = part.strip()
        if item.startswith("- "):
            item = item[2:]
        item = item.strip(" []'\"\t").strip()
        if item:
            items.append(item.casefold())
    return items


def load_records(git, commit):
    """Every record file: {id: {"kind": folder, "status": str, "fields": {...}, "title": str}}.

    A record id that appears in more than one folder keeps every copy in a list under "copies".
    """
    records = {}
    for folder in RECORD_DIRS:
        listing = git.run("ls-tree", "--name-only", commit, folder + "/")
        for path in sorted(p for p in listing.split("\n") if p):
            name = path.rsplit("/", 1)[1]
            if not name.endswith(".md"):
                continue
            rid = name[: -len(".md")]
            text = git.run("show", f"{commit}:{path}")
            fields = front_matter(text)
            records.setdefault(rid, []).append({
                "kind": folder,
                "status": fields.get("status", ""),
                "title": unquote(fields.get("title", "")),
                "fields": fields,
            })
    return records


def queue_order_key(row):
    return (
        0 if "author" in row["needs"] else 1,
        KIND_ORDER.index(row["kind"]) if row["kind"] in KIND_ORDER else len(KIND_ORDER),
        0 if row["status"].casefold() == "open" else 1,
        row["id"],
    )


def queue(records):
    rows = []
    for rid, copies in records.items():
        for c in copies:
            if c["kind"] not in QUEUE_DIRS:
                continue
            if c["status"].casefold() not in QUEUE_STATUSES:
                continue
            if c["kind"] not in KIND_ORDER:
                raise SystemExit(f"queue member {rid} has kind {c['kind']}, which the order rule does not place")
            blockers = ids_of(c["fields"].get("blocked_by", ""))
            ready = all(
                b in records and all(copy["status"].casefold() in SETTLED for copy in records[b])
                for b in blockers
            )
            rows.append({
                "id": rid,
                "kind": c["kind"],
                "status": c["status"],
                "needs": needs_items(c["fields"].get("needs", "")),
                "ready": ready,
            })
    rows.sort(key=queue_order_key)
    return rows


def inspect(records, rid):
    copies = records.get(rid)
    if not copies:
        return {"present": False}
    if len(copies) != 1:
        raise SystemExit(f"{rid} is declared by {len(copies)} records; the inspector needs one")
    mine = copies[0]
    support = sorted({t for f in SUPPORT_FIELDS for t in ids_of(mine["fields"].get(f, ""))})
    also = {}
    for s in support:
        others = set()
        for other_id, other_copies in records.items():
            if other_id == rid:
                continue
            for other in other_copies:
                if any(s in ids_of(other["fields"].get(f, "")) for f in SUPPORT_FIELDS):
                    others.add(other_id)
        also[s] = sorted(others)
    return {
        "present": True,
        "kind": mine["kind"],
        "status": mine["status"],
        "title": mine["title"],
        "support": support,
        "also_supports": also,
        "dependants": dependants(records, rid),
    }


def dependants(records, rid):
    """Transitive records that declare a reliance on rid through the declared fields (BFS)."""
    reverse = {}
    for src_id, copies in records.items():
        for c in copies:
            for f in DEPENDANT_FIELDS:
                for target in ids_of(c["fields"].get(f, "")):
                    reverse.setdefault(target, set()).add(src_id)
    seen = {rid}
    frontier = [rid]
    while frontier:
        node = frontier.pop(0)
        for src_id in sorted(reverse.get(node, ())):
            if src_id not in seen:
                seen.add(src_id)
                frontier.append(src_id)
    seen.discard(rid)
    return sorted(seen)


def revisions(git, main):
    tags = []
    for name in git.run("for-each-ref", "--format=%(refname:short)", "refs/tags").split("\n"):
        if not name:
            continue
        commit = git.run("rev-parse", f"{name}^{{commit}}").strip()
        date = int(git.run("show", "-s", "--format=%ct", commit).strip())
        tags.append((name, commit, date))
    tags.sort(key=lambda t: (-t[2], t[0]))
    return ["HEAD"] + [name for name, _, _ in tags]


def remove_tree(path):
    def clear(func, p, _exc):
        os.chmod(p, stat.S_IWRITE)
        func(p)
    shutil.rmtree(path, onerror=clear)


def build(work):
    tmp = tempfile.mkdtemp(prefix="oracle-view-", dir=work)
    try:
        clone = os.path.join(tmp, "half-life-3")
        subprocess.run(
            ["git", "-c", "safe.directory=*", "clone", "-q", "--no-checkout", BUNDLE, clone],
            check=True, capture_output=True,
        )
        git = Git(clone)
        main = git.run("rev-parse", "--verify", "origin/main^{commit}").strip()
        records = load_records(git, main)
        parent = git.run("rev-parse", "--verify", f"{PARENT_CHECK[0]}^").strip()
        at_parent = load_records(git, parent)
        at_status = at_parent.get(PARENT_CHECK[1], [{}])[0].get("status")
        q = queue(records)
        result = {
            REPO_KEY: {
                "commit": main,
                "queue": {
                    "no_filter": [r["id"] for r in q],
                    "only_author": [r["id"] for r in q if "author" in r["needs"]],
                    "only_ready": [r["id"] for r in q if r["ready"]],
                },
                "inspect": {rid: inspect(records, rid) for rid in INSPECT_IDS},
                "at_parent_of_" + PARENT_CHECK[0]: {
                    "claim": PARENT_CHECK[1],
                    "commit": parent,
                    "status": at_status,
                },
                "revisions": revisions(git, main),
            }
        }
        return result
    finally:
        remove_tree(tmp)


def status_at(git, commit, path):
    """The raw `status` of the record file at a commit, or None when the file is absent there."""
    if not git.run("ls-tree", "--name-only", commit, path).strip():
        return None
    return front_matter(git.run("show", f"{commit}:{path}")).get("status", "")


def status_history(git, tip, path):
    """Commits (oldest first, topological) where the status of the file differs from every parent.

    A commit with no parent counts when the file exists there. Paths are followed as written, not
    across renames. Each entry is (first 7 hex digits of the commit, status).
    """
    out = []
    for line in git.run("rev-list", "--reverse", "--topo-order", "--parents", tip).split("\n"):
        parts = line.split()
        if not parts:
            continue
        commit, parents = parts[0], parts[1:]
        status = status_at(git, commit, path)
        if status is None:
            continue
        if all(status != status_at(git, p, path) for p in parents):
            out.append([commit[:7], status])
    return out


def live(repo):
    """Read-only oracle over a live checkout at its HEAD (no clone, no write to the repository)."""
    git = Git(repo)
    head = git.run("rev-parse", "--verify", "HEAD^{commit}").strip()
    records = load_records(git, head)
    q = queue(records)
    history = {}
    for rid in LIVE_HISTORY_IDS:
        copies = records.get(rid)
        if not copies or len(copies) != 1:
            raise SystemExit(f"{rid} must be declared by exactly one record at {head[:7]}")
        history[rid] = status_history(git, head, f"{copies[0]['kind']}/{rid}.md")
    return {
        LIVE_KEY: {
            "commit": head,
            "queue": {
                "no_filter": [r["id"] for r in q],
                "only_author": [r["id"] for r in q if "author" in r["needs"]],
            },
            "status_history": history,
        }
    }


def live_main(repo):
    result = live(repo)
    text = json.dumps(result, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
    with open(LIVE_OUT, "w", encoding="utf-8", newline="\n") as handle:
        handle.write(text)
    data = result[LIVE_KEY]
    print(f"wrote {os.path.relpath(LIVE_OUT, ROOT)} for {data['commit']}")
    print(f"queue no_filter {len(data['queue']['no_filter'])}, only_author {len(data['queue']['only_author'])}")
    for rid, entries in data["status_history"].items():
        print(f"status history {rid}: {len(entries)} entries")
    return 0


def main(argv):
    if argv[:1] == ["--live"] and len(argv) == 2:
        return live_main(argv[1])
    work = tempfile.gettempdir()
    if argv[:1] == ["--work"] and len(argv) == 2:
        work = argv[1]
    elif argv:
        raise SystemExit("usage: py -3 -B tools/oracle_view.py [--work DIR] | --live DIR")
    result = build(work)
    text = json.dumps(result, indent=2, sort_keys=True, ensure_ascii=False) + "\n"
    with open(OUT, "w", encoding="utf-8", newline="\n") as handle:
        handle.write(text)
    data = result[REPO_KEY]
    print(f"wrote {os.path.relpath(OUT, ROOT)}")
    print(f"queue no_filter {len(data['queue']['no_filter'])}, only_author {len(data['queue']['only_author'])}, "
          f"only_ready {len(data['queue']['only_ready'])}")
    print(f"revisions {len(data['revisions'])}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
