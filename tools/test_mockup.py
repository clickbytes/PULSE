"""Tests for tools/mockup.py: the path, text and condition engine, the check rules
(each with a failing and a passing tiny model) and the build.

Run:  py -3 -m unittest tools/test_mockup.py
"""

from __future__ import annotations

import copy
import hashlib
import json
import sys
import tempfile
import unittest
from argparse import Namespace
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mockup  # noqa: E402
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


class CheckRuleTests(unittest.TestCase):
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
    """The committed model must pass (skipped while it is being written)."""

    def test_real_model_has_no_errors(self):
        rep = mockup.check_model(mockup.DEFAULT_MODEL)
        missing = [e for e in rep.errors if "file is missing" in e]
        if missing:
            self.skipTest("model files are still missing: " + ", ".join(m.split(":")[0] for m in missing))
        self.assertEqual(rep.errors, [])


if __name__ == "__main__":
    unittest.main()
