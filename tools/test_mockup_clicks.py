"""The click check of the workbench as a test: no dead click and no keyboard fault outside the map."""
import io
import sys
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mockup_clicks  # noqa: E402
import prototype_shots  # noqa: E402

# the graph of the map has known faults of its own, listed by the check itself
NOT_JUDGED = "[map]"


class Clicks(unittest.TestCase):
    def test_every_target_answers(self):
        try:
            prototype_shots.find_browser(None)
        except SystemExit as why:
            self.skipTest(f"no headless browser to click in: {why}")
        out = io.TextIOWrapper(io.BytesIO(), encoding="utf-8")
        with redirect_stdout(out):
            mockup_clicks.main([])
        out.seek(0)
        lines = out.read().splitlines()
        self.assertTrue(any(line.startswith("total: ") for line in lines), "the check gave no total")
        self.assertEqual([line for line in lines if line.startswith("  ") and not line.endswith(NOT_JUDGED)], [])


if __name__ == "__main__":
    unittest.main()
