"""Advance widths of a TrueType font, read with the standard library only.

Reads `head` (units per em), `hhea` and `hmtx` (advance widths) and `cmap` (formats 4 and 12).
Kerning and shaping are left out: a sum of advances is close enough to count the characters of a line.
"""
from __future__ import annotations

import struct
from pathlib import Path


def _tables(data: bytes) -> dict:
    count = struct.unpack_from(">H", data, 4)[0]
    out = {}
    for i in range(count):
        tag, _sum, offset, length = struct.unpack_from(">4sIII", data, 12 + 16 * i)
        out[tag.decode("latin-1")] = data[offset:offset + length]
    return out


def _cmap4(table: bytes, at: int) -> dict:
    segments = struct.unpack_from(">H", table, at + 6)[0] // 2
    ends = at + 14
    starts = ends + 2 * segments + 2
    deltas = starts + 2 * segments
    offsets = deltas + 2 * segments
    out = {}
    for i in range(segments):
        end, start, delta, offset = (struct.unpack_from(">H", table, base + 2 * i)[0]
                                     for base in (ends, starts, deltas, offsets))
        for code in range(start, min(end, 0xFFFE) + 1):
            if offset:
                glyph = struct.unpack_from(">H", table, offsets + 2 * i + offset + 2 * (code - start))[0]
                glyph = (glyph + delta) & 0xFFFF if glyph else 0
            else:
                glyph = (code + delta) & 0xFFFF
            if glyph:
                out[code] = glyph
    return out


def _cmap12(table: bytes, at: int) -> dict:
    groups = struct.unpack_from(">I", table, at + 12)[0]
    out = {}
    for i in range(groups):
        start, end, glyph = struct.unpack_from(">III", table, at + 16 + 12 * i)
        for code in range(start, end + 1):
            out[code] = glyph + code - start
    return out


def _cmap(table: bytes) -> dict:
    """Code point -> glyph, from the Unicode subtable with the widest reach."""
    found = {}
    for i in range(struct.unpack_from(">H", table, 2)[0]):
        platform, encoding, offset = struct.unpack_from(">HHI", table, 4 + 8 * i)
        form = struct.unpack_from(">H", table, offset)[0]
        if (platform == 0 or (platform == 3 and encoding in (1, 10))) and form in (4, 12):
            found[form] = offset
    if 12 in found:
        return _cmap12(table, found[12])
    if 4 in found:
        return _cmap4(table, found[4])
    raise ValueError("the font has no Unicode cmap of format 4 or 12")


def mean_advance(font: Path, sample: str) -> float:
    """The mean advance of the characters of `sample`, as a part of the size of the type."""
    tables = _tables(Path(font).read_bytes())
    units = struct.unpack_from(">H", tables["head"], 18)[0]
    metrics = struct.unpack_from(">H", tables["hhea"], 34)[0]
    glyphs = _cmap(tables["cmap"])
    total = 0
    for char in sample:
        glyph = glyphs.get(ord(char))
        if glyph is None:
            raise ValueError(f"the font has no glyph for {char!r}")
        total += struct.unpack_from(">H", tables["hmtx"], 4 * min(glyph, metrics - 1))[0]
    return total / len(sample) / units
