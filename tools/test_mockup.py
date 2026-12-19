"""Tests for tools/mockup.py: the path, text and condition engine, the check rules
(each with a failing and a passing tiny model) and the build.

Run:  py -3 -m unittest tools/test_mockup.py
"""

from __future__ import annotations

import copy
import hashlib
import json
import re
import sys
import tempfile
import unittest
from argparse import Namespace
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mockup  # noqa: E402
import mockup_framework  # noqa: E402
from mockup import MISSING, PathError  # noqa: E402

PROTO_TEXT = "<html>prototype</html>"


def ctx(state=None, scope=None, data=None) -> dict:
    return {"state": state or {}, "scope": scope or {}, "data": data or {}}


class PathTests(unittest.TestCase):
    def setUp(self) -> None:
        self.ctx = ctx(
            state={"lab": 1, "layout": [True, False], "folded": {"8": True}, "doc": "C-017"},
            scope={"p": {"n": "SEED", "tags": ["a", "b"]}, "p_i": 2},
            data={"labs": [{"name": "A", "jobs": [{"s": "done"}, {"s": "running"}]}, {"name": "B", "jobs": []}],
                  "seed": {"records": {"C-017": {"title": "Claim"}, "α": {"title": "alpha"}}}},
        )

    def test_state_scope_and_data(self):
        self.assertEqual(mockup.read("$lab", self.ctx), 1)
        self.assertEqual(mockup.read("@p.n", self.ctx), "SEED")
        self.assertEqual(mockup.read("@p_i", self.ctx), 2)
        self.assertEqual(mockup.read("labs[0].name", self.ctx), "A")

    def test_brackets_with_paths_and_quotes(self):
        self.assertEqual(mockup.read("labs[$lab].name", self.ctx), "B")
        self.assertEqual(mockup.read("$layout[0]", self.ctx), True)
        self.assertEqual(mockup.read("$folded[8]", self.ctx), True)
        self.assertEqual(mockup.read("seed.records['C-017'].title", self.ctx), "Claim")
        self.assertEqual(mockup.read('seed.records["α"].title', self.ctx), "alpha")
        self.assertEqual(mockup.read("seed.records[$doc].title", self.ctx), "Claim")
        self.assertEqual(mockup.read("labs[0].jobs[-1].s", self.ctx), "running")
        self.assertEqual(mockup.read("@p.tags[1]", self.ctx), "b")

    def test_missing_is_none_unless_strict(self):
        self.assertIsNone(mockup.read("labs[5].name", self.ctx))
        self.assertIsNone(mockup.read("$folded[3]", self.ctx))
        self.assertIs(mockup.resolve(mockup.parse_path("labs[5]"), self.ctx), MISSING)
        with self.assertRaises(PathError):
            mockup.read("labs[5].name", self.ctx, strict=True)

    def test_unknown_names_raise(self):
        for src in ("$nope", "@nope", "nope.x"):
            with self.assertRaises(PathError, msg=src):
                mockup.read(src, self.ctx)

    def test_bad_syntax_raises(self):
        for src in ("", "labs[", "labs[0", "labs.", "labs[0]x", "$", "a b", "labs['x]"):
            with self.assertRaises(PathError, msg=repr(src)):
                mockup.parse_path(src)


class TextTests(unittest.TestCase):
    def setUp(self) -> None:
        self.ctx = ctx(
            state={"sound": False, "zoom": 1.0, "n": 3},
            scope={"j": {"s": "done", "t": "Scan"}},
            data={"jobs": [{"s": "done", "on": True}, {"s": "running", "on": False}, {"s": "done", "on": True}],
                  "names": ["a", "b", "c"], "r": 0.34567},
        )

    def i(self, text, raw=False):
        return mockup.interpolate(text, self.ctx, raw=raw)

    def test_plain_and_paths(self):
        self.assertEqual(self.i("hello"), "hello")
        self.assertEqual(self.i("{@j.t} is {@j.s}"), "Scan is done")
        self.assertEqual(self.i("{$zoom}"), "1")  # a whole float prints without .0
        self.assertEqual(self.i("{$sound}"), "false")

    def test_escaped_braces(self):
        self.assertEqual(self.i("fn main() {{ }}"), "fn main() { }")

    def test_count_filters(self):
        self.assertEqual(self.i("{jobs|count}"), "3")
        self.assertEqual(self.i("{jobs|count:s=done}"), "2")
        self.assertEqual(self.i("{jobs|count:s!=done}"), "1")
        self.assertEqual(self.i("{jobs|count:on=true}"), "2")
        self.assertEqual(self.i("{jobs|count:s=none}"), "0")

    def test_formatting_filters(self):
        self.assertEqual(self.i("{r|fixed:4}"), "0.3457")
        self.assertEqual(self.i("{r|pct}"), "0.3%")
        self.assertEqual(self.i("{$sound|on_off}"), "off")
        self.assertEqual(self.i("{$n|on_off}"), "on")
        self.assertEqual(self.i("{@j.t|upper}"), "SCAN")
        self.assertEqual(self.i("{@j.t|lower}"), "scan")
        self.assertEqual(self.i("{names|join:, }"), "a, b, c")
        self.assertEqual(self.i("{names|join: / }"), "a / b / c")

    def test_missing_value_is_an_error_but_filters_tolerate_it(self):
        with self.assertRaises(PathError):
            self.i("{jobs[9].s}")
        self.assertEqual(self.i("{jobs[9].x|count}"), "0")

    def test_raw_returns_the_value(self):
        self.assertEqual(self.i("{jobs[0]}", raw=True), {"s": "done", "on": True})
        self.assertEqual(self.i("{@j.t}", raw=True), "Scan")
        self.assertEqual(self.i("x {@j.t}", raw=True), "x Scan")

    def test_syntax_errors(self):
        for text in ("{a", "a}", "{}", "{x|}"):
            with self.assertRaises(PathError, msg=text):
                self.i(text)
        self.assertIsNotNone(mockup.check_filter("nope", ""))
        self.assertIsNotNone(mockup.check_filter("fixed", "x"))
        self.assertIsNotNone(mockup.check_filter("count", "bad"))
        self.assertIsNone(mockup.check_filter("count", "s!=done"))


class ConditionTests(unittest.TestCase):
    def setUp(self) -> None:
        self.ctx = ctx(
            state={"view": 4, "toast": None, "msg": "hi", "empty": "", "layout": [True, False], "n": 0, "dev": 2},
            scope={"f": {"i": 2}},
            data={"x": {"a": 5}},
        )

    def c(self, cond):
        return mockup.eval_cond(cond, self.ctx)

    def test_leaves(self):
        self.assertTrue(self.c({"path": "$view", "eq": 4}))
        self.assertFalse(self.c({"path": "$view", "eq": 3}))
        self.assertTrue(self.c({"path": "$view", "ne": 3}))
        self.assertTrue(self.c({"path": "$view", "in": [1, 4]}))
        self.assertFalse(self.c({"path": "$view", "in": [1, 2]}))
        self.assertTrue(self.c({"path": "$view", "gt": 3}))
        self.assertFalse(self.c({"path": "$view", "gt": 4}))
        self.assertTrue(self.c({"path": "$view", "lt": 5}))

    def test_truthy(self):
        self.assertFalse(self.c({"path": "$toast", "truthy": True}))
        self.assertTrue(self.c({"path": "$toast", "truthy": False}))
        self.assertTrue(self.c({"path": "$msg", "truthy": True}))
        self.assertFalse(self.c({"path": "$empty", "truthy": True}))
        self.assertTrue(self.c({"path": "$layout[0]", "truthy": True}))
        self.assertFalse(self.c({"path": "$layout[1]", "truthy": True}))
        self.assertTrue(self.c({"path": "$n", "truthy": True}), "a number, also 0, counts as set")

    def test_missing_path_is_not_an_error_in_a_condition(self):
        self.assertFalse(self.c({"path": "x.b", "truthy": True}))
        self.assertTrue(self.c({"path": "x.b", "eq": None}))

    def test_combinations(self):
        a, b = {"path": "$view", "eq": 4}, {"path": "$view", "eq": 1}
        self.assertTrue(self.c({"any": [a, b]}))
        self.assertFalse(self.c({"all": [a, b]}))
        self.assertTrue(self.c({"not": b}))
        self.assertTrue(self.c({"all": [a, {"not": b}]}))

    def test_operand_paths(self):
        self.assertTrue(self.c({"path": "$dev", "eq": "@f.i"}))
        self.assertFalse(self.c({"path": "$view", "eq": "@f.i"}))

    def test_bool_and_bad(self):
        self.assertTrue(self.c(True))
        self.assertFalse(self.c(False))
        with self.assertRaises(PathError):
            self.c({})

    def test_switch_key(self):
        self.assertEqual(mockup.switch_key(4), "4")
        self.assertEqual(mockup.switch_key(None), "null")
        self.assertEqual(mockup.switch_key("palette"), "palette")
        self.assertEqual(mockup.switch_key(True), "true")


class SchemaTests(unittest.TestCase):
    def test_validator_subset(self):
        schema = {
            "$defs": {"t": {"enum": ["a", "b"]}},
            "type": "object", "required": ["k"], "additionalProperties": False,
            "properties": {"k": {"$ref": "#/$defs/t"}, "n": {"type": "integer"}, "l": {"type": "array", "items": {"type": "string"}}},
        }
        ok = lambda v: mockup.schema_validate(v, schema, schema)
        self.assertEqual(ok({"k": "a", "n": 1, "l": ["x"]}), [])
        self.assertTrue(ok({}))
        self.assertTrue(ok({"k": "c"}))
        self.assertTrue(ok({"k": "a", "n": True}))
        self.assertTrue(ok({"k": "a", "n": 1.5}))
        self.assertTrue(ok({"k": "a", "extra": 1}))
        self.assertTrue(ok({"k": "a", "l": [1]}))
        self.assertTrue(ok([]))


# ---------------------------------------------------------------------------
# Check rules on tiny models
# ---------------------------------------------------------------------------


def base_files(sha: str) -> dict:
    return {
        "mockup.json": {
            "version": 1, "title": "t", "source": {"file": "proto.html", "sha256": sha},
            "files": ["tokens.json", "icons.json", "state.json", "data/d.json", "screens/s.json"],
            "root": "s.app", "viewport": {"width": 100, "height": 80},
            "keys": [{"key": "Escape", "do": [{"do": "hide"}]}],
            "shots": {"a": {"view": 0}, "b": {"view": 1}},
        },
        "tokens.json": {"colors": {"green": {"value": "#00ff00"}, "mut": {"value": "#888888"}},
                        "tones": {"green": "green", "mut": "mut"}, "kinds": {"Claim": "#b69afa"}},
        "icons.json": {"icons": {"flask": {"path": "M0 0"}, "plus": {"path": "M1 1"}}},
        "state.json": {"variables": {
            "view": {"type": "int", "default": 0, "values": [0, 1], "doc": "v"},
            "name": {"type": "string", "default": "", "doc": "n"},
            "layout": {"type": "list", "default": [True, False], "doc": "l"},
            "dialog": {"type": "nullable-string", "default": None, "doc": "d"},
            "doc": {"type": "string", "default": "Graph", "values": ["Graph", "C-017"], "doc": "d"},
        }},
        "data/d.json": {"id": "d", "origin": "simulated", "items": [{"n": "a", "real": {"origin": "absent"}}, {"n": "b"}]},
        "screens/s.json": {
            "id": "s", "title": "s", "origin": "static", "plan": {"status": "built", "phase": "done"},
            "templates": {
                "app": {"id": "app", "type": "Stack", "children": [
                    {"id": "app.title", "type": "Text", "props": {"text": "Hello {$name}", "tone": "green"}},
                    {"type": "Repeat", "props": {"over": "items", "as": "it"}, "origin": "simulated",
                     "template": [{"type": "Text", "props": {"text": "{@it.n} #{@it_i}"}}]},
                    {"type": "Use", "props": {"template": "s.card", "args": {"x": "1"}}},
                    {"id": "app.go", "type": "Button", "props": {"label": "Go", "icon": "plus", "variant": "primary"},
                     "on": {"click": [{"do": "go", "view": 1}, {"do": "dialog", "id": "box", "args": {"k": "v"}}]}},
                ]},
                "card": {"id": "card", "type": "Text", "props": {"text": "card {@x}"}},
            },
            "params": {"card": ["x"]},
        },
        "screens/dialogs.json": {
            "id": "dialogs", "title": "d", "origin": "static", "plan": {"status": "built"},
            "templates": {"box": {"id": "box", "type": "Dialog", "props": {"title": "Box"},
                                  "children": [{"type": "Text", "props": {"text": "args {@k}"}}]}},
        },
    }


class ModelCase(unittest.TestCase):
    """A tiny model in a temp folder, edited through self.files, with the check helpers."""

    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.root = Path(self._tmp.name)
        (self.root / "proto.html").write_text(PROTO_TEXT, encoding="utf-8")
        self.sha = hashlib.sha256(PROTO_TEXT.encode("utf-8")).hexdigest()
        self.files = base_files(self.sha)
        self.files["mockup.json"]["files"].append("screens/dialogs.json")

    def write(self) -> Path:
        model = self.root / "model"
        for rel, data in self.files.items():
            p = model / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(data if isinstance(data, str) else json.dumps(data), encoding="utf-8")
        return model

    def run_check(self):
        return mockup.check_model(self.write(), root=self.root)

    def app(self) -> dict:
        return self.files["screens/s.json"]["templates"]["app"]

    def assertError(self, rep, fragment: str) -> None:
        self.assertTrue(any(fragment in e for e in rep.errors), f"no error with {fragment!r} in: {rep.errors}")


class CheckRuleTests(ModelCase):
    def test_passing_model(self):
        rep = self.run_check()
        self.assertEqual(rep.errors, [], rep.errors)
        self.assertEqual(rep.warnings, [])
        self.assertEqual(rep.summary["types"]["Text"], 4)
        self.assertGreater(rep.summary["nodes"], 5)

    def test_invalid_json(self):
        self.files["screens/s.json"] = '{"id": '
        self.assertError(self.run_check(), "not valid JSON")

    def test_missing_listed_file(self):
        self.files["mockup.json"]["files"].append("data/none.json")
        self.assertError(self.run_check(), "data/none.json: file is missing")

    def test_schema_violations(self):
        self.app()["children"][0]["bogus"] = 1
        self.assertError(self.run_check(), "unexpected key 'bogus'")

    def test_schema_node_enums_and_required(self):
        self.app()["children"][0]["origin"] = "invented"
        self.assertError(self.run_check(), "invented")
        del self.files["screens/s.json"]["plan"]
        rep = self.run_check()
        self.assertError(rep, "missing required key 'plan'")

    def test_unknown_type_and_prop(self):
        self.app()["children"][0]["type"] = "Frobnicate"
        self.assertError(self.run_check(), "unknown component type 'Frobnicate'")

    def test_prop_not_listed_for_type(self):
        self.app()["children"][0]["props"]["colour"] = "x"
        self.assertError(self.run_check(), "prop 'colour' is not listed for Text")

    def test_prop_value_types(self):
        self.app()["children"][0]["props"]["wrap"] = "yes"
        self.assertError(self.run_check(), "expected true or false")

    def test_slots_cases_template_on_wrong_type(self):
        t = self.app()["children"][0]
        t["slots"] = {"x": []}
        t["cases"] = {"a": []}
        t["template"] = []
        rep = self.run_check()
        self.assertError(rep, "Text does not allow 'slots'")
        self.assertError(rep, "Text does not allow 'cases'")
        self.assertError(rep, "Text does not allow 'template'")

    def test_unknown_slot_and_children(self):
        self.app()["children"].append({"type": "Card", "slots": {"nope": []}, "children": []})
        rep = self.run_check()
        self.assertError(rep, "has no slot 'nope'")
        self.assertError(rep, "Card does not take 'children'")

    def test_actions_on_type_without_actions(self):
        self.app()["children"][0]["on"] = {"click": [{"do": "hide"}]}
        self.assertError(self.run_check(), "does not take actions")

    def test_duplicate_ids(self):
        self.app()["children"][1]["id"] = "app.title"
        self.assertError(self.run_check(), "id 'app.title' is also used")

    def test_ids_may_repeat_inside_repeat_templates(self):
        rep_node = self.app()["children"][1]
        rep_node["template"] = [{"id": "row.t", "type": "Text", "props": {"text": "x"}},
                                {"id": "row.u", "type": "Text", "props": {"text": "x"}}]
        self.app()["children"].append({"type": "Repeat", "props": {"over": "items", "as": "k"}, "origin": "simulated",
                                       "template": [{"id": "row.t", "type": "Text", "props": {"text": "x"}}]})
        self.assertEqual(self.run_check().errors, [])

    def test_use_missing_template_and_args(self):
        use = self.app()["children"][2]
        use["props"]["template"] = "s.nope"
        self.assertError(self.run_check(), "template 's.nope' does not exist")
        use["props"]["template"] = "s.card"
        use["props"]["args"] = {"y": "1"}
        rep = self.run_check()
        self.assertError(rep, "missing args ['x']")
        self.assertError(rep, "unexpected args ['y']")

    def test_state_variable_must_exist(self):
        self.app()["children"][0]["props"]["text"] = "{$nothing}"
        self.assertError(self.run_check(), "state variable $nothing")

    def test_data_root_must_exist(self):
        self.app()["children"][0]["origin"] = "simulated"
        self.app()["children"][0]["props"]["text"] = "{ghost.name}"
        self.assertError(self.run_check(), "unknown data root 'ghost'")

    def test_scope_variable_must_be_in_scope(self):
        self.app()["children"][0]["props"]["text"] = "{@it.n}"
        self.assertError(self.run_check(), "@it, which is not in scope")
        self.app()["children"][0]["props"]["text"] = "{@x}"
        self.assertError(self.run_check(), "@x, which is not in scope")

    def test_use_args_are_in_scope_in_the_template(self):
        self.assertEqual(self.run_check().errors, [])

    def test_dialog_args_are_in_scope_in_dialog_templates(self):
        self.app()["children"][3]["on"]["click"][1]["args"] = {"k": "@it"}
        rep = self.run_check()
        self.assertError(rep, "@it, which is not in scope")
        self.app()["children"][3]["on"]["click"][1]["args"] = {"k": "v"}
        self.assertEqual(self.run_check().errors, [])

    def test_unknown_action(self):
        self.app()["children"][3]["on"]["click"].append({"do": "teleport"})
        self.assertError(self.run_check(), "unknown action 'teleport'")

    def test_action_arguments(self):
        click = self.app()["children"][3]["on"]["click"]
        click.append({"do": "go", "view": 7})
        click.append({"do": "go", "view": 0, "extra": 1})
        click.append({"do": "set", "state": "nothing", "value": 1})
        click.append({"do": "set", "state": "view", "value": 9})
        click.append({"do": "toggle"})
        rep = self.run_check()
        self.assertError(rep, "view 7 is not in state.view.values")
        self.assertError(rep, "unexpected argument 'extra'")
        self.assertError(rep, "state variable $nothing")
        self.assertError(rep, "9 is not in the values")
        self.assertError(rep, "missing argument 'state'")

    def test_dialog_must_exist(self):
        self.app()["children"][3]["on"]["click"][1]["id"] = "ghost"
        self.assertError(self.run_check(), "template dialogs.ghost does not exist")

    def test_switch_cases_must_match_state_values(self):
        self.app()["children"].append({"type": "Switch", "props": {"on": "$view"}, "cases": {"0": [], "5": []}})
        self.assertError(self.run_check(), "case '5' is not among the values")

    def test_unknown_icon_tone_color(self):
        self.app()["children"][3]["props"]["icon"] = "nothing"
        self.app()["children"][0]["props"]["tone"] = "purple"
        rep = self.run_check()
        self.assertError(rep, "icon 'nothing' is not in icons.json")
        self.assertError(rep, "tone 'purple' is not in tokens.json")

    def test_button_variant(self):
        self.app()["children"][3]["props"]["variant"] = "giant"
        self.assertError(self.run_check(), "Button variant 'giant'")

    def test_reading_data_needs_an_origin(self):
        self.app()["children"][1].pop("origin")
        self.assertError(self.run_check(), "reads data but has origin static")
        self.files["screens/s.json"]["origin"] = None
        del self.files["screens/s.json"]["origin"]
        rep = self.run_check()
        self.assertError(rep, "missing required key 'origin'")

    def test_text_reading_data_needs_an_origin(self):
        self.app()["children"][0]["props"]["text"] = "{items|count}"
        self.assertError(self.run_check(), "reads data but has origin static")
        self.app()["children"][0]["origin"] = "recorded"
        self.assertEqual(self.run_check().errors, [])

    def test_condition_reading_data_needs_an_origin(self):
        self.app()["children"][0]["when"] = {"path": "items[0].n", "eq": "a"}
        self.assertError(self.run_check(), "reads data but has origin static")

    def test_condition_shape(self):
        self.app()["children"][0]["when"] = {"path": "$view"}
        self.assertError(self.run_check(), "has no comparison")
        self.app()["children"][0]["when"] = {"eq": 1}
        self.assertError(self.run_check(), "compares without a 'path'")

    def test_condition_operand_paths_are_checked(self):
        self.app()["children"][0]["when"] = {"path": "$view", "eq": "@nobody"}
        self.assertError(self.run_check(), "@nobody, which is not in scope")

    def test_origin_inherits_from_ancestors(self):
        self.app()["children"][1]["template"][0]["props"]["text"] = "{items[0].n}"
        self.assertEqual(self.run_check().errors, [])

    def test_screen_needs_a_plan(self):
        del self.files["screens/dialogs.json"]["plan"]
        self.assertError(self.run_check(), "screens/dialogs.json: missing required key 'plan'")

    def test_source_hash(self):
        (self.root / "proto.html").write_text("changed", encoding="utf-8")
        self.assertError(self.run_check(), "has sha256")

    def test_data_roots_may_not_repeat(self):
        self.files["data/e.json"] = {"id": "e", "origin": "simulated", "items": []}
        self.files["mockup.json"]["files"].append("data/e.json")
        self.assertError(self.run_check(), "data root 'items' is also defined")

    def test_real_object_is_validated(self):
        self.files["data/d.json"]["items"][0]["real"] = {"origin": "made-up"}
        self.assertError(self.run_check(), "made-up")

    def test_unreached_template_is_a_warning(self):
        self.files["screens/s.json"]["templates"]["orphan"] = {"type": "Text", "props": {"text": "x"}}
        rep = self.run_check()
        self.assertEqual(rep.errors, [])
        self.assertTrue(any("s.orphan is not reached" in w for w in rep.warnings), rep.warnings)

    def test_unlisted_file_is_a_warning(self):
        (self.write() / "extra.json").write_text("{}", encoding="utf-8")
        rep = mockup.check_model(self.root / "model", root=self.root)
        self.assertTrue(any("extra.json" in w for w in rep.warnings))

    def test_state_default_must_be_in_values(self):
        self.files["state.json"]["variables"]["view"]["default"] = 9
        self.assertError(self.run_check(), "default 9 is not in its values")

    def test_shot_states_are_checked(self):
        self.files["mockup.json"]["shots"]["c"] = {"nothing": 1}
        self.files["mockup.json"]["shots"]["d"] = {"view": 9}
        rep = self.run_check()
        self.assertError(rep, "'nothing', which is not a state variable")
        self.assertError(rep, "view=9")

    def test_summary_lists_planned_nodes(self):
        self.app()["children"][0]["plan"] = {"status": "planned", "phase": "S2", "pulse": "ui/src/x.rs"}
        rep = self.run_check()
        self.assertEqual(rep.errors, [])
        self.assertEqual([p["id"] for p in rep.summary["planned"]], ["app.title"])
        self.assertEqual(rep.summary["planned"][0]["phase"], "S2")
        self.assertEqual(rep.summary["status"]["planned"], 1)
        self.assertEqual(rep.summary["phase"]["S2"], 1)

    def test_interactive_node_without_id_warns(self):
        del self.app()["children"][3]["id"]
        rep = self.run_check()
        self.assertTrue(any("interactive node outside a Repeat has no id" in w for w in rep.warnings), rep.warnings)


class OpenAndScenarioTests(ModelCase):
    """The manifest's 'open' block and 'scenarios' (the workbench's document tabs and walkthroughs)."""

    def setUp(self) -> None:
        super().setUp()
        v = self.files["state.json"]["variables"]
        v["docs"] = {"type": "list", "default": ["Graph"], "doc": "open tabs"}
        v["peek"] = {"type": "nullable-string", "default": None, "doc": "p"}
        self.files["mockup.json"]["open"] = {"tabs": "docs", "current": "doc", "pinned": ["Graph"], "view": 1,
                                             "redirect": {"D-031": "C-017", "s": "Graph"}}

    def test_valid_open_block_passes(self):
        self.assertEqual(self.run_check().errors, [])

    def test_open_names_must_be_state_variables(self):
        self.files["mockup.json"]["open"]["tabs"] = "tabs"
        self.files["mockup.json"]["open"]["current"] = "nowhere"
        rep = self.run_check()
        self.assertError(rep, "open.tabs 'tabs' is not a state variable")
        self.assertError(rep, "open.current 'nowhere' is not a state variable")

    def test_open_tabs_must_be_a_list_variable(self):
        self.files["mockup.json"]["open"]["tabs"] = "name"
        self.assertError(self.run_check(), "open.tabs 'name' must be a list variable")

    def test_open_pinned_and_redirect_must_be_allowed_values(self):
        self.files["mockup.json"]["open"]["pinned"] = ["Graph", "Nope"]
        self.files["mockup.json"]["open"]["redirect"] = {"s": "Elsewhere"}
        rep = self.run_check()
        self.assertError(rep, "open.pinned 'Nope' is not an allowed value of doc")
        self.assertError(rep, "open.redirect sends 's' to 'Elsewhere'")

    def test_open_redirect_keys_need_not_be_values(self):
        self.files["mockup.json"]["open"]["redirect"] = {"anything": "Graph"}
        self.assertEqual(self.run_check().errors, [])

    def test_open_view_must_be_a_view_value(self):
        self.files["mockup.json"]["open"]["view"] = 9
        self.assertError(self.run_check(), "open.view 9 is not in state.view.values")

    def test_open_view_may_be_null(self):
        self.files["mockup.json"]["open"]["view"] = None
        self.assertEqual(self.run_check().errors, [])

    def test_open_needs_tabs_and_current(self):
        del self.files["mockup.json"]["open"]["current"]
        self.assertError(self.run_check(), "open needs 'current'")

    def test_scenario_state_is_checked(self):
        self.files["mockup.json"]["scenarios"] = {"walk": {"title": "Walk", "steps": [
            {"caption": "one", "state": {"doc": "C-017"}},
            {"caption": "two", "state": {"nothing": 1}},
            {"caption": "three", "state": {"view": 9}},
            {"caption": "four", "state": {"docs": ["Graph", "Typo"]}}]}}
        rep = self.run_check()
        self.assertError(rep, "scenario 'walk' step 2 sets 'nothing', which is not a state variable")
        self.assertError(rep, "scenario 'walk' step 3 sets view=9")
        self.assertError(rep, "scenario 'walk' step 4 sets docs with 'Typo'")
        self.assertEqual(len([e for e in rep.errors if "scenario" in e]), 3)

    def test_valid_scenario_passes_and_empty_one_fails(self):
        self.files["mockup.json"]["scenarios"] = {"ok": {"title": "t", "steps": [{"caption": "c", "state": {"doc": "C-017", "peek": "C-017"}}]}}
        self.assertEqual(self.run_check().errors, [])
        self.files["mockup.json"]["scenarios"]["empty"] = {"title": "t", "steps": []}
        self.assertError(self.run_check(), "scenario 'empty' has no steps")

    def test_shot_tabs_entries_are_checked_too(self):
        self.files["mockup.json"]["shots"]["c"] = {"docs": ["Graph", "Typo"]}
        self.assertError(self.run_check(), "shot 'c' sets docs with 'Typo'")

    def test_scenario_schema_shape(self):
        self.files["mockup.json"]["scenarios"] = {"bad": {"title": "t", "steps": [{"caption": "c"}]}}
        self.assertError(self.run_check(), "missing required key 'state'")


class OriginsConfigTests(ModelCase):
    """Manifest 'origins': words are badge texts per origin, quiet origins draw no badge unless the overlay is on."""

    def test_valid_origins_pass(self):
        self.files["mockup.json"]["origins"] = {"words": {"declared": "described only", "recorded": "from the files"}, "quiet": ["recorded", "computed"]}
        self.assertEqual(self.run_check().errors, [])

    def test_unknown_origin_word_fails(self):
        self.files["mockup.json"]["origins"] = {"words": {"invented": "x"}}
        self.assertError(self.run_check(), "'invented' is not an origin")

    def test_empty_word_fails(self):
        self.files["mockup.json"]["origins"] = {"words": {"declared": "  "}}
        self.assertError(self.run_check(), "badge text must not be empty")

    def test_quiet_must_name_real_origins(self):
        self.files["mockup.json"]["origins"] = {"quiet": ["recorded", "bogus"]}
        self.assertTrue(self.run_check().errors)

    def test_no_origins_field_is_fine(self):
        self.assertEqual(self.run_check().errors, [])


class UseArgumentTests(ModelCase):
    """A Use argument that starts with $ or @ is a path: the checker reads it, the viewer passes the value."""

    def use(self) -> dict:
        return self.app()["children"][2]

    def test_state_path_argument_passes(self):
        self.use()["props"]["args"] = {"x": "$doc"}
        self.assertEqual(self.run_check().errors, [])

    def test_unknown_state_path_argument_fails(self):
        self.use()["props"]["args"] = {"x": "$nothing"}
        self.assertError(self.run_check(), "state variable $nothing")

    def test_scope_path_argument_must_be_in_scope(self):
        self.use()["props"]["args"] = {"x": "@it.n"}
        self.assertError(self.run_check(), "@it, which is not in scope")
        self.use()["props"]["args"] = {"x": "1"}
        rep_node = self.app()["children"][1]
        rep_node["template"].append({"type": "Use", "props": {"template": "s.card", "args": {"x": "@it.n"}}})
        self.assertEqual(self.run_check().errors, [])

    def test_data_path_argument_reads_data_so_needs_an_origin(self):
        self.use()["props"]["args"] = {"x": "items[0].n"}
        self.assertEqual(self.run_check().errors, [])  # plain text, not a path
        self.use()["props"]["args"] = {"x": "{items[0].n}"}
        self.assertError(self.run_check(), "reads data but has origin static")

    def test_viewer_passes_the_resolved_value(self):
        js = (mockup.VIEWER / "viewer.js").read_text(encoding="utf-8")
        self.assertIn("args[k] = argv(v, c.scope)", js)
        self.assertIn("if (v[0] === '$' || v[0] === '@') return readPath(v, scope);", js)


# ---------------------------------------------------------------------------
# Several models
# ---------------------------------------------------------------------------


def write_tree(root: Path, second: dict | None = None, share: bool = True) -> Path:
    """root/proto.html and root/design/mockup/{model,other}: `other` shares the tokens, icons,
    data and v1 screens of `model` through ../model/ paths and adds its own state and screen."""
    (root / "proto.html").write_text(PROTO_TEXT, encoding="utf-8")
    sha = hashlib.sha256(PROTO_TEXT.encode("utf-8")).hexdigest()
    base = root / "design" / "mockup"
    files = base_files(sha)
    files["mockup.json"]["files"].append("screens/dialogs.json")
    for rel, data in files.items():
        p = base / "model" / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(json.dumps(data), encoding="utf-8")
    other = {
        "mockup.json": {
            "version": 1, "title": "other", "source": {"file": "proto.html", "sha256": sha},
            "files": ["../model/tokens.json", "../model/icons.json", "state.json", "../model/data/d.json",
                      "../model/screens/s.json", "../model/screens/dialogs.json", "screens/t.json"],
            "root": "t.app", "viewport": {"width": 100, "height": 80},
            "shots": {"a": {"doc": "C-017"}, "b": {}},
            "scenarios": {"walk": {"title": "Walk", "steps": [{"caption": "one", "state": {}}, {"caption": "two", "state": {"doc": "C-017"}}]}},
        },
        "state.json": {"variables": {
            "doc": {"type": "string", "default": "Graph", "values": ["Graph", "C-017"], "doc": "d"},
            "dialog": {"type": "nullable-string", "default": None, "doc": "d"},
            "view": {"type": "int", "default": 0, "values": [0, 1], "doc": "v"},
            "name": {"type": "string", "default": "", "doc": "n"},
            "layout": {"type": "list", "default": [True, False], "doc": "l"},
        }},
        "screens/t.json": {
            "id": "t", "title": "t", "origin": "static", "plan": {"status": "built", "phase": "done"},
            "templates": {"app": {"id": "t.app", "type": "Stack", "children": [
                {"type": "Use", "props": {"template": "s.card", "args": {"x": "$doc"}}},
                {"id": "t.open", "type": "Button", "props": {"label": "Go"}, "on": {"click": [{"do": "dialog", "id": "box", "args": {"k": "v"}}]}}]}},
        },
    }
    other.update(second or {})
    for rel, data in other.items():
        p = base / "other" / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(data if isinstance(data, str) else json.dumps(data), encoding="utf-8")
    return base


class PathClassTests(unittest.TestCase):
    def test_canonical_strips_up_to_the_last_model_folder(self):
        c = mockup.canonical
        self.assertEqual(c("../model/tokens.json"), "tokens.json")
        self.assertEqual(c("../model/data/labs.json"), "data/labs.json")
        self.assertEqual(c("data/x.json"), "data/x.json")
        self.assertEqual(c("../workbench/screens/x.json", "model"), "screens/x.json")
        self.assertEqual(c("../workbench/screens/x.json", "model", {"workbench"}), "screens/x.json")
        self.assertEqual(c("./screens/../screens/x.json"), "screens/x.json")
        self.assertEqual(c("../other/documents/y.json", "workbench", {"other", "model"}), "documents/y.json")

    def test_canonical_refuses_paths_that_leave_the_folder(self):
        self.assertIsNone(mockup.canonical(".."))
        self.assertIsNone(mockup.canonical(""))

    def test_file_role_uses_the_canonical_path(self):
        r = mockup.file_role
        self.assertEqual(r("../model/tokens.json"), "tokensFile")
        self.assertEqual(r("../model/icons.json"), "iconsFile")
        self.assertEqual(r("state.json"), "stateFile")
        self.assertEqual(r("../model/data/seed.json"), "dataFile")
        self.assertEqual(r("../model/screens/shell.json"), "screenFile")
        self.assertEqual(r("../model/documents/graph.json"), "screenFile")
        self.assertEqual(r("../workbench/documents/claim.json", "model", {"workbench"}), "screenFile")
        self.assertIsNone(r("notes/readme.json"))
        self.assertIsNone(r("../model/nothing.json"))

    def test_page_names(self):
        self.assertEqual(mockup.page_stem("model"), "mockup")
        self.assertEqual(mockup.page_stem("workbench"), "workbench")
        self.assertEqual(mockup.default_out(Path("x/design/mockup/model")), Path("x/design/mockup/mockup.html"))
        self.assertEqual(mockup.default_out(Path("x/design/mockup/workbench")), Path("x/design/mockup/workbench.html"))


class MultiModelTests(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self._tmp.cleanup)
        self.root = Path(self._tmp.name)

    def check(self, base: Path, name: str = "other"):
        return mockup.check_model(base / name, root=self.root)

    def test_model_discovery_finds_folders_with_a_manifest_and_puts_v1_first(self):
        base = write_tree(self.root)
        (base / "notes").mkdir()
        (base / "notes" / "x.json").write_text("{}", encoding="utf-8")
        self.assertEqual([d.name for d in mockup.model_dirs(base)], ["model", "other"])

    def test_a_model_may_share_files_of_another_through_dotdot_paths(self):
        base = write_tree(self.root)
        rep = self.check(base)
        self.assertEqual(rep.errors, [], rep.errors)
        self.assertEqual(rep.warnings, [], rep.warnings)
        self.assertEqual(self.check(base, "model").errors, [])

    def test_shared_files_do_not_trigger_unreached_template_warnings(self):
        base = write_tree(self.root)
        # s.app of the shared screen is never reached from t.app; it belongs to another model
        self.assertEqual(self.check(base).warnings, [])

    def test_template_namespaces_must_not_clash_between_files(self):
        base = write_tree(self.root, {"screens/u.json": {
            "id": "s", "title": "u", "origin": "static", "plan": {"status": "built", "phase": "done"},
            "templates": {"card": {"type": "Text", "props": {"text": "x"}}}}})
        files = json.loads((base / "other" / "mockup.json").read_text(encoding="utf-8"))
        files["files"].append("screens/u.json")
        (base / "other" / "mockup.json").write_text(json.dumps(files), encoding="utf-8")
        self.assertTrue(any("template s.card is also defined" in e for e in self.check(base).errors))

    def test_data_roots_must_not_clash_between_shared_and_own_files(self):
        base = write_tree(self.root, {"data/e.json": {"id": "e", "origin": "simulated", "items": []}})
        files = json.loads((base / "other" / "mockup.json").read_text(encoding="utf-8"))
        files["files"].append("data/e.json")
        (base / "other" / "mockup.json").write_text(json.dumps(files), encoding="utf-8")
        self.assertTrue(any("data root 'items' is also defined" in e for e in self.check(base).errors))

    def test_a_file_listed_twice_and_two_state_files_are_errors(self):
        base = write_tree(self.root)
        m = json.loads((base / "other" / "mockup.json").read_text(encoding="utf-8"))
        m["files"] += ["../model/./tokens.json", "../model/state.json"]
        (base / "other" / "mockup.json").write_text(json.dumps(m), encoding="utf-8")
        errs = self.check(base).errors
        self.assertTrue(any("the same file as ../model/tokens.json, listed twice" in e for e in errs), errs)
        self.assertTrue(any("a model has one state.json" in e for e in errs), errs)

    def test_a_path_that_leaves_the_mockup_folder_is_an_error(self):
        base = write_tree(self.root)
        m = json.loads((base / "other" / "mockup.json").read_text(encoding="utf-8"))
        m["files"].append("../../model/screens/outside.json")
        (base / "other" / "mockup.json").write_text(json.dumps(m), encoding="utf-8")
        self.assertTrue(any("outside.json" in e for e in self.check(base).errors))

    def test_an_unlisted_own_file_warns_but_a_listed_shared_file_does_not(self):
        base = write_tree(self.root)
        (base / "other" / "extra.json").write_text("{}", encoding="utf-8")
        warns = self.check(base).warnings
        self.assertEqual(len(warns), 1, warns)
        self.assertIn("extra.json", warns[0])

    def test_bundle_keys_are_the_listed_paths_and_unique_with_a_canonical_map(self):
        base = write_tree(self.root)
        page = mockup.render_html(base / "other")
        blob = page.split('id="model" type="application/json">', 1)[1].split("</script>", 1)[0]
        bundle = json.loads(blob.replace("<\\/", "</").replace("<\\!--", "<!--"))
        self.assertIn("../model/tokens.json", bundle)
        self.assertIn("state.json", bundle)
        self.assertEqual(bundle["@canon"]["../model/tokens.json"], "tokens.json")
        self.assertEqual(bundle["@canon"]["../model/screens/s.json"], "screens/s.json")
        self.assertEqual(bundle["@canon"]["screens/t.json"], "screens/t.json")
        self.assertEqual(len(bundle), len(set(bundle)))

    def test_use_argument_paths_resolve_in_a_shared_template(self):
        base = write_tree(self.root, {"screens/t.json": {
            "id": "t", "title": "t", "origin": "static", "plan": {"status": "built", "phase": "done"},
            "templates": {"app": {"id": "t.app", "type": "Use", "props": {"template": "s.card", "args": {"x": "$nothing"}}}}}})
        self.assertTrue(any("state variable $nothing" in e for e in self.check(base).errors))

    def test_build_writes_one_page_per_model_and_verifies_them(self):
        base = write_tree(self.root)
        saved = (mockup.MOCKUP, mockup.ROOT)
        mockup.MOCKUP, mockup.ROOT = base, self.root
        try:
            import contextlib
            import io
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(mockup.cmd_build(Namespace(model=None, out=None, verify=False)), 0)
                self.assertTrue((base / "mockup.html").is_file())
                self.assertTrue((base / "other.html").is_file())
                self.assertEqual(mockup.cmd_build(Namespace(model=None, out=None, verify=True)), 0)
                (base / "other.html").write_text("stale", encoding="utf-8")
                self.assertEqual(mockup.cmd_build(Namespace(model=None, out=None, verify=True)), 1, "one stale page fails the run")
                self.assertEqual(mockup.cmd_build(Namespace(model=str(base / "model"), out=None, verify=True)), 0)
                self.assertEqual(mockup.cmd_build(Namespace(model=None, out=str(base / "x.html"), verify=False)), 2, "--out needs --model")
        finally:
            mockup.MOCKUP, mockup.ROOT = saved

    def test_check_without_model_runs_every_model(self):
        base = write_tree(self.root)
        (base / "other" / "screens" / "t.json").write_text("{", encoding="utf-8")
        saved = (mockup.MOCKUP, mockup.ROOT)
        mockup.MOCKUP, mockup.ROOT = base, self.root
        try:
            import contextlib
            import io
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = mockup.cmd_check(Namespace(model=None, summary=False, json=False))
            self.assertEqual(code, 1)
            self.assertIn("[model] 0 error(s)", out.getvalue())
            self.assertIn("error: [other] screens/t.json: not valid JSON", out.getvalue())
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = mockup.cmd_check(Namespace(model=str(base / "model"), summary=False, json=True))
            self.assertEqual(code, 0)
            self.assertEqual(json.loads(out.getvalue())["errors"], [], "one model prints the plain report")
        finally:
            mockup.MOCKUP, mockup.ROOT = saved


class ShotJobTests(unittest.TestCase):
    MOCK = {"shots": {"a": {}, "b": {}}, "scenarios": {"walk": {"title": "w", "steps": [{"caption": "1", "state": {}}, {"caption": "2", "state": {}}]}}}

    def test_named_shots_keep_v1_names_and_other_models_use_their_folder(self):
        jobs, missing = mockup.shot_jobs(self.MOCK, [], [], "mockup")
        self.assertEqual([j[2] for j in jobs], ["mockup_a.png", "mockup_b.png"])
        self.assertEqual([j[1] for j in jobs], ["shot=a", "shot=b"])
        self.assertEqual(missing, [])
        jobs, _ = mockup.shot_jobs(self.MOCK, ["b"], [], "workbench")
        self.assertEqual([j[2] for j in jobs], ["workbench_b.png"])

    def test_scenario_steps_make_one_picture_each(self):
        jobs, _ = mockup.shot_jobs(self.MOCK, [], ["walk"], "workbench")
        self.assertEqual([j[2] for j in jobs], ["workbench_walk_1.png", "workbench_walk_2.png"])
        self.assertEqual([j[1] for j in jobs], ["scenario=walk&step=1", "scenario=walk&step=2"])
        jobs, _ = mockup.shot_jobs(self.MOCK, [], ["all"], "workbench")
        self.assertEqual(len(jobs), 2)

    def test_overlay_adds_the_hash_flag_and_a_suffix(self):
        jobs, _ = mockup.shot_jobs(self.MOCK, ["a"], [], "workbench", overlay=True)
        self.assertEqual([j[1] for j in jobs], ["shot=a&overlay=1"])
        self.assertEqual([j[2] for j in jobs], ["workbench_a_ov.png"])
        jobs, _ = mockup.shot_jobs(self.MOCK, [], ["walk"], "workbench", overlay=True)
        self.assertEqual([j[2] for j in jobs], ["workbench_walk_1_ov.png", "workbench_walk_2_ov.png"])

    def test_unknown_names_are_reported(self):
        _, missing = mockup.shot_jobs(self.MOCK, ["zzz"], ["nope"], "mockup")
        self.assertEqual(sorted(missing), ["nope", "zzz"])


class CliTests(unittest.TestCase):
    def test_build_is_deterministic_and_verifiable(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "proto.html").write_text(PROTO_TEXT, encoding="utf-8")
            sha = hashlib.sha256(PROTO_TEXT.encode("utf-8")).hexdigest()
            files = base_files(sha)
            files["mockup.json"]["files"].append("screens/dialogs.json")
            model = root / "model"
            for rel, data in files.items():
                p = model / rel
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(json.dumps(data), encoding="utf-8")
            a, b = mockup.render_html(model), mockup.render_html(model)
            self.assertEqual(a, b)
            self.assertIn('id="model"', a)
            self.assertNotIn("@@", a.replace("@@@", ""), "every placeholder is filled")
            # the page embeds the model as JSON that cannot close the script tag
            self.assertNotIn("</script><script", a.split('id="model"', 1)[1].split("</script>", 1)[0])
            out = root / "out.html"
            self.assertEqual(self._build(model, out, verify=False, root=root), 0)
            self.assertEqual(self._build(model, out, verify=True, root=root), 0)
            out.write_text(out.read_text(encoding="utf-8") + "\n<!-- edit -->", encoding="utf-8")
            self.assertEqual(self._build(model, out, verify=True, root=root), 1)

    def _build(self, model, out, verify, root):
        saved = mockup.ROOT
        mockup.ROOT = root  # the source file is looked up from the repository root
        try:
            args = Namespace(model=str(model), out=str(out), verify=verify)
            import contextlib
            import io
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                return mockup.cmd_build(args)
        finally:
            mockup.ROOT = saved

    def test_check_model_uses_the_given_root_for_the_source_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            rep = mockup.check_model(Path(tmp) / "no-such-model", root=Path(tmp))
            self.assertTrue(rep.errors)


class RealModelTests(unittest.TestCase):
    """The committed models must pass (skipped while a model's files are still being written)."""

    def test_real_models_have_no_errors(self):
        dirs = mockup.model_dirs()
        self.assertIn("model", [d.name for d in dirs])
        for d in dirs:
            with self.subTest(model=d.name):
                rep = mockup.check_model(d)
                missing = [e for e in rep.errors if "file is missing" in e]
                if missing:
                    self.skipTest(f"{d.name}: model files are still missing: " + ", ".join(m.split(":")[0] for m in missing))
                self.assertEqual(rep.errors, [])

    def test_every_catalog_type_has_a_viewer_renderer(self):
        catalog = json.loads(mockup.CATALOG_FILE.read_text(encoding="utf-8"))
        js = (mockup.VIEWER / "viewer.js").read_text(encoding="utf-8")
        missing = [t for t in catalog["components"] if f"R.{t} =" not in js]
        self.assertEqual(missing, [], "types without a renderer in viewer.js")

    def test_viewer_draws_the_lab_contract_states_with_words(self):
        """Shape plus word plus colour: every check state, trust state and the tension severity has its word in the viewer."""
        js = (mockup.VIEWER / "viewer.js").read_text(encoding="utf-8")
        for word in ("above threshold", "within threshold", "declared, not run", "not run", "stale: inputs changed since the run",
                     "checks off", "possibly affected", "needs decision", "not recorded", "not applicable"):
            self.assertIn(word, js)
        for prop in ("count2Hint", "count2Tone", "R.PanelSection", "R.TrustItem"):
            self.assertIn(prop, js)

    def test_viewer_reads_origin_words_and_hides_quiet_badges_unless_the_overlay_is_on(self):
        js = (mockup.VIEWER / "viewer.js").read_text(encoding="utf-8")
        css = (mockup.VIEWER / "viewer.css").read_text(encoding="utf-8")
        self.assertIn("M.origins", js)
        self.assertIn("ORIGIN_WORDS[origin]", js)
        self.assertIn("ORIGIN_QUIET.has(origin)", js)
        self.assertIn("title: origin + (source ? ' · ' + source : '')", js, "the tooltip keeps the technical name and the source")
        self.assertIn("body:not(.ov) .wb-ob.quiet{display:none}", css, "quiet badges show only with the overlay (Alt+O) on")
        # every place that draws an origin goes through originBadge
        for user in ("R.OriginBadge", "R.TrustItem", "R.ProblemRow"):
            self.assertIn(user, js)
        self.assertEqual(js.count("class: 'wb-ob '"), 1, "badges are built only in originBadge()")

    def test_viewer_draws_activity_bar_labels_and_term(self):
        js = (mockup.VIEWER / "viewer.js").read_text(encoding="utf-8")
        css = (mockup.VIEWER / "viewer.css").read_text(encoding="utf-8")
        self.assertIn("actLabels", js)
        self.assertIn("wb-ai-l", js)
        self.assertIn(".wb-actwrap:has(.wb-act.labels){width:64px}", css)
        self.assertIn("-webkit-line-clamp:2", css, "labels wrap to at most two lines")
        self.assertIn("R.Term", js)
        self.assertIn("'aria-description': meaning", js)
        self.assertIn("tabindex: '0'", js)

    def test_viewer_draws_the_lab_tree_with_keys_marks_and_a_card(self):
        js = (mockup.VIEWER / "viewer.js").read_text(encoding="utf-8")
        tree = js.split("R.Tree = ")[1].split("R.Main = ")[0]
        for key in ("ArrowDown", "ArrowUp", "ArrowLeft", "ArrowRight", "Home", "End", "Escape"):
            self.assertIn(key, tree)
        self.assertIn("tree: c.tree", js, "the tree context must pass through templates, or the rows lose their level")
        self.assertIn("row.addEventListener('focus'", js, "the card opens for the keyboard too")
        marks = js.split("const TREE_MARKS = ")[1].split("};")[0]
        self.assertEqual(set(re.findall(r"(\w+): \['", marks)), {"missing", "decision", "over", "changed"}, "there is no mark for 'all is well'")

    def test_lab_tree_is_shallow_and_every_row_explains_itself(self):
        """docs/EXPLORER-PL.md: at most 4 levels, one thing per row, Details for every thing, a card with words for everybody."""
        data = mockup.VIEWER.parent / "workbench" / "data"
        lab = json.loads((data / "lab.json").read_text(encoding="utf-8"))
        known = set(lab["nodes"]["found"]) | set(json.loads((data / "workbench.json").read_text(encoding="utf-8"))["objects"])

        def rows(r, level):
            self.assertEqual(r["level"], level, r["key"])
            yield r
            for child in r["children"]:
                yield from rows(child, level + 1)
        for mode, tops in lab["tree"].items():
            for state in ("found", "missing"):
                shown = [r for top in tops if top["only"] in ("", state) for r in rows(top, 0)]
                keys = [r["key"] for r in shown]
                self.assertEqual(len(keys), len(set(keys)), f"{mode} {state}: a key is used twice")
                self.assertLessEqual(max(r["level"] for r in shown), 3)
                for r in shown:
                    self.assertTrue(r["summary"], f"{r['key']} has no plain sentence for its card")
                    self.assertTrue(r["sel"] in known or (not r["sel"] and r["children"]), f"{r['key']} leads nowhere")
                    self.assertIn(r["mark"], ("", "missing", "decision", "over", "changed"))
        for state in lab["nodes"].values():
            for key, node in state.items():
                for x in node["links"] + node["acts"]:
                    self.assertTrue(not x["sel"] or x["sel"] in known, f"{key} links to {x['sel']!r}, which Details does not know")

    def test_viewer_truncates_long_plain_texts_with_a_full_text_tooltip(self):
        js = (mockup.VIEWER / "viewer.js").read_text(encoding="utf-8")
        css = (mockup.VIEWER / "viewer.css").read_text(encoding="utf-8")
        for cls in (".wb-ptab-t{", ".wb-si-t{"):
            self.assertIn(cls, css)
        self.assertIn("text-overflow:ellipsis", css)
        for needle in ("wb-ptab-t", "wb-si-t", "'wb-pr-m', title: msg"):
            self.assertIn(needle, js)

    def test_viewer_renders_count_hint_state_label_and_result_row_origin(self):
        js = (mockup.VIEWER / "viewer.js").read_text(encoding="utf-8")
        self.assertIn("p.countHint", js)
        self.assertIn("title: hint1 || null", js, "the first count badge carries the hint as title")
        self.assertIn("p.stateLabel", js)
        self.assertIn("shownWord !== word ? shownWord + ' (' + word + ')'", js, "aria keeps the technical state name")
        rr = js.split("R.ResultRow = ")[1].split("R.PaletteList")[0]
        self.assertIn("originBadge(T(n, 'origin', c)", rr, "ResultRow draws its origin through the shared badge, so quiet origins hide")
        self.assertEqual(js.count("class: 'wb-ob '"), 1)

    def test_viewer_draws_workbench_diff_lines_in_the_ui_font_with_a_neutral_equal(self):
        js = (mockup.VIEWER / "viewer.js").read_text(encoding="utf-8")
        css = (mockup.VIEWER / "viewer.css").read_text(encoding="utf-8")
        diff = js.split("R.Diff = ")[1].split("R.Formula")[0]
        self.assertIn("c.wb && (k === 'equal' || k === 'same')", diff, "only inside a workbench; v1 keeps the plus style")
        self.assertIn("T(n, 'kind', c)", diff, "the kind may be a template such as {@d.kind}")
        self.assertIn("class: 'equal'", diff)
        self.assertIn(".wb .equal{", css)
        wb_rule = [l for l in css.splitlines() if l.startswith(".wb :is(#desk,.wb-desk) .minus")]
        self.assertTrue(wb_rule and "Segoe UI" in wb_rule[0] and "monospace" not in wb_rule[0], "workbench diff lines use the UI font")

    def test_row_style_inline_flows_as_one_paragraph(self):
        js = (mockup.VIEWER / "viewer.js").read_text(encoding="utf-8")
        css = (mockup.VIEWER / "viewer.css").read_text(encoding="utf-8")
        row = js.split("R.Row = ")[1].split("R.Spacer")[0]
        self.assertIn("sc.includes('inline')", row)
        self.assertIn("createTextNode(' ')", row, "the gap is a single space")
        self.assertIn("class: 'wb-inline'", row)
        self.assertIn(".wb-inline{display:block", css)
        self.assertNotIn("flex", row.split("class: 'wb-inline'")[0].split("sc.includes('inline')")[1])

    def test_pane_columns_without_a_growing_pane_are_not_capped(self):
        css = (mockup.VIEWER / "viewer.css").read_text(encoding="utf-8")
        self.assertIn(".wb-pane{display:flex;flex-direction:column;min-height:22px;max-height:34%", css)
        self.assertIn(":not(:has(> .wb-pane.grow)) > .wb-pane{max-height:none}", css)

    def test_viewer_has_the_generic_open_and_the_scenario_player(self):
        js = (mockup.VIEWER / "viewer.js").read_text(encoding="utf-8")
        for needle in ("M.open", "playStep(", "#scenario=", "Scenario player", "'@canon'"):
            self.assertIn(needle, js)
        self.assertNotIn("ST.docs", js, "document tabs are named by the manifest's open block, not hard-coded")


class FrameworkTest(unittest.TestCase):
    """tools/mockup_framework.py: the registry of the window and one breaking case for each rule."""

    def errors(self, change=None):
        model = mockup.Model(mockup.MOCKUP / "workbench")
        self.assertTrue(model.load())
        before = len(model.rep.errors)
        if change:
            change(model, model.files["data/framework.json"]["framework"])
        mockup_framework.check(model)
        return model.rep.errors[before:]

    def broken(self, change, *words):
        found = self.errors(change)
        self.assertTrue(any(all(w in e for w in words) for e in found), found)

    def test_the_committed_model_agrees_with_its_registry(self):
        self.assertEqual(self.errors(), [])

    def test_a_model_without_a_registry_is_left_alone(self):
        model = mockup.Model(mockup.DEFAULT_MODEL)
        self.assertTrue(model.load())
        before = len(model.rep.errors)
        mockup_framework.check(model)
        self.assertEqual(len(model.rep.errors), before)

    def test_state(self):
        self.broken(lambda m, r: m.state["point"].pop("context"), "point", "needs a context")
        self.broken(lambda m, r: m.state.update(leftover={"context": "app"}), "leftover", "not used")

    def test_panels_and_pages(self):
        self.broken(lambda m, r: r["panels"]["search"].update(place="middle"), "search", "middle")
        self.broken(lambda m, r: r["panels"]["search"].update(icon="nope"), "search", "nope")
        self.broken(lambda m, r: r["panels"]["search"].update(template="sidebar.nope"), "search", "does not exist")
        self.broken(lambda m, r: r["pages"]["data"].update(state="soon"), "data", "soon")
        self.broken(lambda m, r: r["pages"]["data"]["reads"].remove("selection"), "data", "says reads")
        self.broken(lambda m, r: r["panels"]["tasks"]["writes"].append("project"), "tasks", "says writes")

    def test_a_new_dependency_of_a_template_must_be_declared(self):
        def change(m, r):
            m.templates["panel.tasks"]["node"].setdefault("children", []).append({"type": "Text", "props": {"text": "{$point}"}})
        self.broken(change, "tasks", "selection")

    def test_data_roots(self):
        self.broken(lambda m, r: r["data"].pop("checks"), "checks", "needs a context")
        self.broken(lambda m, r: r["data"].update(leftover="app"), "leftover", "no template reads")

        def change(m, r):
            m.templates["panel.tasks"]["node"].setdefault("children", []).append({"type": "Text", "props": {"text": "{seed.dataset}"}})
        self.broken(change, "tasks", "project")

    def test_the_frame_draws_what_the_registry_lists(self):
        self.broken(lambda m, r: r["panels"].pop("records"), "wb.panels", "records")
        self.broken(lambda m, r: r["panels"]["work"].update(state="shown", template="panel.tasks"), "wb.panels has no case", "work")
        self.broken(lambda m, r: r["pages"].pop("formula"), "wb.doc", "formula")

    def test_moving_a_panel_is_one_line(self):
        self.assertEqual(self.errors(lambda m, r: r["panels"]["history"].update(place="bottom")), [])

    def test_panels_are_shown_by_name(self):
        self.broken(lambda m, r: m.mockup["keys"].append({"key": "F9", "do": [{"do": "show", "panel": "work"}]}), "shows the panel", "work")
        self.broken(lambda m, r: m.mockup["keys"].append({"key": "F9", "do": [{"do": "set", "state": "activity", "value": "search"}]}), "use show")
        self.broken(lambda m, r: m.mockup["shots"].update(bad={"activity": "search"}), "shot 'bad'", "use show")
        self.broken(lambda m, r: m.mockup["shots"].update(bad={"show": ["work"]}), "shot 'bad'", "work")
        self.broken(lambda m, r: m.state["activity"].update(default="problems"), "state.json", "'left'")

    def test_names_used_by_other_parts(self):
        self.broken(lambda m, r: r["panels"]["details"].update(key="F5"), "details", "F5")
        self.broken(lambda m, r: m.files["data/workbench.json"]["docinfo"]["C-017"].update(page="nope"), "C-017", "nope")
        self.broken(lambda m, r: r["kinds"]["run"].update(page="nope"), "run", "nope")
        self.broken(lambda m, r: r["kinds"]["run"].update(color="nope"), "run", "nope")
        self.broken(lambda m, r: r["relations"]["gave"].update(b=["nope"]), "gave", "nope")
        self.broken(lambda m, r: r["relations"]["gave"].update(back=""), "gave", "both directions")
        self.broken(lambda m, r: r["actions"]["ask"].update(makes="nope"), "ask", "nope")
        self.broken(lambda m, r: r["actions"]["ask"].update(needs="nope"), "ask", "nope")

    def test_the_tree_and_details_use_the_words_and_icons_of_the_kinds(self):
        self.broken(lambda m, r: r["kinds"]["claim"].update(names=["Claim"]), "Hypothesis", "not a name in kinds")
        self.broken(lambda m, r: r["kinds"]["run"].update(icons=["clock"]), "'play'", "Run")

    def test_text_filter_fills_a_text_kept_in_data(self):
        ctx = {"state": {}, "data": {"badge": "{items|count} new", "items": [1, 2], "none": ""}, "scope": {}}
        self.assertEqual(mockup.interpolate("{badge|text}", ctx), "2 new")
        self.assertEqual(mockup.interpolate("{none|text}", ctx), "")


if __name__ == "__main__":
    unittest.main()
