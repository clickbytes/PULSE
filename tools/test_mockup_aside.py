"""The column beside the text (viewer/widgets/Aside.css and Breadcrumb.css of the structured mockup).

A container query cannot read a variable, so the sheets write the width from which the column stands beside
the text as a number. It must stay page.beside_from of theme/tokens.json.

Run:  python -m unittest tools/test_mockup_aside.py
"""
import json
import re
import unittest
from pathlib import Path

FOLDER = Path(__file__).resolve().parent.parent / "design" / "mockup" / "workbench"
QUERY = re.compile(r"@container page \(min-width: (\d+)px\)")


class BesideFrom(unittest.TestCase):
    def test_the_sheets_repeat_the_token(self):
        wanted = json.loads((FOLDER / "theme" / "tokens.json").read_text(encoding="utf-8"))["page"]["beside_from"]
        for sheet in ("Aside.css", "Breadcrumb.css", "Document.css", "Figure.css"):
            with self.subTest(sheet=sheet):
                css = (FOLDER / "viewer" / "widgets" / sheet).read_text(encoding="utf-8")
                self.assertEqual([int(n) for n in QUERY.findall(css)], [wanted])


if __name__ == "__main__":
    unittest.main()
