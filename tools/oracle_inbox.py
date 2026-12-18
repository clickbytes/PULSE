"""Independent count of records that await attention (RA13). Plain regular expressions over the
files of a bundle at the pinned commit; no PULSE code. Writes fixtures/real/expected_inbox.json."""
import json, re, subprocess, sys, tempfile, pathlib

root = pathlib.Path(__file__).resolve().parent.parent
bundle = root / "fixtures/real/half-life-3.bundle"
tmp = pathlib.Path(tempfile.mkdtemp(prefix="oracle-inbox-"))
subprocess.run(["git", "clone", "-q", "--no-checkout", str(bundle), str(tmp / "r")], check=True)
git = lambda *a: subprocess.run(["git", "-c", "safe.directory=*", "-C", str(tmp / "r"), *a], capture_output=True, text=True, encoding="utf8", check=True).stdout
rev = "origin/main"
counts, ids, needs_author = {}, [], 0
for kind in ("claims", "questions", "decisions", "tasks", "iterations"):
    for p in git("ls-tree", "--name-only", rev, kind + "/").split():
        if not re.search(r"/[A-Z]-\d{4}\.md$", p):
            continue
        t = git("show", f"{rev}:{p}")
        head = t.split("---")[1] if t.startswith("---") else ""
        st = re.search(r"^status:\s*(\S+)", head, re.M)
        if st and st.group(1) in ("open", "proposed"):
            key = f"{kind} {st.group(1)}"
            counts[key] = counts.get(key, 0) + 1
            ids.append(re.search(r"^id:\s*(\S+)", head, re.M).group(1))
            nd = re.search(r"^needs:\s*\[(.*?)\]", head, re.M)
            if nd and "author" in [x.strip().casefold() for x in nd.group(1).split(",")]:
                needs_author += 1
out = {"RA13": {"count": len(ids), "counts": dict(sorted(counts.items())), "needs_author": needs_author, "ids": sorted(ids)}}
with open(root / "fixtures/real/expected_inbox.json", "w", encoding="utf8", newline="\n") as f:
    f.write(json.dumps(out, indent=2) + "\n")
print(json.dumps(out["RA13"]))
