"""Tests for the structured mockup (design/mockup/workbench): its bundler, its contracts and its registry.

Each rule has one change of the real model that breaks it; the committed model itself passes.

Run:  py -3 -m unittest tools/test_mockup_structure.py
"""
from __future__ import annotations

import base64
import copy
import json
import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mockup_bundle  # noqa: E402
import mockup_code  # noqa: E402
import mockup_contracts  # noqa: E402
import mockup_registry  # noqa: E402
import mockup_styles  # noqa: E402
from mockup_bundle import BundleError  # noqa: E402
from mockup_language import Report  # noqa: E402

FOLDER = Path(__file__).resolve().parent.parent / "design" / "mockup" / "workbench"
MODEL = mockup_bundle.load(FOLDER)


def found(model: dict) -> list[str]:
    rep = Report()
    mockup_contracts.check_loaded(FOLDER, model, rep)
    return rep.errors


class Breaking(unittest.TestCase):
    """`broken(change, words)`: after the change one message holds every word."""

    def broken(self, change, *words: str) -> None:
        model = copy.deepcopy(MODEL)
        change(model)
        errors = found(model)
        self.assertTrue(any(all(w in e for w in words) for e in errors), f"no message with {words} in {errors[:8]}")

    def fine(self, change) -> None:
        model = copy.deepcopy(MODEL)
        change(model)
        self.assertEqual(found(model), [])


def component(model: dict, name: str) -> dict:
    return model["components"][name]


def add(name: str, node: dict):
    """A change that puts one more node at the end of a component."""
    return lambda m: component(m, name)["view"].append(node)


def text(value: str) -> dict:
    return {"type": "Text", "props": {"text": value}}


def button(*actions: dict, **props) -> dict:
    return {"type": "Button", "props": {"icon": "play", **props}, "on": {"click": list(actions)}}


class CommittedModel(unittest.TestCase):
    def test_it_has_no_errors(self):
        self.assertEqual(mockup_contracts.check(FOLDER).errors, [])

    def test_deferring_followup_review_keeps_the_three_measured_experiments(self):
        stages = MODEL["content"]["project"]["followups"]["stages"]
        measured, deferred = stages["measured"], stages["deferred"]
        self.assertEqual(measured["cards"], ["A", "B", "C-measured"])
        self.assertEqual(deferred["cards"], measured["cards"])
        self.assertEqual(measured["answer"], "review")
        self.assertEqual(deferred["answer"], "resume")
        self.assertFalse(deferred["waiting"])

    def test_the_summary_lists_what_is_planned(self):
        s = mockup_contracts.summary(MODEL)
        self.assertGreater(s["nodes"], 500)
        self.assertEqual(len(s["planned"]), s["status"]["planned"])
        self.assertTrue(all(p["phase"] for p in s["planned"]))

    def test_a_colour_points_at_one_of_the_window(self):
        # The names are read from the code, because ui/theme.json is a person's working theme that git ignores.
        code = (FOLDER.parents[2] / "ui" / "src" / "theme.rs").read_text(encoding="utf-8")
        body = re.search(r"^pub struct Colors \{$(.*?)^\}$", code, re.M | re.S)
        self.assertIsNotNone(body, "ui/src/theme.rs has no `pub struct Colors {` closed by a line with only `}`")
        window = set(re.findall(r"^\s*pub (\w+):", body.group(1), re.M))
        self.assertTrue(window, "`pub struct Colors` in ui/src/theme.rs has no `pub <name>:` field")
        for name, c in MODEL["theme"]["tokens"]["colors"].items():
            self.assertTrue(c["theme"] is None or c["theme"] in window, f"{name} points at {c['theme']}, which ui/src/theme.rs does not have")

    def test_the_lab_tree_is_shallow_and_every_row_explains_itself(self):
        """docs/EXPLORER-PL.md: at most 4 levels, one thing per row, a card with words for everybody."""
        lab = MODEL["content"]["lab"]
        marks = {"", *MODEL["theme"]["tokens"]["marks"]}
        known = {*MODEL["content"]["project"]["objects"], *(key for state in lab["nodes"].values() for key in state)}
        for mode, rows in lab["rows"].items():
            for state in ("found", "missing"):
                shown = [r for r in rows if r.get("only", state) == state]
                keys = [r["key"] for r in shown]
                self.assertEqual(len(keys), len(set(keys)), f"{mode} {state}: a key is used twice")
                before = -1
                for r in shown:
                    self.assertLessEqual(r["level"], min(3, before + 1), f"{r['key']} skips a level")
                    before = r["level"]
                    self.assertTrue(r["summary"], f"{r['key']} has no plain sentence for its card")
                    self.assertIn(r.get("mark", ""), marks)
                    chosen = r.get("opens", {}).get("select", {}).get("id")
                    self.assertTrue(chosen in known or chosen is None, f"{r['key']} selects {chosen!r}, which Details does not know")


class Components(Breaking):
    def test_a_view_reads_only_what_it_declares(self):
        self.broken(add("panels.tasks", text("{@nothing}")), "panels.tasks", "@nothing is not a prop, an input or a loop variable")
        self.broken(add("panels.tasks", text("{$nothing}")), "$nothing is not declared")
        self.broken(add("panels.tasks", text("{lab.tasks}")), "panels.tasks", "only an input names a context")

    def test_an_input_names_a_context_and_something_in_it(self):
        self.broken(lambda m: component(m, "panels.tasks")["input"].update(more="lab.nothing"), "input more", "has no 'nothing'")
        self.broken(lambda m: component(m, "panels.tasks")["input"].update(more="@doc"), "an input begins with a context")

    def test_what_is_declared_is_used(self):
        self.broken(lambda m: component(m, "panels.tasks")["input"].update(more="lab.start"), "the input more is declared but never read")
        self.broken(lambda m: component(m, "panels.tasks").update(state={"x": {"type": "text", "default": "", "doc": "?"}}), "the state x is declared but never read")
        self.broken(lambda m: component(m, "pages.claim")["commands"].append("split"), "pages.claim", "says commands")
        self.broken(lambda m: component(m, "pages.claim")["parts"].update(spare={"view": [{"type": "Spacer"}]}), "the part spare is never used")
        self.broken(lambda m: m["components"].update({"parts.spare": {"id": "parts.spare", "kind": "part", "view": []}}), "parts.spare", "nothing draws it")

    def test_a_part_does_not_see_the_loops_around_it(self):
        def change(m):
            part = component(m, "panels.problems")["parts"]["row"]
            part["view"].append(text("{@f.key}"))
        self.broken(change, "panels.problems.row", "@f is not a prop")

    def test_whoever_draws_a_component_gives_its_props(self):
        self.broken(add("panels.tasks", {"type": "Use", "props": {"component": "parts.change"}}), "parts.change needs the prop change")
        self.broken(add("panels.tasks", {"type": "Use", "props": {"component": "parts.peek", "args": {"x": 1}}}), "parts.peek has no prop 'x'")
        self.broken(add("panels.tasks", {"type": "Use", "props": {"component": "parts.nothing"}}), "there is no component 'parts.nothing'")

    def test_a_loop_variable_hides_no_other_name(self):
        loop = {"type": "Repeat", "props": {"over": "@tasks.items", "as": "tasks"}, "template": [text("{@tasks.id}")]}
        self.broken(add("panels.tasks", loop), "@tasks hides another name")

    def test_a_component_names_nothing_of_the_example(self):
        self.broken(add("panels.tasks", button({"do": "open", "doc": "C-017"})), "panels.tasks", "names C-017")
        self.broken(lambda m: m["words"]["components"]["pages.claim"].update(scope="Where C-017 applies"), "words/en.json", "C-017")


class Widgets(Breaking):
    def test_a_widget_gets_the_props_of_its_contract(self):
        self.broken(add("panels.tasks", {"type": "Pill"}), "Pill needs text")
        self.broken(add("panels.tasks", {"type": "Spacer", "props": {"size": 4}}), "Spacer has no prop 'size'")
        self.broken(add("panels.tasks", {"type": "Nothing"}), "widgets.json has no widget 'Nothing'")
        self.broken(add("panels.tasks", {"type": "Icon", "props": {"name": "nothing"}}), "'nothing' is not one of")
        self.broken(add("panels.tasks", {"type": "Pill", "props": {"text": "1", "tone": "nothing"}}), "'nothing' is not one of")
        self.broken(add("panels.tasks", button(variant="huge")), "'huge' is not one of")
        self.broken(add("panels.tasks", {"type": "Stack", "props": {"scroll": "yes"}}), "expected true or false")
        self.broken(add("panels.tasks", {"type": "Stack", "props": {"gap": True}}), "expected a number")

    def test_slots_children_and_events(self):
        self.broken(add("panels.tasks", {"type": "Card", "props": {"icon": "file", "title": "1"}, "slots": {"foot": []}}), "Card has no slot 'foot'")
        self.broken(add("panels.tasks", {**text("1"), "children": [text("2")]}), "Text holds no children")
        self.broken(add("panels.tasks", {"type": "Button", "props": {"icon": "play"}, "on": {"hover": []}}), "Button has no event 'hover'")

    def test_a_value_from_the_content_must_suit_the_widget(self):
        self.broken(lambda m: m["content"]["lab"]["problems"]["items"][0].update(severity="awful"), "may be 'awful'")

    def test_a_widget_that_nobody_uses(self):
        def change(m):
            view = json.dumps(component(m, "pages.formula")["view"]).replace('"type": "Formula"', '"type": "Label"')
            component(m, "pages.formula")["view"] = json.loads(view)
        self.broken(change, "widgets.json", "no component uses Formula")


class Commands(Breaking):
    def test_an_action_is_a_known_command_with_known_arguments(self):
        self.broken(add("panels.tasks", button({"do": "explode"})), "commands.json has no command 'explode'")
        self.broken(add("panels.tasks", button({"do": "open"})), "the command open needs doc")
        self.broken(add("panels.tasks", button({"do": "open", "doc": "Data", "how": 1})), "has no argument 'how'")
        self.broken(add("panels.tasks", button({"do": "open", "doc": "Nothing"})), "has no page 'Nothing'")
        self.broken(add("panels.tasks", button({"do": "show", "panel": "missing-panel"})), "shows no panel 'missing-panel'")
        self.broken(add("panels.tasks", button({"do": "togglePlace", "place": "middle"})), "there is no place 'middle'")
        self.broken(add("panels.tasks", button({"do": "dialog", "id": "nothing"})), "there is no dialog 'nothing'")
        self.broken(add("panels.tasks", button({"do": "open", "doc": "Data", "view": {"zoom": 1}})), "pages.data has no state 'zoom'")
        self.broken(add("panels.tasks", button({"do": "open", "doc": "Data", "select": {"row": 1}})), "selection has no 'row'")

    def test_only_the_own_state_is_set_directly(self):
        self.broken(add("panels.tasks", button({"do": "set", "state": "lab.group", "value": 1})), "a shared context is changed by a command")
        self.broken(add("panels.tasks", button({"do": "toggle", "state": "$nothing"})), "$nothing is not declared")

    def test_an_event_gives_what_its_contract_says(self):
        self.broken(add("panels.tasks", button({"do": "open", "doc": "@event.row"})), "the event gives nothing")
        self.broken(add("panels.tasks", text("{@event.row}")), "@event exists only in the actions of an event")

    def test_keys_shots_and_scenarios_are_commands_too(self):
        self.broken(lambda m: m["manifest"]["keys"].append({"key": "F9", "do": [{"do": "explode"}]}), "mockup.json key F9", "explode")
        self.broken(lambda m: m["manifest"]["shots"].update(bad={"do": [{"do": "show", "panel": "missing-panel"}]}), "shot bad", "missing-panel")
        self.broken(lambda m: m["manifest"]["scenarios"]["morning"]["steps"][0]["do"].append({"do": "open", "doc": "Nothing"}), "scenario morning, step 1", "Nothing")

    def test_a_command_that_nobody_runs(self):
        self.broken(lambda m: m["commands"].update(explode={"doc": "?", "args": {}, "changes": []}), "nothing runs explode")


class WordsAndContent(Breaking):
    def test_a_view_holds_no_text(self):
        self.broken(add("panels.tasks", text("Hello")), "the text 'Hello' belongs in words/en.json")
        self.broken(add("panels.tasks", button({"do": "toast", "text": "Done"})), "the text 'Done' belongs in words/en.json")

    def test_words_exist_and_are_used(self):
        self.broken(add("panels.tasks", text("{@w.nothing}")), "words/en.json has no text 'nothing'")
        self.broken(lambda m: m["words"]["components"]["pages.claim"].update(spare="Hello"), "no view uses the text pages.claim.spare")

        def change(m):
            table = m["words"]["components"]["pages.lab"]
            table[next(iter(table))] += " {@nothing}"
        self.broken(change, "pages.lab", "@nothing is not a prop")

    def test_a_path_finds_something(self):
        self.broken(lambda m: [t.pop("text", None) for t in m["content"]["project"]["claim"]["lens"]], "pages.claim", "never finds a value")
        self.fine(add("panels.output", text("{@log.nothing|maybe}")))

    def test_content_that_nobody_reads(self):
        self.broken(lambda m: m["content"]["lab"].update(spare={}), "content/lab/spare.json", "no component and no command reads it")
        self.broken(lambda m: m["content"]["lab"].update(split={}), "already has a state 'split'")
        self.broken(lambda m: m["content"].update(nothing={"x": 1}), "content/nothing", "the name of a context")

    def test_targets_inside_the_content(self):
        item = lambda m: m["content"]["lab"]["problems"]["items"][0]
        self.broken(lambda m: item(m).update(opens={"doc": "Nothing"}), "content/lab/problems.json", "Nothing")
        self.broken(lambda m: item(m).update(opens={"doc": "Data", "view": {"zoom": 1}}), "pages.data has no state 'zoom'")
        self.broken(lambda m: item(m).update(opens={"rows": ["NOTHING"]}), "has no row 'NOTHING'")
        self.broken(lambda m: item(m)["fixes"][0].update(do=[{"do": "explode"}]), "content/lab/problems.json", "explode")


class Registry(Breaking):
    def test_what_a_part_follows_is_worked_out(self):
        reads, writes = mockup_registry.follows(MODEL, "panels.tasks")
        self.assertEqual((reads, writes), ({"lab"}, set()))
        model = copy.deepcopy(MODEL)
        component(model, "panels.tasks")["input"]["point"] = "selection.point"
        component(model, "panels.tasks")["commands"] = ["go"]
        reads, writes = mockup_registry.follows(model, "panels.tasks")
        self.assertEqual(reads, {"lab", "selection"})
        self.assertEqual(writes, {"app", "lab", "selection"}, "go runs open, reveal and select")

    def test_a_page_with_its_own_state_follows_the_page_context(self):
        self.assertIn("page", mockup_registry.follows(MODEL, "pages.data")[0])
        self.assertNotIn("page", mockup_registry.follows(MODEL, "pages.compare")[0])

    def registry(self, change, *words):
        self.broken(lambda m: change(m["content"]["app"]["framework"]), "framework.json", *words)

    def test_panels_and_pages(self):
        self.registry(lambda r: r["panels"]["search"].update(place="middle"), "search", "'middle'")
        self.registry(lambda r: r["panels"]["search"].update(icon="nothing"), "search", "'nothing'")
        self.registry(lambda r: r["panels"]["search"].update(component="pages.data"), "search", "not a component of the kind panel")
        self.registry(lambda r: r["pages"]["paper"].update(component="pages.project"), "the page paper is planned")
        self.registry(lambda r: r["panels"]["details"].update(key="F5"), "details", "F5")
        self.broken(lambda m: m["content"]["lab"]["documents"]["Data"].update(page="nothing"), "documents.json", "nothing")

    def test_a_drawn_panel_does_not_write_down_what_it_reads(self):
        rep, seen = Report(), []
        mockup_registry.check(copy.deepcopy(MODEL), {"panelsearch"}, lambda where, message: seen.append(message))
        self.assertTrue(any("leave out reads" in m for m in seen), seen)

    def test_moving_a_panel_is_one_line(self):
        self.fine(lambda m: m["content"]["app"]["framework"]["panels"]["history"].update(place="bottom"))

    def test_kinds_relations_and_actions(self):
        self.registry(lambda r: r["kinds"]["run"].update(page="nothing"), "run", "nothing")
        self.registry(lambda r: r["kinds"]["run"].update(color="nothing"), "run", "nothing")
        self.registry(lambda r: r["kinds"]["run"].update(icons=["nothing"]), "run", "nothing")
        self.registry(lambda r: r["relations"]["gave"].update(b=["nothing"]), "gave", "nothing")
        self.registry(lambda r: r["relations"]["gave"].update(back=""), "gave", "both directions")
        self.registry(lambda r: r["actions"]["ask"].update(makes="nothing"), "ask", "nothing")
        self.registry(lambda r: r["actions"]["ask"].update(needs="nothing"), "ask", "nothing")
        self.broken(lambda m: m["content"]["app"]["framework"]["kinds"]["run"].update(icons=["clock"]), "content/lab", "'Run'", "'play'")


class Code(unittest.TestCase):
    """mockup_code.py on small pieces of code."""

    def said(self, rule, *args) -> str:
        out: list = []
        rule(*args, lambda where, message: out.append(f"{where}: {message}"))
        return "\n".join(out)

    def test_layers(self):
        layers = lambda name, code: self.said(mockup_code.layers, f"viewer/{name}", code)
        self.assertEqual(layers("widgets/X.js", "import { el } from '../core/dom.js';\n// '#fff' in a comment is fine\n"), "")
        self.assertIn("a widget knows only its context", layers("widgets/X.js", "import { read } from '../core/paths.js';\n"))
        self.assertIn("only main.js knows every part", layers("core/x.js", "import widgets from '@all/widgets';\n"))
        self.assertIn("uses document", layers("widgets/X.js", "document.title = 1;\n"))
        self.assertIn("uses window", layers("commands/x.js", "window.x = 1;\n"))
        self.assertIn("a colour is written in the code", layers("core/x.js", "const a = '#ff00aa';\n"))

    def test_a_widget_reads_its_contract(self):
        contract = {"X": {"props": {"text": "text!", "tone": "color"}, "slots": ["tools"], "events": {"click": []}, "children": True}}
        good = "export default (cx) => cx.clickable(el('b', null, cx.text('text'), cx.text('tone'), cx.slot('tools'), cx.children(), cx.word('name')));"
        words = {"X": {"name": "n"}}
        run = lambda code, w=words, c=contract: self.said(mockup_code.widgets, {"X": code}, c, w)
        self.assertEqual(run(good), "")
        self.assertIn("never uses the prop tone", run(good.replace("cx.text('tone')", "1")))
        self.assertIn("uses the prop size", run(good.replace("'tone'", "'size'")))
        self.assertIn("never uses the slot tools", run(good.replace("cx.slot('tools')", "1")))
        self.assertIn("never uses the event click", run(good.replace("cx.clickable(", "(")))
        self.assertIn("disagree on whether it holds children", run(good.replace("cx.children()", "1")))
        self.assertIn("needs the text name", run(good, {"X": {}}))
        self.assertIn("has code but no contract", run(good, words, {}))

    def test_a_command_takes_what_it_declares(self):
        model = {"contexts": {"app": {}, "lab": {}}, "commands": {"a": {"args": {"x": "text"}, "changes": ["lab"], "runs": ["b"]}, "b": {"args": {}, "changes": ["app", "page"]}}}
        b = "export function b({ app, ask }) { app.x = ask; }\n"
        a = "export function a({ lab, run }, { x }) {\n  lab.x = x;\n  run('b');\n}\n"
        run = lambda code: self.said(mockup_code.commands, code, model)
        self.assertEqual(run(a + b), "")
        self.assertIn("a: uses the contexts ['app']", run(a.replace("{ lab,", "{ app,") + b))
        self.assertIn("a: uses the arguments ['y']", run(a.replace("{ x })", "{ y })") + b))
        self.assertIn("a: uses the commands []", run(a.replace("run('b')", "x()") + b))
        self.assertIn("b has an entry but no code", run(a))


class Styles(unittest.TestCase):
    """mockup_styles.py on small sheets: one widget X that draws the classes x and x-name."""

    TOKENS = {"colors": {"rose": {"value": "#ff8299"}}, "tones": {}, "kinds": {}, "marks": {"over": {"sign": "above", "color": "rose"}}, "origins": {}}
    CODE = {"widgets/X.js": "el('b', { class: 'x', style: '--level:1' }, el('i', { class: 'x-name' }), cx.icon('play'))", "core/y.js": "el('p', { class: 'y' })"}

    def looks(self, css: str, name: str = "widgets/X.css", contracts: dict | None = None) -> str:
        out: list = []
        mockup_styles.looks({name: css}, self.CODE, contracts or {}, self.TOKENS, {"above": "<path/>"}, lambda where, message: out.append(f"{where}: {message}"))
        return "\n".join(out)

    def test_a_sheet_belongs_to_its_widget(self):
        good = "/* #fff in a comment */ .x { color: var(--rose); white-space: nowrap; }\n@media (max-width: 9px) { .y .x-name:is(.x, .above) { margin: var(--level); } }"
        self.assertEqual(self.looks(good), "")
        self.assertIn("there is no widget of this name", self.looks(good, "widgets/Z.css"))
        self.assertIn("belongs to another sheet", self.looks(".x { margin: 0; }\n.y { margin: 0; }"))
        self.assertEqual(self.looks(".y { margin: 0; }", "style/base.css"), "")

    def test_a_class_that_nobody_draws(self):
        self.assertIn("the class gone, which no code draws", self.looks(".x.gone { margin: 0; }"))
        self.assertEqual(self.looks(".x.gone { margin: 0; }", contracts={"X": {"props": {"tone": "gone|here"}}}), "")

    def test_a_colour_has_a_name(self):
        for value in ("#fff", "rgba(0, 0, 0, .5)", "white", "color-mix(in srgb, var(--rose) 10%, black)"):
            self.assertIn("is written in the sheet", self.looks(".x { background: " + value + "; }"), value)
        self.assertIn("uses --pink, which theme/tokens.json does not name", self.looks(".x { color: var(--pink); }"))

    def test_a_measure_has_the_name_the_theme_gives_it(self):
        tokens = {**self.TOKENS, "type": {"doc": "d", "caption": {"size": 11, "spacing": 0.6, "weight": 500, "uppercase": True}},
                  "space": {"doc": "d", "m": 12}, "rows": {"doc": "d", "list": 28}}
        self.assertEqual(mockup_bundle.variables(tokens), {
            "rose": "#ff8299", "type-caption-size": "11px", "type-caption-spacing": "0.6px", "type-caption-weight": "500",
            "type-caption-case": "uppercase", "space-m": "12px", "row-list": "28px"})
        out: list = []
        css = ".x { margin: var(--space-m); height: var(--row-list); gap: var(--space-huge); }"
        mockup_styles.looks({"widgets/X.css": css}, self.CODE, {}, tokens, {"above": "<path/>"}, lambda where, message: out.append(message))
        self.assertEqual(out, ["uses --space-huge, which theme/tokens.json does not name"])

    def test_the_theme_holds_only_what_is_used(self):
        tokens = {**self.TOKENS, "colors": {**self.TOKENS["colors"], "teal": {"value": "#00ffff"}}}
        icons = {"icons": {"play": {"path": "M0"}, "stop": {"path": "M0"}}, "signs": {"above": "<path/>", "gone": "<path fill=\"#ffffff\"/>"}}
        out: list = []
        mockup_styles.theme(tokens, icons, {}, self.CODE, set(), set(), lambda where, message: out.append(message))
        self.assertEqual(out, ["nothing uses the colour teal", "nothing draws the icon stop", "nothing draws the sign gone", "gone holds a colour; use currentColor or a name of theme/tokens.json"])


class Bundle(unittest.TestCase):
    def viewer(self, files: dict) -> Path:
        folder = Path(tempfile.mkdtemp(prefix="pulse-bundle-"))
        self.addCleanup(shutil.rmtree, folder, ignore_errors=True)
        for name, code in files.items():
            (folder / name).parent.mkdir(parents=True, exist_ok=True)
            (folder / name).write_text(code, encoding="utf-8", newline="\n")
        return folder

    def refused(self, files: dict, words: str) -> None:
        with self.assertRaisesRegex(BundleError, re.escape(words)):
            mockup_bundle.bundle(self.viewer(files))

    def test_modules_come_after_what_they_import(self):
        code = mockup_bundle.bundle(self.viewer({
            "main.js": "import all from '@all/widgets';\nimport { a } from './core/a.js';\na(all);\n",
            "core/a.js": "import { b } from './b.js';\nexport function a(x) { return b + x; }\n",
            "core/b.js": "export const b = 1;\n",
            "widgets/One.js": "export default (cx) => cx;\n"}))
        places = [code.index(f"$modules['{n}'] =") for n in ("widgets/One.js", "@all/widgets", "core/b.js", "core/a.js", "main.js")]
        self.assertEqual(places, sorted(places))
        self.assertIn("One: $modules['widgets/One.js'].default", code)
        self.assertNotRegex(code, r"(?m)^(import|export) ")

    def test_what_the_bundler_cannot_read_it_refuses(self):
        self.refused({"main.js": "import {\n  a } from './a.js';\n", "a.js": "export const a = 1;\n"}, "main.js:1: write the import on one line")
        self.refused({"main.js": "export { a };\n"}, "main.js:1: export a function")
        self.refused({"main.js": "import { a } from './nothing.js';\n"}, "there is no module nothing.js")
        self.refused({"main.js": "1;\n", "spare.js": "1;\n"}, "no module imports spare.js")
        self.refused({"main.js": "import { a } from './a.js';\n", "a.js": "import { b } from './b.js';\nexport const a = 1;\n", "b.js": "import { a } from './a.js';\nexport const b = 1;\n"}, "in a circle: a.js > b.js > a.js")

    def test_the_page_carries_the_fonts_of_the_program(self):
        page = (FOLDER.parent / "workbench.html").read_text(encoding="utf-8")
        faces = re.findall(r"^(?:<style>)?@font-face\{font-family:'([^']+)';font-weight:(\d+ \d+);src:url\(data:font/ttf;base64,([A-Za-z0-9+/=]+)\)", page, re.M)
        fonts = FOLDER.parents[2] / "ui" / "assets" / "fonts"
        self.assertEqual(
            [(family, weights, base64.b64decode(data)) for family, weights, data in faces],
            [("Inter", "100 450", (fonts / "Inter-Regular.ttf").read_bytes()),
             ("Inter", "451 900", (fonts / "Inter-Medium.ttf").read_bytes()),
             ("JetBrains Mono", "100 900", (fonts / "JetBrainsMonoNL-Regular.ttf").read_bytes())])
        self.assertEqual(page.count("@font-face"), 3)

    def test_the_page_is_whole_and_the_same_every_time(self):
        page = mockup_bundle.render(FOLDER)
        self.assertEqual(page, mockup_bundle.render(FOLDER))
        self.assertNotIn("@@", re.sub(r'<script id="model".*?</script>', "", page, flags=re.S))
        self.assertNotRegex(page, r'(src|href)="')
        inside = re.search(r'<script id="model" type="application/json">(.*?)</script>', page, re.S).group(1)
        self.assertEqual(sorted(json.loads(inside)), ["commands", "components", "content", "contexts", "manifest", "theme", "words"])


class Shapes(unittest.TestCase):
    def check(self, change) -> list[str]:
        folder = Path(tempfile.mkdtemp(prefix="pulse-shapes-")) / "workbench"
        self.addCleanup(shutil.rmtree, folder.parent, ignore_errors=True)
        shutil.copytree(FOLDER, folder)
        change(folder)
        return mockup_contracts.check(folder).errors

    def edit(self, name: str, change):
        def apply(folder: Path) -> None:
            value = json.loads((folder / name).read_text(encoding="utf-8"))
            change(value)
            (folder / name).write_text(json.dumps(value), encoding="utf-8")
        return apply

    def test_every_file_has_the_form_of_its_folder(self):
        self.assertTrue(any("missing required key 'doc'" in e for e in self.check(self.edit("components/panels/tasks.json", lambda c: c.pop("doc")))))
        self.assertTrue(any("the id must be panels.tasks" in e for e in self.check(self.edit("components/panels/tasks.json", lambda c: c.update(id="panels.other")))))
        self.assertTrue(any("unexpected key 'colour'" in e for e in self.check(self.edit("content/lab/tasks.json", lambda c: c.update(colour="red")))))
        self.assertTrue(any("invalid JSON" in e for e in self.check(lambda f: (f / "commands.json").write_text("{", encoding="utf-8"))))
        self.assertTrue(any("no part of the mockup reads a file here" in e for e in self.check(lambda f: (f / "notes.json").write_text("{}", encoding="utf-8"))))


if __name__ == "__main__":
    unittest.main()
