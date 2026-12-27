"""Tests of tools/docs.py on small folders, and the check of the real documents."""
import tempfile
import unittest
from pathlib import Path

import docs

GROUPS = (("Start here", "ONE TWO"),)
CURRENT = "**Status: current** · checked against the code 2026-12-27"


class Documents(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        (self.root / "docs").mkdir()

    def write(self, name, text):
        (self.root / name).write_text(text, encoding="utf-8", newline="\n")

    def found(self):
        self.write("docs/README.md", docs.index(self.root, GROUPS))
        return list(docs.problems(self.root, GROUPS))

    def test_documents_in_order_give_no_problem(self):
        self.write("docs/ONE.md", f"# One\n\n{CURRENT}\n\nSee [two](TWO.md#a-part), [here](#later) and [there](#old).\n\n<a id=\"old\"></a>\n\n## Later\n")
        self.write("docs/TWO.md", "# Dwa\n\n**Stan: zapis** z 2026-12-15 · nieaktualizowany\n\n## A part\n")
        self.write("docs/PLAN.md", "# Plan\n\n**Status: plan** · done: a; left: b\n")
        self.assertEqual(self.found(), [])

    def test_the_index_groups_by_state_and_says_what_is_left_of_a_plan(self):
        self.write("docs/ONE.md", f"# One\n\n{CURRENT}\n")
        self.write("docs/TWO.md", "# Two\n\n**Status: record** of 2026-12-15\n")
        self.write("docs/PLAN.md", "# Plan\n\n**Status: plan** · done: a; left: b\n")
        text = docs.index(self.root, GROUPS)
        places = [text.index(part) for part in
                  ("## Start here", "[One](ONE.md)", "## Plans", "[Plan](PLAN.md): done: a; left: b", "## Records", "[Two](TWO.md)")]
        self.assertEqual(places, sorted(places))

    def test_each_fault_is_named(self):
        for text, words in (
            ("# One\n\nNo state here.\n", "does not say Status"),
            (f"# One\n\nFirst words.\n\n{CURRENT}\n", "does not say Status"),
            (f"# One\n\n{CURRENT}\n\n[gone](GONE.md)\n", "no file for the link GONE.md"),
            (f"# One\n\n{CURRENT}\n\n[part](#nowhere)\n", "no heading for the link #nowhere"),
            (f"# One\n\n{CURRENT}\n\nStart `C:/Users/somebody/x`.\n", "names a folder of one computer"),
        ):
            with self.subTest(words=words):
                self.write("docs/ONE.md", text)
                found = self.found()
                self.assertEqual(len(found), 1, found)
                self.assertIn(words, found[0])

    def test_a_current_document_outside_the_groups_is_named(self):
        self.write("docs/LOST.md", f"# Lost\n\n{CURRENT}\n")
        self.assertIn("stands in no group", " ".join(self.found()))

    def test_a_decision_number_used_twice_is_named(self):
        self.write("docs/DECISIONS.md", "# Decisions\n\n**Status: plan**\n\n| D1 | a |\n| D2 | b |\n| D1 | c |\n")
        self.assertEqual(self.found(), ["docs/DECISIONS.md: D1 stands for two decisions"])

    def test_an_old_index_is_named(self):
        self.write("docs/ONE.md", f"# One\n\n{CURRENT}\n")
        self.found()
        self.write("docs/ONE.md", f"# Another title\n\n{CURRENT}\n")
        self.assertIn("differs from the documents", " ".join(docs.problems(self.root, GROUPS)))

    def test_links_in_code_are_left_alone(self):
        self.write("docs/ONE.md", f"# One\n\n{CURRENT}\n\n```\n[x](GONE.md)\n```\n")
        self.assertEqual(self.found(), [])


class TheDocumentsOfPulse(unittest.TestCase):
    def test_they_are_in_order(self):
        self.assertEqual(list(docs.problems(docs.ROOT)), [])


if __name__ == "__main__":
    unittest.main()
