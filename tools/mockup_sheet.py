"""Contact sheets of pictures before and after a change.

Reads the PNG files of two folders, pairs them by name and draws each pair side by side (before left,
after right) under its name. More than PER_SHEET pairs go to numbered files: FILE-1.png, FILE-2.png.

Run:  python tools/mockup_sheet.py --before DIR --after DIR --out FILE.png [--names a,b] [--columns N] [--scale 0.5]
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

FONT = Path(__file__).resolve().parent.parent / "ui" / "assets" / "fonts" / "Inter-Regular.ttf"
PER_SHEET = 6
GAP = 16
INNER = 8  # between the two pictures of a pair
LINE = 30  # the height of one line of words
PAPER, INK, EMPTY, EDGE = (232, 232, 232), (0, 0, 0), (200, 200, 200), (120, 120, 120)


def font(size: int):
    try:
        return ImageFont.truetype(str(FONT), size)
    except OSError:
        return ImageFont.load_default()


def pictures(folder: Path) -> dict:
    return {p.stem: p for p in sorted(folder.glob("*.png"))}


def pair_names(before: dict, after: dict, wanted: str | None) -> list:
    """The names to draw: the wanted ones in their order, else all of both folders."""
    if wanted is None:
        return sorted(before.keys() | after.keys())
    return [n.strip().removesuffix(".png") for n in wanted.split(",") if n.strip()]


def scaled(path: Path | None, scale: float) -> Image.Image | None:
    if path is None:
        return None
    with Image.open(path) as image:
        size = (max(1, round(image.width * scale)), max(1, round(image.height * scale)))
        return image.convert("RGB").resize(size, Image.Resampling.LANCZOS)


def sheet(pairs: list, columns: int) -> Image.Image:
    """`pairs` is a list of (name, before or None, after or None)."""
    sizes = [i.size for _, a, b in pairs for i in (a, b) if i is not None]
    w, h = max((s[0] for s in sizes), default=320), max((s[1] for s in sizes), default=200)
    columns = max(1, min(columns, len(pairs)))
    rows = -(-len(pairs) // columns)
    cell_w, cell_h = 2 * w + INNER, 2 * LINE + h
    out = Image.new("RGB", (GAP + columns * (cell_w + GAP), GAP + rows * (cell_h + GAP)), PAPER)
    draw = ImageDraw.Draw(out)
    title, label, note = font(22), font(18), font(24)
    for index, (name, before, after) in enumerate(pairs):
        x = GAP + (index % columns) * (cell_w + GAP)
        y = GAP + (index // columns) * (cell_h + GAP)
        draw.text((x, y), name, font=title, fill=INK)
        for side, (word, image) in enumerate((("before", before), ("after", after))):
            left, top = x + side * (w + INNER), y + 2 * LINE
            draw.text((left, y + LINE), word, font=label, fill=INK)
            if image is None:
                draw.rectangle((left, top, left + w - 1, top + h - 1), fill=EMPTY, outline=EDGE, width=2)
                draw.text((left + w / 2, top + h / 2), "missing", font=note, fill=INK, anchor="mm")
            else:
                out.paste(image, (left, top))
    return out


def make(before: Path, after: Path, out: Path, names: str | None = None, columns: int = 1,
         scale: float = 0.5) -> list:
    """Writes the sheets and returns their paths."""
    a, b = pictures(before), pictures(after)
    wanted = pair_names(a, b, names)
    if not wanted or not any(n in a or n in b for n in wanted):
        raise ValueError(f"no PNG to show in {before} and {after}")
    out.parent.mkdir(parents=True, exist_ok=True)
    groups = [wanted[i:i + PER_SHEET] for i in range(0, len(wanted), PER_SHEET)]
    written = []
    for number, group in enumerate(groups, 1):
        path = out if len(groups) == 1 else out.with_name(f"{out.stem}-{number}{out.suffix}")
        sheet([(n, scaled(a.get(n), scale), scaled(b.get(n), scale)) for n in group], columns).save(path)
        written.append(path)
    return written


def main(argv: list | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--before", type=Path, required=True)
    parser.add_argument("--after", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--names", help="comma separated names of pictures, with or without .png")
    parser.add_argument("--columns", type=int, default=1, help="pairs side by side")
    parser.add_argument("--scale", type=float, default=0.5)
    args = parser.parse_args(argv)
    for folder in (args.before, args.after):
        if not folder.is_dir():
            parser.error(f"not a folder: {folder}")
    if args.scale <= 0 or args.columns < 1:
        parser.error("--scale and --columns must be positive")
    try:
        written = make(args.before, args.after, args.out, args.names, args.columns, args.scale)
    except ValueError as problem:
        print(problem, file=sys.stderr)
        return 2
    print("\n".join(map(str, written)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
