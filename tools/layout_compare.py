"""Measure where the parts of the research window stand, in the mockup and in the program.

The mockup (design/mockup/workbench.html) is drawn headless in Chrome or Edge with the
fonts the program ships (ui/assets/fonts), so a difference in a picture is a difference in
layout and not in the font of the machine. The program is read from the test pictures
ui/tests/snapshots/workbench_first_view_<width>.png, which are the window right after start
without any margin around it.

Both pictures are measured the same way, from their pixels alone:

- the frame: the lines between the icon bar, the side panels, the pages, the bottom panel
  and the status bar;
- in each panel the rows of ink (text and icons) from the top down: where each starts,
  its middle and how far from the left edge of the panel it begins;
- the bands: rows filled with another ground than the panel has (a selected tree row,
  the head of a folding part, the head of a group of rows).

Usage:
    py -3 tools/layout_compare.py [--size 1440x900 ...] [--work DIR] [--reuse] [--tolerance 2]
                                  [--check] [--markdown] [--dump] [--browser PATH]
                                  [--picture NAME ...] [--state shot=NAME]

Without --size the three sizes of docs/PLAN-LAYOUT-WORKBENCH-PL.md are measured.
--check exits with 1 when a place differs by more than the tolerance (pixels).
--dump prints every row of ink and every band, to see what a number stands on.

Weights above 450 are drawn with Inter Medium, as the program draws them: the program has
no heavier face. Needs Pillow and numpy.
"""

from __future__ import annotations

import argparse
import base64
import json
import sys
import tempfile
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
MOCKUP = ROOT / "design" / "mockup" / "workbench.html"
TOKENS = ROOT / "design" / "mockup" / "workbench" / "theme" / "tokens.json"
FONTS = ROOT / "ui" / "assets" / "fonts"
PICTURES = ROOT / "ui" / "tests" / "snapshots"
SIZES = ["1200x760", "1440x900", "1920x1020"]
# The window right after start, and with a claim open: the second has a selected row and folding heads.
PROGRAM = ["workbench_first_view", "workbench_claim"]

# (family, file, the weights it stands for)
FACES = [
    ("Inter", "Inter-Regular.ttf", "100 450"),
    ("Inter", "Inter-Medium.ttf", "451 900"),
    ("JetBrains Mono", "JetBrainsMonoNL-Regular.ttf", "100 900"),
]

# How far a channel may be from a ground colour and still be that ground.
NEAR = 3
# A row of ink has at least this many pixels of ink.
INK_PIXELS = 2
# A band covers at least this share of the width of its panel.
BAND_SHARE = 0.3
# Rows of one band that text has cut apart are at most this far from each other.
BAND_GAP = 3
# The grounds a panel is built from; everything else is ink.
GROUNDS = ["chrome", "panel", "raised", "overlay", "hover", "selected", "line", "line_strong", "accent_soft"]


def colours() -> dict[str, tuple[int, int, int]]:
    tokens = json.loads(TOKENS.read_text(encoding="utf-8"))["colors"]
    out = {}
    for name, entry in tokens.items():
        value = entry["value"].lstrip("#")
        out[name] = tuple(int(value[i : i + 2], 16) for i in (0, 2, 4))
    return out


def with_fonts(work: Path) -> Path:
    """A copy of the mockup that carries the program's fonts; the file in design/ is not changed."""
    faces = []
    for family, name, weights in FACES:
        data = base64.b64encode((FONTS / name).read_bytes()).decode("ascii")
        faces.append(
            f"@font-face{{font-family:'{family}';font-weight:{weights};"
            f"src:url(data:font/ttf;base64,{data}) format('truetype');}}"
        )
    html = MOCKUP.read_text(encoding="utf-8")
    at = html.index("<style>")
    page = work / "workbench-with-fonts.html"
    page.write_text(html[:at] + "<style>" + "".join(faces) + "</style>" + html[at:], encoding="utf-8")
    return page


def draw_mockup(browser: str, page: Path, size: str, work: Path, fragment: str, reuse: bool) -> Path:
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import mockup  # noqa: E402  (its browser handling)
    import prototype_shots  # noqa: E402

    png = work / f"mockup_{size}.png"
    if reuse and png.is_file():
        return png
    url = page.as_uri() + (f"#{fragment}" if fragment else "")
    if not mockup.shoot_url(prototype_shots, browser, url, png, size, work):
        raise SystemExit(f"no picture of the mockup at {size}")
    return png


@dataclass
class Run:
    """Rows of ink that touch each other: a line of text, an icon, a row of a list."""

    top: int
    bottom: int
    left: int
    right: int

    @property
    def middle(self) -> float:
        return (self.top + self.bottom) / 2


@dataclass
class Band:
    ground: str
    top: int
    bottom: int
    left: int
    right: int


@dataclass
class Part:
    """One panel: its rectangle in the window, what stands in it."""

    left: int
    top: int
    right: int
    bottom: int
    runs: list[Run]
    bands: list[Band]
    # Rows that are a line over most of the width.
    lines: list[int]

    @property
    def width(self) -> int:
        return self.right - self.left + 1


class Picture:
    def __init__(self, path: Path, palette: dict[str, tuple[int, int, int]]):
        self.path = path
        self.pixels = np.asarray(Image.open(path).convert("RGB")).astype(np.int16)
        self.height, self.width = self.pixels.shape[:2]
        self.palette = palette

    def near(self, name: str, area=None) -> np.ndarray:
        pixels = self.pixels if area is None else self.pixels[area]
        return (np.abs(pixels - np.array(self.palette[name])).max(axis=2) <= NEAR)

    def frame(self) -> dict[str, int]:
        """The lines of the window. Each number is the first pixel after the line or bar."""
        line = self.near("line")
        accent = self.near("accent")
        tops = [y for y in range(8, 80) if line[y].mean() > 0.9]
        if not tops:
            raise SystemExit(f"{self.path}: no line under the top bar")
        top = tops[0] + 1
        status = next((y for y in range(self.height - 60, self.height) if accent[y].mean() > 0.6), None)
        if status is None:
            raise SystemExit(f"{self.path}: no status bar")
        inner = line[top + 2 : status - 2]
        columns = [x for x in range(self.width) if inner[:, x].mean() > 0.9]
        if len(columns) != 3:
            raise SystemExit(f"{self.path}: expected the icon bar and two side panels, found lines at {columns}")
        rail, left, right = columns
        centre = line[:, left + 1 : right]
        rows = [y for y in range(self.height // 2, status) if centre[y].mean() > 0.98]
        if not rows:
            raise SystemExit(f"{self.path}: no bottom panel")
        return {
            "top": top,
            "status": status,
            "rail_end": rail + 1,
            "left_end": left + 1,
            "right_start": right,
            "bottom_top": rows[0],
        }

    def part(self, left: int, top: int, right: int, bottom: int) -> Part:
        """What stands in the rectangle; `right` and `bottom` are the last pixels inside."""
        area = (slice(top, bottom + 1), slice(left, right + 1))
        ink = np.ones((bottom - top + 1, right - left + 1), dtype=bool)
        grounds = {}
        for name in GROUNDS:
            grounds[name] = self.near(name, area)
            ink &= ~grounds[name]
        runs, start = [], None
        counts = ink.sum(axis=1)
        for y, count in enumerate(list(counts) + [0]):
            if count >= INK_PIXELS and start is None:
                start = y
            elif count < INK_PIXELS and start is not None:
                columns = np.where(ink[start:y].any(axis=0))[0]
                runs.append(Run(top + start, top + y - 1, int(columns[0]), int(columns[-1])))
                start = None
        # The ground of the panel is the one most of it has.
        own = max(grounds, key=lambda name: grounds[name].sum())
        bands = []
        for name in ("selected", "overlay", "raised", "hover", "panel"):
            if name == own:
                continue
            share = grounds[name].mean(axis=1)
            start = None
            for y, value in enumerate(list(share) + [0.0]):
                if value >= BAND_SHARE and start is None:
                    start = y
                elif value < BAND_SHARE and start is not None:
                    columns = np.where(grounds[name][start:y].any(axis=0))[0]
                    band = Band(name, top + start, top + y - 1, int(columns[0]), int(columns[-1]))
                    last = bands[-1] if bands else None
                    # Text on a band can hide most of a row of it.
                    if last and last.ground == name and band.top - last.bottom <= BAND_GAP:
                        last.bottom = band.bottom
                        last.left, last.right = min(last.left, band.left), max(last.right, band.right)
                    else:
                        bands.append(band)
                    start = None
        bands.sort(key=lambda band: band.top)
        # The mark of the open tab lies on a part of the line under the tabs.
        lines = [top + int(y) for y in np.where(grounds["line"].mean(axis=1) >= 0.6)[0]]
        return Part(left, top, right, bottom, runs, bands, lines)


def pitch(runs: list[Run]) -> float | None:
    """The usual distance between the middles of neighbouring rows."""
    steps = [b.middle - a.middle for a, b in zip(runs, runs[1:])]
    return float(np.median(steps)) if steps else None


def list_start(runs: list[Run], after: int = 0) -> int | None:
    """Where rows of one height begin: the first of four rows that stand evenly apart."""
    for index in range(after, len(runs) - 3):
        steps = [runs[index + n + 1].middle - runs[index + n].middle for n in range(3)]
        if 18 <= steps[0] <= 40 and max(steps) - min(steps) <= 1.5:
            return index
    return None


def joined(runs: list[Run], gap: int = 6) -> Run | None:
    """The first row and what touches it: a framed code is a line, its text and a line again."""
    if not runs:
        return None
    row = Run(runs[0].top, runs[0].bottom, runs[0].left, runs[0].right)
    for other in runs[1:]:
        if other.top - row.bottom > gap:
            break
        row = Run(row.top, other.bottom, min(row.left, other.left), max(row.right, other.right))
    return row


def measure(picture: Picture) -> tuple[dict[str, float | None], dict[str, Part]]:
    frame = picture.frame()
    top, status = frame["top"], frame["status"]
    parts = {
        "left": picture.part(frame["rail_end"], top, frame["left_end"] - 2, status - 1),
        "right": picture.part(frame["right_start"] + 1, top, picture.width - 1, status - 1),
        "bottom": picture.part(frame["left_end"], frame["bottom_top"] + 1, frame["right_start"] - 1, status - 1),
    }
    out: dict[str, float | None] = {
        "frame: icon bar ends, x": frame["rail_end"],
        "frame: left panel, wide": frame["left_end"] - frame["rail_end"],
        "frame: right panel, wide": picture.width - frame["right_start"],
        "frame: pages start, y": top,
        "frame: bottom panel, high": status - frame["bottom_top"],
        "frame: status bar, high": picture.height - status,
    }

    def put(name: str, value: float | None, base: int = 0) -> None:
        out[name] = None if value is None else value - base

    def place(name: str, row: Run | None, base: int) -> None:
        put(f"{name}, from the left", row and row.left)
        put(f"{name}, middle y", row and row.middle, base)

    # Left: the head of the panel, the name of the lab, the line of counts, the switch, the tree.
    left = parts["left"]
    tree = list_start(left.runs, 3)
    for index, name in enumerate(["head", "lab name", "counts"]):
        place(f"left: {name}", left.runs[index] if index < len(left.runs) else None, top)
    switch = joined(left.runs[3:tree], gap=10**6) if tree else None
    put("left: switch, middle y", switch and switch.middle, top)
    put("left: switch, high", switch and switch.bottom - switch.top + 1)
    place("left: first tree row", left.runs[tree] if tree is not None else None, top)
    put("left: tree rows, pitch", pitch(left.runs[tree : tree + 8]) if tree is not None else None)
    chosen = next((band for band in left.bands if band.ground == "selected"), None)
    put("left: selected row, from the left", chosen and chosen.left)
    put("left: selected row, to the right edge", chosen and left.width - 1 - chosen.right)
    put("left: selected row, high", chosen and chosen.bottom - chosen.top + 1)

    # Right: the head, the first row of what is described, the first part that folds.
    right = parts["right"]
    place("right: head", right.runs[0] if right.runs else None, top)
    place("right: first row", joined(right.runs[1:]), top)
    # Further down a shadow can lie over the edge of what scrolls.
    under = [row.left for row in right.runs[1:9]]
    put("right: text, from the left", min(under) if under else None)
    heads = [band for band in right.bands if band.ground == "overlay"]
    put("right: first folding head, top y", heads[0].top if heads else None, top)
    put("right: first folding head, from the left", heads[0].left if heads else None)
    put("right: first folding head, to the right edge", right.width - 1 - heads[0].right if heads else None)
    put("right: first folding head, high", heads[0].bottom - heads[0].top + 1 if heads else None)

    # Bottom: the tabs, the line under them, the head of the first group, the rows under it.
    bottom = parts["bottom"]
    tabs = next((row for row in bottom.runs if row.bottom - row.top >= 8), None)
    place("bottom: tabs", tabs, bottom.top)
    # Where the head with the tabs ends; the rows are measured from there.
    body = bottom.lines[0] + 1 if bottom.lines else bottom.top
    put("bottom: head with the tabs, high", body, bottom.top)
    groups = [band for band in bottom.bands if band.ground == "raised"]
    group = groups[0] if groups else None
    put("bottom: first group head, under the tabs", group and group.top, body)
    put("bottom: first group head, from the left", group and group.left)
    put("bottom: first group head, high", group and group.bottom - group.top + 1)
    inside = [row for row in bottom.runs if group and group.top <= row.top <= group.bottom]
    put("bottom: first group head, text from the left", inside[0].left if inside else None)
    rows = [row for row in bottom.runs if group and row.top > group.bottom]
    if len(groups) > 1:
        rows = [row for row in rows if row.bottom < groups[1].top]
    place("bottom: first row of the group", rows[0] if rows else None, body)
    put("bottom: rows, pitch", pitch(rows))
    return out, parts


def number(value: float | None) -> str:
    if value is None:
        return "none"
    return f"{value:g}"


def dump(title: str, parts: dict[str, Part]) -> None:
    print(f"\n{title}")
    for name, part in parts.items():
        print(f"  {name}: x {part.left}..{part.right}, y {part.top}..{part.bottom}")
        for row in part.runs[:28]:
            print(f"    ink   y {row.top - part.top:4}..{row.bottom - part.top:<4} x {row.left:4}..{row.right}")
        for band in part.bands[:20]:
            print(
                f"    band  y {band.top - part.top:4}..{band.bottom - part.top:<4} "
                f"x {band.left:4}..{band.right:<4} {band.ground}"
            )


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--size", action="append", help="WIDTHxHEIGHT; repeatable")
    parser.add_argument("--work", help="folder for the pictures of the mockup; a temporary one when not given")
    parser.add_argument("--tolerance", type=float, default=2.0)
    parser.add_argument("--check", action="store_true", help="exit with 1 when a place differs by more")
    parser.add_argument("--markdown", action="store_true", help="print the table as Markdown")
    parser.add_argument("--dump", action="store_true", help="print every row of ink and every band")
    parser.add_argument("--browser", help="Chrome or Edge; found on its own when not given")
    parser.add_argument("--reuse", action="store_true", help="use the pictures of the mockup that --work already holds")
    parser.add_argument("--state", default="", help="what the mockup opens, as in its address: shot=NAME")
    parser.add_argument(
        "--picture",
        action="append",
        help="the program's picture, without _<width>.png; repeatable. Without it: " + ", ".join(PROGRAM),
    )
    args = parser.parse_args(argv)

    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import prototype_shots  # noqa: E402

    browser = prototype_shots.find_browser(args.browser)
    work = Path(args.work) if args.work else Path(tempfile.mkdtemp(prefix="pulse-layout-"))
    work.mkdir(parents=True, exist_ok=True)
    palette = colours()
    page = with_fonts(work)
    sizes = args.size or SIZES
    drawn = {}
    for size in sizes:
        drawn[size] = measure(Picture(draw_mockup(browser, page, size, work, args.state, args.reuse), palette))
        if args.dump:
            dump(f"mockup {size}", drawn[size][1])
    over = apart = places = 0
    for picture in args.picture or PROGRAM:
        real = {}
        for size in sizes:
            path = PICTURES / f"{picture}_{size.lower().split('x')[0]}.png"
            if not path.is_file():
                raise SystemExit(f"{path} is missing: run the picture tests of ui/tests/snapshot_workbench.rs")
            real[size] = measure(Picture(path, palette))
            if args.dump:
                dump(f"{picture} {size}", real[size][1])
        head = [f"{picture}: mockup / program"] + sizes
        rows = []
        for name in drawn[sizes[0]][0]:
            cells = [name]
            for size in sizes:
                a, b = drawn[size][0][name], real[size][0][name]
                places += 1
                mark = ""
                if a is None or b is None:
                    apart += a is not b
                    mark = " ?" if a is not b else ""
                elif abs(a - b) > args.tolerance:
                    over += 1
                    mark = f" ({b - a:+g})"
                cells.append(f"{number(a)} / {number(b)}{mark}")
            rows.append(cells)
        print()
        if args.markdown:
            print("| " + " | ".join(head) + " |")
            print("|" + "---|" * len(head))
            for cells in rows:
                print("| " + " | ".join(cells) + " |")
        else:
            widths = [max(len(row[i]) for row in [head] + rows) for i in range(len(head))]
            for cells in [head] + rows:
                print("  ".join(cell.ljust(widths[i]) for i, cell in enumerate(cells)).rstrip())
    print(
        f"\n{over} of {places} places differ by more than {args.tolerance:g} px; "
        f"{apart} stand in one picture only (?). Pictures of the mockup: {work}"
    )
    return 1 if args.check and (over or apart) else 0


if __name__ == "__main__":
    sys.exit(main())
