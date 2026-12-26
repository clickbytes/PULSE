"""No text of a map of connections lies on another text, a node or (for names) a link.

Boxes are computed in the units of the drawing from the coordinates in content/project/graphs.json
and the widths of the font, so the answer holds at every window size. wrap() and the sizes mirror
viewer/widgets/Graph.js.
"""
from __future__ import annotations

import json
import math
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import font_widths  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent
MODEL = ROOT / "design" / "mockup" / "workbench"
FONT = ROOT / "ui" / "assets" / "fonts" / "Inter-Regular.ttf"
CHARS = 19


def wrap(title: str) -> list:
    lines = []
    for word in title.split():
        if lines and len(lines[-1]) + 1 + len(word) <= CHARS:
            lines[-1] += " " + word
        else:
            lines.append(word)
    if len(lines) > 2:
        lines = [lines[0], lines[1][:CHARS - 1] + "\u2026"]
    return lines


def overlap(a, b) -> bool:
    return a[0] < b[2] and b[0] < a[2] and a[1] < b[3] and b[1] < a[3]


def clashes(graph: dict, records: dict, width) -> list:
    at = {n["id"]: (n["x"], n["y"]) for n in graph["nodes"]}
    names, circles, words = [], [], []
    for n in graph["nodes"]:
        x, y = at[n["id"]]
        record = records.get(n["id"], {})
        circles.append((n["id"], (x - 34, y - 34, x + 34, y + 34)))
        rows = [(n.get("label", n["id"]), 15, 54, 1.06)]
        if record.get("kind", n.get("kind")) != "Project":
            rows += [(line, 13, 72 + 15 * i, 1.0) for i, line in enumerate(wrap(n.get("caption") or record.get("title", n.get("title", ""))))]
        for text, size, down, bold in rows:
            half = width(text, size) * bold / 2
            names.append((f"{n['id']} '{text}'", (x - half, y + down - size * 0.8, x + half, y + down + size * 0.25)))
    for e in graph["edges"]:
        (x, y), (u, v) = at[e["a"]], at[e["b"]]
        d = math.hypot(u - x, v - y)
        cos, sin = (u - x) / d, (v - y) / d
        share = e.get("at", 0.5)
        mx = x + cos * 31 + (u - x - cos * 65) * share
        my = y + sin * 31 + (v - y - sin * 65) * share
        half = width(e["t"], 12) / 2 + 4
        words.append((f"word {e['a']}-{e['b']}", (mx - half, my - 9, mx + half, my + 9)))
    out = []
    texts = names + words
    for i, (a, box) in enumerate(texts):
        out += [f"{a} on {b}" for b, other in texts[i + 1:] if overlap(box, other) and a.split()[0] != b.split()[0]]
        if box[0] < 0 or box[2] > 820 or box[1] < 0 or box[3] > 400:
            out.append(f"{a} leaves the drawing")
    out += [f"{a} on node {b}" for a, box in words for b, other in circles if overlap(box, other)]
    out += [f"{a} on node {b}" for a, box in names for b, other in circles if a.split()[0] != b and overlap(box, other)]
    for e in graph["edges"]:
        (x, y), (u, v) = at[e["a"]], at[e["b"]]
        d = math.hypot(u - x, v - y)
        for k in range(101):
            s = 31 + (d - 65) * k / 100
            px, py = x + (u - x) * s / d, y + (v - y) * s / d
            hit = [a for a, b in names if b[0] < px < b[2] and b[1] < py < b[3]]
            if hit:
                out.append(f"link {e['a']}-{e['b']} through {hit[0]}")
                break
    return out


def text_width():
    data = FONT.read_bytes()
    tables = font_widths._tables(data)
    cmap = font_widths._cmap(tables["cmap"])
    em = int.from_bytes(tables["head"][18:20], "big")
    count = int.from_bytes(tables["hhea"][34:36], "big")
    advances = [int.from_bytes(tables["hmtx"][4 * i:4 * i + 2], "big") for i in range(count)]
    return lambda text, size: sum(advances[min(cmap.get(ord(c), 0), count - 1)] for c in text) * size / em


class Maps(unittest.TestCase):
    def test_no_text_lies_on_another(self) -> None:
        graphs = json.loads((MODEL / "content/project/graphs.json").read_text(encoding="utf-8"))["content"]
        records = json.loads((MODEL / "content/project/records.json").read_text(encoding="utf-8"))["content"]
        width = text_width()
        for name, graph in graphs.items():
            with self.subTest(name):
                self.assertEqual([], clashes(graph, records, width))


if __name__ == "__main__":
    unittest.main()
