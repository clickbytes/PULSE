#!/usr/bin/env python3
"""Independent test oracle for the time-matters claim registry (RA10).

Reads registry/*.toml from a live local clone (default D:/Git/physics/time-matters),
refusing unless its HEAD is the pinned commit. Computes the claim census at HEAD and
the status and statement history of the registry from git history, trees and blobs,
with the helpers of oracle_real.py. Without --write it prints the JSON and exits 1 if
it differs from fixtures/real/expected_registry.json; --write saves it.
"""
import argparse
import sys
import tomllib
from collections import Counter
from pathlib import Path

from oracle_real import git, lines, render, text_at

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "fixtures" / "real" / "expected_registry.json"
DEFAULT_REPO = "D:/Git/physics/time-matters"
PINNED_HEAD = "d5a13735bbb0a6959e480645c4eba931214e0908"


def registry_files(repo, rev):
    """registry/*.toml (direct children only) present in the tree at rev."""
    return sorted(p for p in lines(repo, "ls-tree", "-r", "--name-only", rev, "--", "registry")
                  if p.startswith("registry/") and "/" not in p[len("registry/"):] and p.endswith(".toml"))


def load_file(repo, rev, path):
    """Parsed TOML of path at rev, or None when the file does not decode or parse."""
    try:
        return tomllib.loads(text_at(repo, rev, path))
    except (UnicodeDecodeError, tomllib.TOMLDecodeError):
        return None


def claim_tables(repo, rev):
    """(path, claim table) for every parsable registry file at rev, plus the count of files skipped."""
    found, unparsable = [], 0
    for path in registry_files(repo, rev):
        data = load_file(repo, rev, path)
        if data is None:
            unparsable += 1
            continue
        for claim in data.get("claim", []):
            found.append((path, claim))
    return found, unparsable


def head_census(repo):
    """RA10 at HEAD: claim counts by status, kind and file, and the claims with assumes or evidence."""
    tables, unparsable = claim_tables(repo, "HEAD")
    ids = [c["id"] for _, c in tables]
    if len(ids) != len(set(ids)):
        raise SystemExit(f"duplicate claim ids at HEAD: {sorted(i for i, n in Counter(ids).items() if n > 1)}")
    for _, claim in tables:
        for field in ("assumes", "evidence"):
            if not isinstance(claim.get(field, []), list):
                raise SystemExit(f"{claim['id']}: {field} is not a list")
    return {
        "claims": len(tables),
        "status_counts": dict(sorted(Counter(c["status"] for _, c in tables).items())),
        "kind_counts": dict(sorted(Counter(c["kind"] for _, c in tables).items())),
        "claims_per_file": dict(sorted(Counter(p for p, _ in tables).items())),
        "with_assumes": sum(bool(c.get("assumes")) for _, c in tables),
        "with_evidence": sum(bool(c.get("evidence")) for _, c in tables),
    }, unparsable


def claim_states(repo, rev):
    """claim id -> (status, statement) for every parsable registry file at rev, plus the files skipped."""
    tables, unparsable = claim_tables(repo, rev)
    states = {}
    for _, claim in tables:
        if claim["id"] in states:
            raise SystemExit(f"duplicate claim id {claim['id']} at {rev}")
        states[claim["id"]] = (claim["status"], claim.get("statement"))
    return states, unparsable


def history(repo):
    """RA10 history: transitions and statement edits between consecutive registry commits."""
    commits = lines(repo, "log", "--reverse", "--format=%H", "--", "registry")
    transitions, statement_edits, unparsable = [], [], 0
    previous = None
    for commit in commits:
        states, skipped = claim_states(repo, commit)
        unparsable += skipped
        if previous is not None:
            for cid in sorted(set(states) & set(previous)):
                old_status, old_text = previous[cid]
                new_status, new_text = states[cid]
                if old_status != new_status:
                    transitions.append([cid, commit[:7], old_status, new_status])
                if old_text != new_text:
                    statement_edits.append([cid, commit[:7]])
        previous = states
    pairs = Counter(f"{old}->{new}" for _, _, old, new in transitions)
    return {
        "commits_touching_registry": len(commits),
        "status_transitions": len(transitions),
        "claims_with_transition": len({t[0] for t in transitions}),
        "transition_pairs": dict(sorted(pairs.items())),
        "statement_edits": statement_edits,
        "transitions": transitions,
    }, unparsable


def compute(repo):
    head = git(repo, "rev-parse", "HEAD").strip()
    if head != PINNED_HEAD:
        raise SystemExit(f"{repo} HEAD is {head}, expected pinned {PINNED_HEAD}; refusing")
    census, census_skipped = head_census(repo)
    hist, history_skipped = history(repo)
    return {"RA10": {**census, **hist, "head": head, "unparsable_files": history_skipped + census_skipped}}


def main():
    parser = argparse.ArgumentParser(description="PULSE RA10: time-matters claim registry oracle.")
    parser.add_argument("--repo", default=DEFAULT_REPO,
                        help="local clone of time-matters; its HEAD must be the pinned commit")
    parser.add_argument("--write", action="store_true", help="write fixtures/real/expected_registry.json")
    args = parser.parse_args()
    obj = compute(Path(args.repo))
    text = render(obj)
    sys.stdout.buffer.write(text.encode("utf-8"))
    if args.write:
        with open(OUT, "w", encoding="utf-8", newline="") as handle:
            handle.write(text)
        print(f"wrote {OUT}", file=sys.stderr)
        return 0
    if not OUT.exists():
        print(f"{OUT} missing; run with --write", file=sys.stderr)
        return 1
    with open(OUT, encoding="utf-8", newline="") as handle:
        if handle.read() != text:
            print(f"{OUT} differs from computed output", file=sys.stderr)
            return 1
    print(f"matches {OUT}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
