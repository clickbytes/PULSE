"""Writes the radiocarbon example lab from its published sources.

usage: python docs/examples/radiocarbon/build.py <intcal20.14c>

The curve file is https://intcal.org/curves/intcal20.14c (Reimer et al. 2020, CC BY 4.0).
The 1949 numbers are Table 1 of Arnold and Libby, typed below. See README.md.
"""
import hashlib
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CURVE_SHA256 = "974a66649f2ac8a53e6c99e256b019ac6982f999b12dcf7193162d4c1c09168e"
LIMIT = 10.0  # percent: "constant to within about 10 percent", Arnold and Libby 1949
ZERO_AGE = 12.5  # cpm/g of new wood; the paper's "expected" column gives 12.49 to 12.58
LIBBY_MEAN_LIFE = 8033  # years; a radiocarbon age is -8033 ln(F) by convention
MEAN_LIFE = 8267  # years, half-life 5730

# id, known age in years, average, single counts (cpm per gram of carbon)
KNOWN = [
    ("TreeRing", 1372, 10.99, [11.10, 11.52, 11.34, 10.15, 11.08]),
    ("Ptolemy", 2149, 9.5, [9.5]),
    ("Tayinat", 2624, 9.18, [8.97, 9.03, 9.53]),
    ("Redwood", 2928, 8.68, [8.81, 8.56]),
    ("Sesostris", 3792, 7.97, [7.73, 8.21]),
    ("ZoserSneferu", 4600, 7.04, [7.88, 7.36, 6.95, 7.42, 6.26]),
]


def digest(data):
    return hashlib.sha256(data).hexdigest()


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    data = text.encode("utf-8")
    path.write_bytes(data)
    return digest(data)


def as_json(value):
    return json.dumps(value, indent=1, ensure_ascii=False) + "\n"


def description(name, data, title, age_title, several):
    """What the CSV's columns are. A chart labels its horizontal axis from shape.x; no rule reads it."""
    fields = [{"name": "id", "type": "string"},
              {"name": "age", "type": "integer", "unit": "years", "title": age_title},
              {"name": "s", "type": "number"},
              {"name": "observed", "type": "number"}]
    if several:
        fields.append({"name": "grid", "type": "string"})
    return {"pulse": "data-v1", "name": name, "title": title, "path": f"{name}.csv", "format": "csv",
            "hash": f"sha256:{data}", "schema": {"fields": fields},
            "shape": {"kind": "series", "x": "age", "y": ["observed"]}}


def bundle(folder, name, project, claim, alias, rows, views, titles, grid=None, history=None):
    """One contract, its CSV with the description of its columns and, if given, its history.
    Returns the declaration's file fields."""
    several = len(views) > 1
    lines = ["id,age,s,observed" + (",grid" if several else "")]
    for key, age, s, observed, token in rows:
        lines.append(f"{key},{age},{s!r},{observed!r}" + (f",{token}" if several else ""))
    data = write(HERE / folder / f"{name}.csv", "\n".join(lines) + "\n")
    write(HERE / folder / f"{name}.data.json", as_json(description(name, data, *titles, several)))
    contract = {
        "contract": 1,
        "synthetic": False,
        "scope": {"lab": "radiocarbon", "project": project},
        "claim": dict(zip(("alias", "revision", "text"), claim)),
        "dataset": {"alias": alias, "revision": 1, "file": f"{name}.csv", "key": "id",
                    "sha256": data, "required_ids": [r[0] for r in rows]},
        "rule": "exp-v1", "unit": "percent", "threshold": LIMIT, "comparison": "absolute",
        "views": views,
    }
    if grid:
        contract["grid"] = dict(zip(("start", "step", "end"), grid))
    contract_sha = write(HERE / folder / f"{name}.json", as_json(contract))
    out = {"manifest": f"{name}.json", "dataset": f"{name}.csv"}
    if history:
        sha = write(HERE / folder / f"{name}.history.json", as_json(history))
        out["history"] = {"format": "research-history-v1", "path": f"{name}.history.json", "sha256": sha,
                          "contract_sha256": contract_sha, "dataset_sha256": data,
                          "artifact_experiment": history["experiment"]}
    return out


def known_age(half_life, name, claim, alias, history=None):
    def s(age):
        return -age * math.log(2) / half_life

    rows, averages, counts = [], [], []
    for key, age, average, singles in KNOWN:
        averages.append(key)
        rows.append((key, age, s(age), round(average / ZERO_AGE, 6), "averages"))
        for n, value in enumerate(singles, 1):
            counts.append(f"{key}-{n}")
            rows.append((f"{key}-{n}", age, s(age), round(value / ZERO_AGE, 6), "counts"))
    return bundle("known-age", name, "known-age", claim, alias, rows,
                  {"averages": averages, "counts": counts},
                  (f"Wood of known age, half-life {half_life} years", "Known age"), history=history)


def tree_rings(curve, end, step, coarse, name, claim, alias, history=None):
    ages = list(range(end, -1, -step))
    rows = []
    for age in ages:
        both = coarse and age % coarse == 0
        rows.append((f"BP{age:05}", age, -age / MEAN_LIFE, round(math.exp(-curve[age] / LIBBY_MEAN_LIFE), 6),
                     "both" if both else f"every-{step}"))
    views = {f"every-{step}": [r[0] for r in rows]}
    if coarse:
        views[f"every-{coarse}"] = [r[0] for r in rows if r[4] == "both"]
    return bundle("tree-rings", name, "tree-rings", claim, alias, rows, views,
                  (f"IntCal20, last {end:,} years", "Calendar age before 1950"),
                  grid=(-end / MEAN_LIFE, step / MEAN_LIFE, 0.0), history=history)


def main():
    raw = Path(sys.argv[1]).read_bytes()
    if digest(raw) != CURVE_SHA256:
        sys.exit("this is not the curve file the example was made from")
    curve = {}
    for line in raw.decode("utf-8").splitlines():
        if line and not line.startswith("#"):
            age, radiocarbon, *_ = line.split(",")
            curve[int(age)] = float(radiocarbon)

    libby = ("C-101", 1, "Wood of known age, up to 4600 years old, has the radiocarbon that steady decay "
                         "(half-life 5720 years) predicts, to within 10%.")
    modern = ("C-102", 1, "The 1949 measurements still agree to within 10% when the half-life is 5730 years.")
    early = ("C-201", 1, "The radiocarbon level of the air stayed within 10% of its standard value over the "
                         "last 20,000 years.")
    narrowed = ("C-201", 2, "The radiocarbon level of the air stayed within 10% of its standard value over the "
                            "last 9,000 years.")

    known_history = {
        "synthetic": False, "claim": "C-101", "experiment": "EXP-101",
        "milestones": [
            ["1949-12-23", "Proposed", "Arnold and Libby publish six samples of known age and call the agreement satisfactory for wood up to 4600 years."],
            ["EX-1", "Formalized", "This example takes the 10 percent named in the paper as the limit."],
            ["EX-2", "Supported", "All six averages are within the limit."],
            ["EX-3", "Contested", "Two of the 18 single counts are over the limit, both from the tombs of Zoser and Sneferu."],
        ],
        "revision_history": [{"revision": 1, "from": "1949-12-23", "scope": "wood up to 4600 years old", "covers": "range"}],
        "runs": [
            {"id": "RUN-101", "at": "EX-2", "view": "averages", "finding": "F-101"},
            {"id": "RUN-102", "at": "EX-3", "view": "counts", "finding": "F-102", "sample": "ZoserSneferu-5", "shared_inputs": "RUN-101"},
        ],
        "relations": [
            ["F-101", "supports", "C-101@1", "averages of one to five counts"],
            ["F-102", "challenges", "C-101@1", "single counts; the error given for the lowest one is 6.5%"],
            ["C-101@1", "tests", "H-01", "wood only"],
        ],
    }
    ring_history = {
        "synthetic": False, "claim": "C-201", "experiment": "EXP-201",
        "milestones": [
            ["1949-12-23", "Proposed", "Arnold and Libby: the oldest samples agree, so the cosmic ray intensity was constant to within about 10 percent for up to 20,000 years."],
            ["1958", "Preliminary", "De Vries shows with tree rings of known age that the level varied by up to 1 percent over the last 400 years."],
            ["1966", "Preliminary", "Stuiver and Suess publish tables of corrections for the years 1000 to 1800."],
            ["2020-08-12", "Contested", "The IntCal20 curve is published. In it the level first passes 10 percent about 7,130 years ago and is 43 percent above the standard 20,000 years ago."],
            ["EX-1", "Revised", "This example narrows the claim to the last 9,000 years."],
            ["EX-2", "Supported", "Every 500th year of the curve is within the limit."],
            ["EX-3", "Contested", "Every 50th year shows a peak over the limit that the 500-year steps miss."],
        ],
        "revision_history": [
            {"revision": 1, "from": "1949-12-23", "scope": "the last 20,000 years", "covers": "range"},
            {"revision": 2, "from": "EX-1", "scope": "the last 9,000 years", "covers": "range"},
        ],
        "runs": [
            {"id": "RUN-201", "at": "EX-2", "view": "every-500", "finding": "F-201"},
            {"id": "RUN-202", "at": "EX-3", "view": "every-50", "finding": "F-202", "sample": "BP07150", "shared_inputs": "RUN-201"},
        ],
        "relations": [
            ["F-201", "supports", "C-201@2", "every 500th year only"],
            ["F-202", "challenges", "C-201@2", "a short peak about 7,150 years ago"],
            ["C-201@2", "tests", "H-01", "northern hemisphere only"],
        ],
    }

    def experiment(key, node, repo, files, name, summary, claim, question, protocol):
        return {"id": key, "node": node, "repo": repo, **files, "name": name, "summary": summary,
                "claim": dict(zip(("revision", "name", "summary"), claim)),
                "lineage": {"question": dict(zip(("id", "name", "summary", "text"), question)),
                            "protocol": {"id": protocol[0], "revision": 1, "description": protocol[1]}}}

    solution = {
        "formatVersion": 1, "framework": "research-boilerplate", "labId": "radiocarbon",
        "solutionId": "radiocarbon-dating", "entry": "lab",
        "repositories": [{"id": "known-age-data", "name": "Known age, 1949"},
                         {"id": "tree-ring-data", "name": "Tree rings, 2020"}],
        "nodes": [
            {"id": "lab", "kind": "group", "name": "Radiocarbon dating", "children": ["known-age", "tree-rings"]},
            {"id": "known-age", "kind": "research", "name": "Known age, 1949", "bindings": [
                {"repo": "known-age-data", "role": "main", "root": "."}, {"repo": "known-age-data", "role": "data", "root": "."}]},
            {"id": "tree-rings", "kind": "research", "name": "Tree rings, 2020", "bindings": [
                {"repo": "tree-ring-data", "role": "main", "root": "."}, {"repo": "tree-ring-data", "role": "data", "root": "."}]},
        ],
        "experiments": [
            experiment("curve-of-knowns", "known-age", "known-age-data",
                       known_age(5720, "curve-of-knowns", libby, "D-101", known_history),
                       "Six samples of known age", "Old wood with a known date is measured and compared with what steady decay predicts.",
                       (1, "Old wood fits steady decay", "The radiocarbon left in dated wood is what its age predicts, give or take 10%."),
                       ("Q-method", "Does radiocarbon give the right age?", "Whether the method works on things whose age is already known.",
                        "Does the radiocarbon left in wood of known age match the amount that steady decay predicts?"),
                       ("known-age", "Divide each measured activity by 12.5 cpm/g and compare it with exp(s), where s is minus the known age times ln 2 over 5720 years.")),
            experiment("modern-half-life", "known-age", "known-age-data",
                       known_age(5730, "modern-half-life", modern, "D-102"),
                       "Same samples, newer half-life", "The 1949 numbers are checked again with the half-life of 5730 years.",
                       (1, "A newer half-life changes little", "Using 5730 instead of 5720 years does not spoil the agreement."),
                       ("Q-half-life", "Does the half-life matter here?", "Whether a slightly different decay rate changes the result.",
                        "Do the 1949 measurements still agree with prediction when the half-life is 5730 years?"),
                       ("known-age-5730", "Repeat the known-age comparison with a half-life of 5730 years.")),
            experiment("last-9000-years", "tree-rings", "tree-ring-data",
                       tree_rings(curve, 9000, 50, 500, "last-9000-years", narrowed, "D-201", ring_history),
                       "Every 500 and every 50 years", "The same curve is checked twice: in big steps and in small ones.",
                       (2, "Steady air for 9,000 years", "The share of radiocarbon in the air was never more than 10% off in the last 9,000 years."),
                       ("Q-steady", "Was the air always the same?", "Whether the share of radiocarbon in the air stayed level.",
                        "Did the radiocarbon level of the atmosphere stay close enough to constant for dating?"),
                       ("curve-steps", "Turn each radiocarbon age of IntCal20 into a fraction and compare it with exp(s), where s is minus the calendar age over 8267 years.")),
            experiment("last-20000-years", "tree-rings", "tree-ring-data",
                       tree_rings(curve, 20000, 1000, None, "last-20000-years", early, "D-202"),
                       "The range named in 1949", "The first, wider claim is checked against the modern curve.",
                       (1, "Steady air for 20,000 years", "The share of radiocarbon in the air was never more than 10% off in the last 20,000 years."),
                       ("Q-range", "How far back does it hold?", "Whether the range named in 1949 was right.",
                        "Does the 10 percent named in 1949 hold for 20,000 years?"),
                       ("curve-1000", "Compare IntCal20 with exp(s) at every 1000th year.")),
        ],
        "widgets": ["measurements", "changes", "dependencies"],
    }
    write(HERE / "radiocarbon.solution.json", as_json(solution))
    here = "docs/examples/radiocarbon"
    write(HERE / "local.json", as_json({"known-age-data": {"provider": "folder", "path": f"{here}/known-age"},
                                        "tree-ring-data": {"provider": "folder", "path": f"{here}/tree-rings"}}))


if __name__ == "__main__":
    main()
