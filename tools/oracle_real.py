#!/usr/bin/env python3
"""Independent test oracle for the PULSE real-repository fixtures (RA01-RA09).

Clones the three pinned bundles in fixtures/real into a temp folder and computes
every answer from git history, trees and blobs. RA01-RA08 go to
fixtures/real/expected.json; RA09 (record relations of half-life-3) goes to
fixtures/real/expected_relations.json. Without --write it prints the JSON and
exits 1 if a file differs from its computed content; --write saves both.
"""
import argparse
import hashlib
import json
import re
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
REAL = ROOT / "fixtures" / "real"
OUT = REAL / "expected.json"
RELATIONS_OUT = REAL / "expected_relations.json"
PINS = {  # key: (bundle name, pinned refs/heads/main commit)
    "PS": ("time-matters-paradox-studies", "4fc33a7f4332376b82e36e2fd82d855c9dd0b64c"),
    "HL3": ("half-life-3", "dfb5cec41d9df2a896a1897455ca6dd6311a4dd8"),
    "DEMO": ("half-life-3-demo", "a1233e4ffbfcebc3c3e8551c81e50b0c34d5917d"),
}
RECORD_DIRS = ("claims", "questions", "decisions", "tasks", "iterations", "sources")
RECORD_FILE = re.compile(r"[A-Z]-\d{4}\.md")
CLAIM_FILE = re.compile(r"claims/[A-Z]-\d{4}\.md")
PROVENANCE_PREFIX = "window.HL3_DATA = "
HL3_REPO = "clickbytes/half-life-3"
# Column order of data/inputs.tsv (its header comment line); see RA08 notes in the report.
INPUT_COLUMNS = ["path", "source", "version_or_access_date", "bytes", "sha256"]
# RA09: front-matter fields whose identifiers are declared edges, and body links to records.
ID = r"[A-Z]-[0-9]{4}"  # ASCII digits, as the Rust is_id check (src/record.rs)
DECLARED_FIELDS = ("assumes", "evidence", "sources", "blocks", "blocked_by", "answered_by",
                   "needs", "supersedes", "superseded_by", "question")
# D39 (docs/DECISIONS.md): an identifier is not glued to a letter or digit before it, nor to a
# digit after it (Rust: relations::bounded_ids). C-0012a cites C-0012; C-00123 and xC-0012 do not.
ID_IN_TEXT = re.compile(r"(?<![A-Za-z0-9])" + ID + r"(?![0-9])")
LINK = re.compile(r"\[[^\]]*\]\(([^)]*)\)")
LINK_TARGET_ID = re.compile(r"([A-Z]-\d{4})\.md$")
# RA11: prose identifiers in a record body, after Markdown link targets are removed.
LINK_TARGET = re.compile(r"\]\([^)]*\)")
PROSE_ID = re.compile(r"(?<![A-Za-z0-9])[A-Z]-\d{4}(?!\d)")


def run_git(args, repo=None):
    cmd = ["git", "-c", "safe.directory=*", "-c", "core.autocrlf=false"]
    return subprocess.run(cmd + (["-C", str(repo)] if repo is not None else []) + args, capture_output=True)


def git(repo, *args):
    proc = run_git(list(args), repo)
    if proc.returncode != 0:
        raise SystemExit(f"git {' '.join(args)} failed: {proc.stderr.decode('utf-8', 'replace')}")
    return proc.stdout.decode("utf-8")


def lines(repo, *args):
    return [line for line in git(repo, *args).splitlines() if line.strip()]


def blob(repo, rev, path):
    """Raw bytes of path at rev, or None when the path is absent there."""
    proc = run_git(["show", f"{rev}:{path}"], repo)
    return proc.stdout if proc.returncode == 0 else None


def text_at(repo, rev, path):
    data = blob(repo, rev, path)
    return None if data is None else data.decode("utf-8")


def sha_at(repo, rev, path):
    data = blob(repo, rev, path)
    return None if data is None else hashlib.sha256(data).hexdigest()


def tree(repo, rev):
    return set(lines(repo, "ls-tree", "-r", "--name-only", rev))


def is_ancestor(repo, older, newer):
    return run_git(["merge-base", "--is-ancestor", older, newer], repo).returncode == 0


def id_list(ids_text):
    """IDS.txt identifiers: blank lines and lines starting with '#' are skipped."""
    entries = (line.strip() for line in ids_text.splitlines())
    return [e for e in entries if e and not e.startswith("#")]


def front_matter(text):
    rows = text.splitlines()
    marks = [i for i, row in enumerate(rows) if row == "---"][:2]
    fields = {}
    if len(marks) == 2:
        for row in rows[marks[0] + 1:marks[1]]:
            key, sep, value = row.partition(":")
            if sep:
                fields[key.strip()] = value.strip()
    return fields


def statement(text):
    rows = text.splitlines()
    if "## Statement" not in rows:
        return None
    body = []
    for row in rows[rows.index("## Statement") + 1:]:
        if row.startswith("## "):
            break
        body.append(row)
    return "\n".join(body).strip()


def claim_id(path):
    return path[len("claims/"):-len(".md")]


def parse_record(text):
    """Front matter (fields, with continuation lines joined to their key) and body of a record."""
    rows = text.splitlines()
    marks = [i for i, row in enumerate(rows) if row == "---"][:2]
    if len(marks) != 2 or marks[0] != 0:
        raise SystemExit("record without front matter between the first two '---' lines")
    fields, last = {}, None
    for row in rows[marks[0] + 1:marks[1]]:
        if row[:1] in (" ", "\t") or row.startswith("- "):
            if last is None:
                raise SystemExit(f"continuation line before any key: {row!r}")
            fields[last] = fields[last] + "\n" + row
            continue
        key, sep, value = row.partition(":")
        if not sep:
            raise SystemExit(f"front matter line without a key: {row!r}")
        last = key.strip()
        fields[last] = value.strip()
    return fields, "\n".join(rows[marks[1] + 1:])


class Repo:
    """A clone plus its tags ordered by (commit time, tag name)."""

    def __init__(self, path):
        self.path = path
        keyed = sorted((int(git(path, "log", "-1", "--format=%ct", t)), t) for t in lines(path, "tag", "-l"))
        self.tags = [tag for _, tag in keyed]
        self.trees = {tag: tree(path, tag) for tag in self.tags}

    def first_tag(self, path):
        return next((t for t in self.tags if path in self.trees[t]), None)

    def tags_after(self, tag):
        return self.tags[self.tags.index(tag) + 1:]


def record_report(repo, rev):
    """RA01/RA02: record counts per directory, cross-checked against IDS.txt."""
    ids_text = text_at(repo, rev, "IDS.txt")
    if ids_text is None:
        raise SystemExit(f"no IDS.txt at {rev}")
    listed = set(id_list(ids_text))
    counts = {d: 0 for d in RECORD_DIRS}
    found = set()
    for path in tree(repo, rev):
        directory, _, name = path.rpartition("/")
        if directory in counts and RECORD_FILE.fullmatch(name):
            counts[directory] += 1
            found.add(name[:-len(".md")])
    return {"counts": counts, "ids_without_record": sorted(listed - found),
            "records_without_id": sorted(found - listed)}


def ra03(hl3):
    path = "claims/C-0012.md"
    trail, withdrawn, previous = [], None, None
    for i, commit in enumerate(lines(hl3.path, "log", "--reverse", "--format=%H", "--", path)):
        text = text_at(hl3.path, commit, path)
        status = front_matter(text).get("status") if text is not None else None
        if i == 0 or status != previous:
            trail.append({"commit": commit[:7], "status": status})
        if status == "withdrawn" and withdrawn is None:
            withdrawn = commit[:7]
        previous = status
    return {"status_changes": trail, "first_tag_containing_claim": hl3.first_tag(path),
            "withdrawn_commit": withdrawn}


def ra04(hl3):
    order = {c: i for i, c in enumerate(lines(hl3.path, "rev-list", "--reverse", "HEAD"))}
    claim_paths = sorted({p for p in lines(hl3.path, "log", "--all", "--format=", "--name-only", "--", "claims")
                          if CLAIM_FILE.fullmatch(p)})
    edits, reintroduced = [], []
    for path in claim_paths:
        commits = lines(hl3.path, "log", "--reverse", "--format=%H", "--", path)
        texts = [text_at(hl3.path, c, path) for c in commits]
        deleted_in = None  # set while the file is absent; a re-add ends that run
        for i in range(1, len(commits)):
            before, after, commit = texts[i - 1], texts[i], commits[i]
            if before is not None and after is None:
                deleted_in = commit[:7]
            elif before is None and after is not None and deleted_in is not None:
                reintroduced.append((order[commit], claim_id(path), deleted_in, commit[:7]))
                deleted_in = None
            elif before is not None and after is not None and statement(before) != statement(after):
                tag = hl3.first_tag(path)
                if tag is None:
                    klass = "unreleased"
                elif is_ancestor(hl3.path, commit, tag):
                    klass = "draft"
                else:
                    klass = "post-release"
                edits.append((order[commit], claim_id(path), commit[:7], tag, klass))
    edits.sort(key=lambda e: (e[0], e[1]))
    reintroduced.sort(key=lambda r: (r[0], r[1]))
    return {
        "edits": [{"claim": c, "commit": k, "first_tag": t, "class": kl} for _, c, k, t, kl in edits],
        "draft": sum(e[4] == "draft" for e in edits),
        "post_release": sum(e[4] == "post-release" for e in edits),
        "reintroduced_after_deletion": [{"claim": c, "deleted_in": d, "re_added_in": a}
                                        for _, c, d, a in reintroduced],
    }


def ra05(hl3):
    ids_main = set(id_list(text_at(hl3.path, "main", "IDS.txt")))
    files_main = tree(hl3.path, "main")
    out = {}
    for cid in ("C-0001", "C-0002"):
        path = f"claims/{cid}.md"
        deletions = [h[:7] for h in lines(hl3.path, "log", "--diff-filter=D", "--format=%H", "--", path)]
        out[cid] = {"deleted_in": deletions[0] if len(deletions) == 1 else deletions,
                    "id_in_ids_txt": cid in ids_main, "record_file_at_main": path in files_main}
    return out


def ra06(demo, hl3):
    source = text_at(demo.path, "main", "src/data/data.js")
    found = [row for row in source.splitlines() if row.startswith(PROVENANCE_PREFIX)]
    if len(found) != 1:
        raise SystemExit(f"expected one '{PROVENANCE_PREFIX}' line, found {len(found)}")
    body = found[0][len(PROVENANCE_PREFIX):].rstrip()
    entries = json.loads(body[:-1] if body.endswith(";") else body)["provenance"]
    upstream = [e for e in entries if e["repo"] == HL3_REPO]
    pinned_tags = sorted({e["tag"] for e in upstream})
    pinned_commits = sorted({e["commit"] for e in upstream})
    if len(pinned_commits) != 1:
        raise SystemExit(f"expected one pinned commit, found {pinned_commits}")
    pin = pinned_commits[0]
    added = [line.split("\t", 1)[1] for line in lines(hl3.path, "diff", "--name-status", "--diff-filter=A", pin, "main")]
    return {
        "pinned_tag": pinned_tags[0] if len(pinned_tags) == 1 else pinned_tags,
        "pinned_commit": pin[:7],
        "tags_after_pin": hl3.tags_after(pinned_tags[0]),
        "inputs_consumed": len(entries),
        "pins_ok_count": sum(sha_at(hl3.path, e["commit"], e["path"]) == e["sha256"] for e in upstream),
        "unchanged_count": sum(sha_at(hl3.path, "main", e["path"]) == e["sha256"] for e in upstream),
        "local_tables": sorted(e["table"] for e in entries if e["tag"] == "local"),
        "upstream_added_files": sorted(p for p in added if p.startswith(("claims/", "data/"))),
    }


def ra07(hl3):
    base = "v0.6.0"
    paths = [line.split("\t", 1)[1] for line in lines(hl3.path, "diff", "--name-status", "--diff-filter=A", base, "main")]
    base_claims = {p for p in hl3.trees[base] if CLAIM_FILE.fullmatch(p)}
    main_claims = {p for p in tree(hl3.path, "main") if CLAIM_FILE.fullmatch(p)}
    changes = []
    for path in sorted(base_claims & main_claims):  # only claims present at both ends
        old = front_matter(text_at(hl3.path, base, path)).get("status")
        new = front_matter(text_at(hl3.path, "main", path)).get("status")
        if old != new:
            changes.append({"claim": claim_id(path), "from": old, "to": new})
    return {
        "commits": len(lines(hl3.path, "rev-list", f"{base}..main")),
        "tags_after": hl3.tags_after(base),
        "claims_added": sorted(claim_id(p) for p in paths if CLAIM_FILE.fullmatch(p)),
        "data_files_added": sorted(p for p in paths if p.startswith("data/")),
        "status_changes": changes,
    }


def ra08(ps):
    files = tree(ps.path, "main")
    rows = []
    for line in text_at(ps.path, "main", "data/inputs.tsv").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        row = dict(zip(INPUT_COLUMNS, (line.split("\t") + [None] * 5)[:5]))
        if row["bytes"] is not None and row["bytes"].isdigit():
            row["bytes"] = int(row["bytes"])
        row["available_in_repo"] = row["path"] in files
        row["verified"] = (row["available_in_repo"] and row["sha256"] is not None
                           and sha_at(ps.path, "main", row["path"]) == row["sha256"].lower())
        rows.append(row)
    rows.sort(key=lambda r: r["path"])
    return {"inputs": rows, "verified_count": sum(r["verified"] for r in rows)}


def record_files(repo, rev):
    """RA09: record ID -> path for the record files of the six record directories at rev."""
    found = {}
    for path in tree(repo, rev):
        directory, _, name = path.rpartition("/")
        if directory in RECORD_DIRS and RECORD_FILE.fullmatch(name):
            if name[:-len(".md")] in found:
                raise SystemExit(f"two record files with ID {name[:-len('.md')]} at {rev}")
            found[name[:-len(".md")]] = path
    return found


def ra09(hl3):
    records = record_files(hl3.path, "main")
    edges = set()
    for rid, path in records.items():
        fields, body = parse_record(text_at(hl3.path, "main", path))
        for field in DECLARED_FIELDS:
            for target in ID_IN_TEXT.findall(fields.get(field, "")):
                if target != rid:
                    edges.add((rid, field, target))
        for raw in LINK.findall(body):
            target = raw.split()[0] if raw.split() else ""
            if target.startswith("http"):
                continue
            match = LINK_TARGET_ID.search(target.split("#", 1)[0])
            if match:
                edges.add((rid, "mentions", match.group(1)))
    ordered = sorted(edges)
    declared = {(s, t) for s, k, t in ordered if k != "mentions"}
    mentioned = {(s, t) for s, k, t in ordered if k == "mentions"}
    counts = {}
    for _, kind, _ in ordered:
        counts[kind] = counts.get(kind, 0) + 1
    return {
        "counts_by_kind": dict(sorted(counts.items())),
        "declared_only_count": sum(k != "mentions" and (s, t) not in mentioned for s, k, t in ordered),
        "dangling": [list(e) for e in ordered if e[2] not in records],
        "edge_count": len(ordered),
        "edges": [list(e) for e in ordered],
        "mentions_only_count": sum(k == "mentions" and (s, t) not in declared for s, k, t in ordered),
        "records": len(records),
    }


def ra11(hl3):
    records = record_files(hl3.path, "main")
    edges = set()
    for rid, path in records.items():
        _, body = parse_record(text_at(hl3.path, "main", path))
        for target in PROSE_ID.findall(LINK_TARGET.sub("]", body)):
            if target != rid:
                edges.add((rid, "cites", target))
    ordered = sorted(edges)
    targets = Counter(t for _, _, t in ordered)
    prefixes = Counter(t[0] for _, _, t in ordered)
    distinct_prefixes = Counter(t[0] for t in targets)
    return {
        "by_target_prefix": dict(sorted(prefixes.items())),
        "dangling": [list(e) for e in ordered if e[2] not in records],
        "dangling_count": sum(e[2] not in records for e in ordered),
        "distinct_targets": len(targets),
        "distinct_targets_by_prefix": dict(sorted(distinct_prefixes.items())),
        "edge_count": len(ordered),
        "edges": [list(e) for e in ordered],
        "records": len(records),
        "top_ten_targets": [[t, n] for t, n in sorted(targets.items(), key=lambda x: (-x[1], x[0]))[:10]],
    }


def compute():
    with tempfile.TemporaryDirectory() as tmp:
        heads = {}
        for key, (name, pin) in PINS.items():
            dest = Path(tmp) / key
            run_git(["clone", "--quiet", str(REAL / f"{name}.bundle"), str(dest)])
            git(dest, "checkout", "--quiet", "main")
            heads[key] = git(dest, "rev-parse", "main").strip()
            if heads[key] != pin:
                raise SystemExit(f"{key} main is {heads[key]}, expected pinned {pin}")
        ps, hl3, demo = (Repo(Path(tmp) / k) for k in ("PS", "HL3", "DEMO"))
        answers = {
            "RA01": record_report(ps.path, "main"),
            "RA02": record_report(ps.path, "v0.1.0"),
            "RA03": ra03(hl3),
            "RA04": ra04(hl3),
            "RA05": ra05(hl3),
            "RA06": ra06(demo, hl3),
            "RA07": ra07(hl3),
            "RA08": ra08(ps),
            "_meta": {"DEMO_main": heads["DEMO"], "HL3_main": heads["HL3"], "PS_main": heads["PS"]},
        }
        return {OUT: answers, RELATIONS_OUT: {"RA09": ra09(hl3), "RA11": ra11(hl3)}}


def render(obj):
    return json.dumps(obj, indent=2, sort_keys=True, ensure_ascii=False) + "\n"


def main():
    parser = argparse.ArgumentParser(description="PULSE real-fixture oracle (RA01-RA09).")
    parser.add_argument("--write", action="store_true",
                        help="write fixtures/real/expected.json and expected_relations.json")
    args = parser.parse_args()
    outputs = compute()
    # stdout: the computed answers of both files as one JSON object (written or compared alike)
    merged = {k: v for obj in outputs.values() for k, v in obj.items()}
    sys.stdout.buffer.write(render(merged).encode("utf-8"))
    status = 0
    for path, obj in outputs.items():
        text = render(obj)
        if args.write:
            with open(path, "w", encoding="utf-8", newline="") as handle:
                handle.write(text)
            print(f"wrote {path}", file=sys.stderr)
            continue
        if not path.exists():
            print(f"{path} missing; run with --write", file=sys.stderr)
            status = 1
            continue
        with open(path, encoding="utf-8", newline="") as handle:
            if handle.read() != text:
                print(f"{path} differs from computed output", file=sys.stderr)
                status = 1
            else:
                print(f"matches {path}", file=sys.stderr)
    return status


if __name__ == "__main__":
    sys.exit(main())
