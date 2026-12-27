"""The rules of tools/mockup_measure.py, on made-up facts of drawn pages. No browser."""
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mockup  # noqa: E402
import mockup_measure as mm  # noqa: E402

MODEL = Path(__file__).resolve().parent.parent / "design/mockup/workbench"
LIM = mm.limits(json.loads((MODEL / "theme/tokens.json").read_text(encoding="utf-8")))


def control(h=36, w=100, tag="button", classes=("button",), page=True, sentence=False, **more):
    return {"el": tag + "." + ".".join(classes), "name": "Go", "tag": tag, "classes": list(classes), "role": None,
            "w": w, "h": h, "page": page, "listed": False, "sentence": sentence, **more}


def area(parts=(500, 500), crumb=500, primaries=(), scroll=(900, 900), document=True, width=900, beside=False, column=712):
    return {"left": 300, "width": width, "scroll": list(scroll), "document": document, "beside": beside,
            "parts": [{"el": "section.section", "name": f"part {i}", "x": x, "w": column} for i, x in enumerate(parts)],
            "crumb": crumb, "primaries": list(primaries)}


def facts(**changes):
    """A page that keeps every rule, with what a test changes."""
    page = {"errors": [], "areas": [area()], "controls": [control()], "sizes": [{"el": "p", "size": 13, "text": "a", "svg": False}],
            "broken": [], "status": ["C-017"], "sideways": [1440, 1440], "canvas": 0}
    page.update(changes)
    return page


def rules(page):
    return [v["rule"] for v in mm.page_violations(page, LIM)[0]]


class Limits(unittest.TestCase):
    def test_the_numbers_come_from_the_theme(self):
        self.assertEqual((28, 36, 44, 24), (LIM["compact"], LIM["control"], LIM["item"], LIM["target"]))
        self.assertEqual([12, 13, 17, 20, 24], LIM["sizes"])

    def test_the_measured_pages_are_shots_of_the_model(self):
        self.assertLessEqual(set(mm.PAGES), set(mockup.manifest_of(MODEL)["shots"]))


class Rules(unittest.TestCase):
    def test_a_page_that_keeps_them(self):
        self.assertEqual(([], []), mm.page_violations(facts(), LIM))

    def test_heights(self):
        for h in (28, 36, 36.4):
            self.assertEqual([], rules(facts(controls=[control(h=h)])), h)
        for h in (26, 34, 38):
            self.assertEqual(["height"], rules(facts(controls=[control(h=h)])), h)
        self.assertEqual(["height"], rules(facts(controls=[control(h=34, tag="select", classes=())])))

    def test_44_and_more_is_for_rows_of_a_list(self):
        self.assertEqual([], rules(facts(controls=[control(h=48, classes=("item",))])))
        self.assertEqual([], rules(facts(controls=[control(h=48, listed=True)])))
        self.assertEqual(["height"], rules(facts(controls=[control(h=48)])))
        self.assertEqual([], rules(facts(controls=[control(h=44)])))

    def test_the_frame_has_no_named_height(self):
        self.assertEqual([], rules(facts(controls=[control(h=56, page=False)])))

    def test_small_targets_but_not_links_in_a_sentence(self):
        self.assertEqual(["target"], rules(facts(controls=[control(w=17, h=28)])))
        self.assertEqual(["target"], rules(facts(controls=[control(w=12, h=12, tag="circle", page=False)])))
        link = control(w=48, h=16, tag="a", classes=("cite",))
        self.assertEqual(["target"], rules(facts(controls=[link])))
        self.assertEqual([], rules(facts(controls=[{**link, "sentence": True}])))

    def test_parts_of_a_column_that_do_not_share_an_edge(self):
        found, _ = mm.page_violations(facts(areas=[area(parts=(500, 500, 516))]), LIM)
        self.assertEqual([("edge", "+16 px from the column", "part 2")], [(v["rule"], v["size"], v["name"]) for v in found])

    def test_a_breadcrumb_off_the_column(self):
        found, _ = mm.page_violations(facts(areas=[area(crumb=347)]), LIM)
        self.assertEqual([("div.breadcrumb", "-153 px from the column")], [(v["element"], v["size"]) for v in found])
        self.assertEqual([], rules(facts(areas=[area(crumb=500.8)])))

    def test_type_sizes_as_drawn(self):
        svg = {"el": "svg.plot text", "size": 11.6, "text": "0.2", "svg": True}
        self.assertEqual(["type"], rules(facts(sizes=[svg])))
        self.assertEqual(["type"], rules(facts(sizes=[{**svg, "size": 15}])))
        self.assertEqual([], rules(facts(sizes=[{**svg, "size": 12.05}])))

    def test_one_primary_button_and_three_status_items(self):
        self.assertEqual(["primary"], rules(facts(areas=[area(primaries=("Judge", "Run"))])))
        self.assertEqual([], rules(facts(status=["a", "b", "c"])))
        self.assertEqual(["status"], rules(facts(status=["a", "b", "c", "d"])))

    def test_words_and_sideways(self):
        self.assertEqual(["word"], rules(facts(broken=[{"el": "span", "word": "Repository", "cut": "Repositor/y"}])))
        self.assertEqual(["sideways"], rules(facts(areas=[area(scroll=(960, 900))])))
        self.assertEqual(["sideways"], rules(facts(sideways=[1500, 1440])))

    def test_a_page_that_does_not_open_fails(self):
        self.assertEqual(["open"], rules(facts(errors=["boom"])))
        found, unchecked = mm.page_violations(facts(errors=["boom"], failed=True, areas=[]), LIM)
        self.assertEqual(["open"], [v["rule"] for v in found])
        self.assertTrue(unchecked)


def point(equivalent="a row of figure.figure-table", shape=True, size=9):
    return control(w=size, h=size, tag="circle", classes=(), shape=shape, equivalent=equivalent)


class Drawings(unittest.TestCase):
    def test_a_small_shape_with_an_equivalent_control_is_excused_and_counted(self):
        page = facts(controls=[point(), point()])
        self.assertEqual([], rules(page))
        result = mm.judge({"1440x900": {"claim": page}}, LIM)
        self.assertIn("claim 1440x900: 0 violation(s); excused: 2 shapes in a drawing, the same choice by a row of figure.figure-table",
                      mm.report(result, LIM, ["1440x900"]))

    def test_a_shape_without_one_stays(self):
        self.assertEqual(["target"], rules(facts(controls=[point(equivalent=None)])))

    def test_only_shapes_of_a_drawing_are_excused(self):
        self.assertEqual(["target"], rules(facts(controls=[point(shape=False)])))

    def test_a_large_shape_is_not_counted(self):
        self.assertEqual([], mm.excused(facts(controls=[point(size=30)]), LIM))


class FullWidth(unittest.TestCase):
    # a column that starts at 332 in a page area that starts at 300
    def wide(self, **more):
        return facts(areas=[area(**{"parts": (332, 332), "crumb": 332, "column": 960, **more})])

    def test_it_is_not_compared_with_the_pages_to_read_and_is_named(self):
        result = mm.judge({"1440x900": {"claim": facts(), "question": facts(), "review": self.wide()}}, LIM)
        self.assertEqual([], result["violations"])
        self.assertEqual({"review": ["1440x900"]}, result["full_width"])
        self.assertIn("taken as full width (not compared with other pages): review",
                      mm.report(result, LIM, ["1440x900"]))

    def test_it_is_still_checked_within_itself(self):
        self.assertEqual(["edge"], rules(self.wide(parts=(332, 332, 348))))

    def test_its_breadcrumb_starts_where_its_column_starts(self):
        self.assertEqual([], rules(self.wide(parts=(500, 500), crumb=500)))
        found, _ = mm.page_violations(self.wide(parts=(500, 500), crumb=332), LIM)
        self.assertEqual([("div.breadcrumb", "-168 px from the column")], [(v["element"], v["size"]) for v in found])

    def test_a_page_with_a_second_column_fills_the_width(self):
        review = facts(areas=[{**area(parts=(332,), crumb=332, column=698), "shared": True}])
        result = mm.judge({"1440x900": {"claim": facts(), "question": facts(), "review": review}}, LIM)
        self.assertEqual([], result["violations"])
        self.assertEqual({"review": ["1440x900"]}, result["full_width"])

    def test_a_column_no_wider_than_reading_is_compared(self):
        result = mm.judge({"1100x800": {"claim": facts(), "question": facts(),
                                        "review": facts(areas=[area(parts=(400,), crumb=400, column=712)])}}, LIM)
        self.assertEqual(["edge"], [g["rule"] for g in result["violations"]])
        self.assertEqual({}, result["full_width"])


class NotChecked(unittest.TestCase):
    def test_what_cannot_be_looked_at_is_said(self):
        for changes, word in (({"areas": []}, "page area"), ({"areas": [area(document=False, parts=())]}, "no document"),
                              ({"areas": [area(crumb=None)]}, "breadcrumb"), ({"status": None}, "status bar"), ({"canvas": 1}, "canvas")):
            found, unchecked = mm.page_violations(facts(**changes), LIM)
            self.assertEqual([], found, changes)
            self.assertIn(word, " ".join(unchecked))


class AcrossPages(unittest.TestCase):
    def test_document_pages_keep_one_edge(self):
        pages = {"claim": facts(), "question": facts(), "lab": facts(areas=[area(parts=(505,), crumb=505)])}
        result = mm.judge({"1440x900": pages}, LIM)
        self.assertEqual([("edge", "+5 px from other pages", {"lab": ["1440x900"]})],
                         [(g["rule"], g["size"], g["at"]) for g in result["violations"]])
        self.assertEqual([0, 0, 1], [line["violations"] for line in result["pages"]])

    def test_another_panel_state_may_differ_and_is_said_but_an_aside_may_not(self):
        pages = {"claim": facts(), "question": facts(),
                 "problem": facts(areas=[area(parts=(400,), crumb=400, width=700)]),
                 "result": facts(areas=[area(parts=(350,), crumb=350, beside=True)])}
        result = mm.judge({"1920x1020": pages}, LIM)
        self.assertEqual([("edge", "-150 px from other pages", {"result": ["1920x1020"]})],
                         [(g["rule"], g["size"], g["at"]) for g in result["violations"]])
        self.assertEqual(1, len(result["unchecked"]))
        self.assertIn("problem", result["unchecked"][0])


class Report(unittest.TestCase):
    def test_cases_are_grouped_with_their_pages_and_windows(self):
        bad = facts(controls=[control(h=34)])
        result = mm.judge({"1440x900": {"claim": bad, "question": bad}, "1100x800": {"claim": bad, "question": facts()}}, LIM)
        self.assertEqual(1, len(result["violations"]))
        self.assertEqual(3, result["violations"][0]["count"])
        text = mm.report(result, LIM, ["1440x900", "1100x800"])
        self.assertIn("button.button  34 px high  \"Go\"  [claim, question (1440)]", text)
        self.assertIn("claim 1440x900: 1 violation(s)", text)
        self.assertIn("total: 3 violation(s) in 1 group(s), 4 page views", text)


if __name__ == "__main__":
    unittest.main()
