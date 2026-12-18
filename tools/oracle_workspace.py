#!/usr/bin/env python3
"""Independent oracle for `pulse workspace`: submodule pins against checked-out HEADs.

Uses only git subprocesses, all local reads (nothing is fetched). It does not
reuse any Rust logic.

    py -3 -B tools/oracle_workspace.py [ROOT]
        print the oracle JSON {"rows": [...], "counts": {...}} for ROOT
        (default D:/Git)

    py -3 -B tools/oracle_workspace.py [ROOT] --compare RUST_JSON
        compare the oracle with a saved `pulse workspace` JSON and print the
        differences as JSON (exit 0 when nothing differs, 1 otherwise)
"""
import json
import os
import subprocess
import sys

DEFAULT_ROOT = "D:/Git"
COUNT_KEYS = {
    "pinned": "pinned",
    "ahead of pin": "ahead_of_pin",
    "behind pin": "behind_pin",
    "diverged from pin": "diverged",
    "pin not available locally": "pin_not_available",
    "not checked out": "not_checked_out",
    "no pin in HEAD": "no_pin",
}
COMPARED_FIELDS = ("state", "commits_between", "pinned", "head")
# Oracle name -> name in the Rust output. Divergence is reported as two one-sided counts.
SIDE_FIELDS = {"head_only_commits": "commits_only_in_head", "pin_only_commits": "commits_only_in_pin"}


def git(cwd, *args):
    proc = subprocess.run(
        ["git", "-c", "safe.directory=*", "-C", cwd, *args], capture_output=True
    )
    return proc.returncode, proc.stdout, proc.stderr.decode("utf-8", "replace")


def git_ok(cwd, *args):
    rc, out, err = git(cwd, *args)
    if rc != 0:
        raise SystemExit(f"git {' '.join(args)} failed in {cwd}: {err.strip()}")
    return out.decode("utf-8")


def submodules(root):
    """Return (name, path) pairs from .gitmodules as committed at HEAD."""
    if git(root, "cat-file", "-e", "HEAD:.gitmodules")[0] != 0:
        return []
    rc, out, err = git(
        root, "config", "-z", "--blob", "HEAD:.gitmodules",
        "--get-regexp", r"^submodule\..*\.path$",
    )
    if rc == 1 and not out:
        return []
    if rc != 0:
        raise SystemExit(f"git config failed: {err.strip()}")
    pairs = []
    for entry in out.decode("utf-8").split("\0"):
        if not entry:
            continue
        key, _, path = entry.partition("\n")
        name = key[len("submodule."):-len(".path")]
        pairs.append((name, path))
    return pairs


def pin_of(root, path):
    """Commit recorded for `path` in the root's HEAD tree, or None."""
    out = git_ok(root, "ls-tree", "-z", "HEAD", "--", path)
    for entry in out.split("\0"):
        if not entry:
            continue
        meta, _, entry_path = entry.partition("\t")
        mode, kind, sha = meta.split()
        if entry_path == path and kind == "commit":
            return sha
    return None


def count(sub, rev_range):
    return int(git_ok(sub, "rev-list", "--count", rev_range).strip())


def is_ancestor(sub, maybe_ancestor, rev):
    rc, _, err = git(sub, "merge-base", "--is-ancestor", maybe_ancestor, rev)
    if rc == 0:
        return True
    if rc == 1:
        return False
    raise SystemExit(f"merge-base failed in {sub}: {err.strip()}")


def inspect(root, path):
    row = {
        "path": path,
        "state": None,
        "commits_between": None,
        "pinned": None,
        "head": None,
        "pin_only_commits": None,
        "head_only_commits": None,
    }
    sub = os.path.join(root, path)
    if not os.path.exists(os.path.join(sub, ".git")):
        row["state"] = "not checked out"
        return row

    head = git_ok(sub, "rev-parse", "HEAD").strip()
    row["head"] = head[:7]
    pin = pin_of(root, path)
    if pin is None:
        row["state"] = "no pin in HEAD"
        return row
    row["pinned"] = pin[:7]

    if git(sub, "cat-file", "-e", pin + "^{commit}")[0] != 0:
        row["state"] = "pin not available locally"
        return row
    if pin == head:
        row["state"] = "pinned"
        row["commits_between"] = 0
        return row

    row["head_only_commits"] = count(sub, f"{pin}..{head}")
    row["pin_only_commits"] = count(sub, f"{head}..{pin}")
    if is_ancestor(sub, pin, head):
        row["state"] = "ahead of pin"
        row["commits_between"] = row["head_only_commits"]
    elif is_ancestor(sub, head, pin):
        row["state"] = "behind pin"
        row["commits_between"] = row["pin_only_commits"]
    else:
        row["state"] = "diverged from pin"
    return row


def oracle(root):
    rows = sorted((inspect(root, path) for _, path in submodules(root)),
                  key=lambda r: r["path"])
    counts = {key: 0 for key in COUNT_KEYS.values()}
    for row in rows:
        counts[COUNT_KEYS[row["state"]]] += 1
    return {"root": root, "rows": rows, "counts": counts}


def compare(ours, rust):
    rust_rows = {row["path"]: row for row in rust.get("rows", [])}
    our_rows = {row["path"]: row for row in ours["rows"]}
    differing = []
    for path in sorted(set(our_rows) | set(rust_rows)):
        if path not in rust_rows:
            differing.append({"path": path, "only_in": "oracle"})
            continue
        if path not in our_rows:
            differing.append({"path": path, "only_in": "rust"})
            continue
        fields = {}
        for field in COMPARED_FIELDS:
            a, b = our_rows[path].get(field), rust_rows[path].get(field)
            if a != b:
                fields[field] = {"oracle": a, "rust": b}
        for ours_key, rust_key in SIDE_FIELDS.items():
            a, b = our_rows[path].get(ours_key), rust_rows[path].get(rust_key)
            # The Rust output prints these only for diverged rows.
            if our_rows[path].get("state") == "diverged from pin" and a != b:
                fields[ours_key] = {"oracle": a, "rust": b}
        if fields:
            differing.append({"path": path, "fields": fields})

    rust_counts = rust.get("counts", rust)
    # A count the Rust output does not print is compared as 0 (it has no such state).
    counts_differing = {
        key: {"oracle": ours["counts"][key], "rust": rust_counts.get(key, 0)}
        for key in COUNT_KEYS.values()
        if ours["counts"][key] != rust_counts.get(key, 0)
    }
    return {
        "rows_compared": len(our_rows),
        "rows_in_rust": len(rust_rows),
        "differing_rows": differing,
        "differing_row_count": len(differing),
        "counts_differing": counts_differing,
    }


def main(argv):
    args = list(argv)
    rust_path = None
    if "--compare" in args:
        i = args.index("--compare")
        if i + 1 >= len(args):
            raise SystemExit("--compare needs a file")
        rust_path = args[i + 1]
        del args[i:i + 2]
    root = args[0] if args else DEFAULT_ROOT
    ours = oracle(root)
    if rust_path is None:
        print(json.dumps(ours, indent=2, sort_keys=True, ensure_ascii=False))
        return 0
    with open(rust_path, encoding="utf-8") as handle:
        rust = json.load(handle)
    result = compare(ours, rust)
    print(json.dumps(result, indent=2, sort_keys=True, ensure_ascii=False))
    return 0 if result["differing_row_count"] == 0 and not result["counts_differing"] else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
