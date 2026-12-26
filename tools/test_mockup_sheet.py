"""Tests for tools/mockup_sheet.py on small generated pictures. Needs Pillow.

Run:  python -m unittest tools/test_mockup_sheet.py
"""
from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
try:
    from PIL import Image
    import mockup_sheet
except ImportError:  # CI without Pillow
    Image = mockup_sheet = None

RED, BLUE = (255, 0, 0), (0, 0, 255)


@unittest.skipIf(Image is None, "Pillow is not installed")
class Sheets(unittest.TestCase):
    def setUp(self) -> None:
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.before, self.after, self.out = self.root / "b", self.root / "a", self.root / "out" / "sheet.png"
        self.before.mkdir()
        self.after.mkdir()

    def put(self, folder: Path, name: str, colour) -> None:
        Image.new("RGB", (80, 60), colour).save(folder / f"{name}.png")

    def corner(self, image, side: int, row: int = 0):
        """The top left pixel of the picture `side` (0 before, 1 after) of pair `row`, at scale 0.5."""
        s = mockup_sheet
        return image.getpixel((s.GAP + side * (40 + s.INNER), s.GAP + row * (2 * s.LINE + 30 + s.GAP) + 2 * s.LINE))

    def test_a_pair_stands_before_left_after_right(self) -> None:
        self.put(self.before, "one", RED)
        self.put(self.after, "one", BLUE)
        self.assertEqual(mockup_sheet.make(self.before, self.after, self.out), [self.out])
        with Image.open(self.out) as image:
            self.assertEqual((self.corner(image, 0), self.corner(image, 1)), (RED, BLUE))

    def test_a_missing_picture_is_an_empty_box(self) -> None:
        self.put(self.before, "one", RED)
        self.put(self.after, "two", BLUE)
        mockup_sheet.make(self.before, self.after, self.out)
        with Image.open(self.out) as image:
            self.assertEqual(self.corner(image, 0), RED)
            self.assertEqual(self.corner(image, 1), mockup_sheet.EDGE)
            self.assertEqual(self.corner(image, 1, row=1), BLUE)

    def test_more_than_six_pairs_are_numbered(self) -> None:
        for n in range(7):
            self.put(self.before, f"p{n}", RED)
        written = mockup_sheet.make(self.before, self.after, self.out)
        self.assertEqual([p.name for p in written], ["sheet-1.png", "sheet-2.png"])
        self.assertTrue(all(p.is_file() for p in written))

    def test_names_and_columns(self) -> None:
        for n in "abc":
            self.put(self.before, n, RED)
        self.assertEqual(mockup_sheet.pair_names({"a": 1, "b": 1}, {"c": 1}, None), ["a", "b", "c"])
        self.assertEqual(mockup_sheet.pair_names({}, {}, "c.png, a"), ["c", "a"])
        mockup_sheet.make(self.before, self.after, self.out, names="c,a", columns=2)
        with Image.open(self.out) as image:
            self.assertEqual(image.width, mockup_sheet.GAP + 2 * (2 * 40 + mockup_sheet.INNER + mockup_sheet.GAP))

    def test_nothing_to_show(self) -> None:
        arguments = ["--before", str(self.before), "--after", str(self.after), "--out", str(self.out)]
        self.assertEqual(mockup_sheet.main(arguments), 2)
        self.assertFalse(self.out.exists())


if __name__ == "__main__":
    unittest.main()
