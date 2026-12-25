"""Tests for tools/ci.py and tools/ci_steps.py: the plan, the parity with the workflow, the
command of each step, the run, the summary and the exit codes.

No test starts a program of a step, takes the build lock of the computer, reads the
settings file of a person or reaches GitHub.

Run:  py -3 -m unittest tools/test_ci.py
"""

from __future__ import annotations

import contextlib
import io
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ci  # noqa: E402
import ci_package  # noqa: E402
import ci_run  # noqa: E402
import ci_status  # noqa: E402
import ci_steps  # noqa: E402
import ci_tree  # noqa: E402

WORKFLOW = Path(__file__).resolve().parents[1] / ".github" / "workflows" / "ci.yml"
QUICK = ["checkout", "baseline", "format", "lint", "tool-tests"]
FULL = QUICK + ["oracles", "fixture-sums", "tests", "window"]
HEAD = "0123456789abcdef0123456789abcdef01234567"
SNAPSHOTS = "pulse-ui/snapshots"
SOFTWARE = ("PULSE_UI_FEATURES", "WGPU_BACKEND", "WGPU_ADAPTER_NAME")


class FakeTools(unittest.TestCase):
    """A temporary folder, and stand-ins for every program and question a step has."""

    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.calls: list[dict] = []
        self.failing: set[str] = set()  # a part of a command line that makes it fail
        self.programs = {"pwsh": "pwsh", "Xvfb": "Xvfb", "docker": "docker"}
        self.docker_info = 0
        self.patch(ci_run, "step", self.fake_step)
        self.patch(ci_steps.shutil, "which", lambda name: self.programs.get(name))
        self.subprocess = self.patch(ci_steps.subprocess, "run", mock.Mock(side_effect=self.fake_subprocess))
        self.remarks = self.patch(ci_tree, "remarks", mock.Mock(return_value=[]))
        self.changed = self.patch(ci_tree, "fixtures_changed", mock.Mock(return_value=[]))
        self.sums = self.patch(ci_tree, "fixture_sums", mock.Mock(return_value=[]))
        # The answer of the real question depends on the drive of the temporary folder.
        self.real_hard_links = ci_steps._takes_hard_links
        self.hard_links = {"logs": True, "spare": True}
        self.patch(ci_steps, "_takes_hard_links", self.fake_hard_links)

    def patch(self, target: object, name: str, new: object):
        patcher = mock.patch.object(target, name, new)
        patcher.start()
        self.addCleanup(patcher.stop)
        return new

    def fake_step(self, name, argv, *, cwd, env, log, timeout=None, totals=None) -> ci_run.Outcome:
        self.calls.append({"name": name, "argv": argv, "env": env, "cwd": cwd, "log": log, "timeout": timeout})
        line = " ".join(argv)
        if any(part in line for part in self.failing):
            return ci_run.Outcome(name, "failed", seconds=1.0, note="exit code 1", log=log)
        return ci_run.Outcome(name, "passed", seconds=1.0, log=log)

    def fake_hard_links(self, folder: Path) -> bool:
        logs = folder == self.root / "out" / "window"
        return self.hard_links["logs" if logs else "spare"]

    def fake_subprocess(self, argv, **kwargs):
        return subprocess.CompletedProcess(argv, self.docker_info)

    def context(self, *, system="Windows", pictures=True, jobs=None, target_dir=None, env=None):
        settings = ci_run.Settings(
            root=self.root,
            jobs=jobs,
            target_dir=target_dir,
            out=self.root / "out",
            lock=False,
            lock_wait=1,
        )
        return ci_steps.Context(
            root=self.root,
            settings=settings,
            env={"PATH": "x"} if env is None else env,
            pictures=pictures,
            system=system,
            say=lambda line: None,
        )

    def run_step(self, name: str, ctx: ci_steps.Context) -> ci_run.Outcome:
        step = next(step for step in ci_steps.STEPS if step.name == name)
        return step.run(ctx)

    def lines(self) -> list[str]:
        return [" ".join(call["argv"]) for call in self.calls]


class PlanTests(unittest.TestCase):
    def names(self, *args, **kwargs) -> list[str]:
        return [step.name for step in ci_steps.plan(*args, **kwargs)]

    def test_the_levels_hold_their_steps_in_order(self):
        self.assertEqual(self.names("quick"), QUICK)
        self.assertEqual(self.names("full"), FULL)

    def test_every_step_of_quick_is_in_full(self):
        self.assertTrue(set(self.names("quick")) <= set(self.names("full")))

    def test_linux_adds_its_tests_last(self):
        self.assertEqual(self.names("full", linux=True), FULL + ["linux-tests"])
        self.assertEqual(self.names("quick", linux=True), QUICK + ["linux-tests"])

    def test_only_keeps_the_order_of_the_table_and_skip_leaves_out(self):
        self.assertEqual(self.names("full", only=["tests", "format"]), ["format", "tests"])
        self.assertEqual(self.names("quick", skip=["lint"]), ["checkout", "baseline", "format", "tool-tests"])
        self.assertEqual(self.names("full", only=["linux-tests"], linux=True), ["linux-tests"])

    def test_a_name_that_cannot_be_meant_is_named_in_the_error(self):
        for kwargs, name in (
            ({"only": ["nothing"]}, "nothing"),
            ({"skip": ["nothing"]}, "nothing"),
            ({"only": ["window"]}, "window"),
            ({"only": ["linux-tests"]}, "linux-tests"),
        ):
            with self.subTest(kwargs=kwargs):
                with self.assertRaisesRegex(ValueError, name):
                    ci_steps.plan("quick", **kwargs)

    def test_step_names_are_unique_and_every_step_has_a_time_limit(self):
        names = [step.name for step in ci_steps.STEPS]
        self.assertEqual(len(names), len(set(names)))
        for step in ci_steps.STEPS:
            self.assertGreater(step.minutes, 0, step.name)
            self.assertEqual(step.minutes, ci_steps.MINUTES[step.name])


def workflow_run_lines() -> list[str]:
    """The shell lines of every `run:` of the workflow, one line or a block."""
    found: list[str] = []
    block = None  # the indentation of an open `run: |`
    for line in WORKFLOW.read_text(encoding="utf-8").splitlines():
        indent = len(line) - len(line.lstrip())
        if block is not None:
            if not line.strip() or indent > block:
                found.append(line.strip())
                continue
            block = None
        match = re.match(r"^(\s*(?:- )?)run:\s*(.*)$", line)
        if match:
            if match.group(2).startswith("|"):
                block = len(match.group(1))
            else:
                found.append(match.group(2))
    return [line for line in found if line]


class WorkflowParityTests(FakeTools):
    def collect(self) -> list[str]:
        for system in ("Windows", "Linux"):
            for step in ci_steps.plan("full"):
                step.run(self.context(system=system))
        return self.lines()

    def test_every_check_of_the_workflow_has_a_local_step(self):
        commands = self.collect()
        workflow = "\n".join(workflow_run_lines())
        for program in (
            "tools/verify.py",
            "tools/oracle_real.py",
            "tools/oracle_inbox.py",
            "tools/oracle_view.py",
            "cargo fmt",
            "cargo clippy",
            "cargo test",
            "tools/windows_window.ps1",
            "tools/linux_window.sh",
        ):
            with self.subTest(program=program):
                self.assertIn(program, workflow)
                self.assertTrue(any(program in command for command in commands), program)
        self.assertTrue(any("cargo clippy" in c and c.endswith("-- -D warnings") for c in commands))

    def test_a_tool_or_cargo_command_added_to_the_workflow_needs_a_local_step(self):
        commands = "\n".join(self.collect())
        workflow = "\n".join(workflow_run_lines())
        tools = set(re.findall(r"tools/[\w.-]+\.(?:py|sh|ps1)", workflow))
        self.assertTrue(tools)
        self.assertEqual(tools - set(re.findall(r"tools/[\w.-]+\.(?:py|sh|ps1)", commands)), set())
        cargo = set(re.findall(r"\bcargo (\w+)", workflow))
        self.assertEqual(cargo - set(re.findall(r"\bcargo (\w+)", commands)), set())

    def test_the_checks_of_the_fixtures_stand_for_their_shell_lines(self):
        workflow = "\n".join(workflow_run_lines())
        self.assertIn("git diff --exit-code -- fixtures", workflow)
        self.assertIn("sha256sum -c", workflow)
        self.collect()
        self.assertTrue(self.changed.called)
        self.assertTrue(self.sums.called)


class StepTests(FakeTools):
    def test_lint_runs_with_and_without_the_pictures_feature(self):
        outcome = self.run_step("lint", self.context())
        first, second = (call["argv"] for call in self.calls)
        self.assertIn(SNAPSHOTS, first)
        self.assertNotIn("--features", second)
        self.assertEqual(outcome.seconds, 2.0)
        self.assertEqual(self.calls[0]["log"], self.calls[1]["log"])

    def test_lint_without_pictures_or_after_a_failure_runs_once(self):
        self.run_step("lint", self.context(pictures=False))
        self.assertEqual(len(self.calls), 1)
        self.assertNotIn("--features", self.calls[0]["argv"])
        self.calls.clear()
        self.failing = {"clippy"}
        self.assertEqual(self.run_step("lint", self.context()).state, "failed")
        self.assertEqual(len(self.calls), 1)

    def test_tests_go_on_after_a_failure_and_draw_only_with_pictures(self):
        self.run_step("tests", self.context())
        self.run_step("tests", self.context(pictures=False))
        with_pictures, without = (call["argv"] for call in self.calls)
        self.assertIn("--no-fail-fast", with_pictures)
        self.assertIn("--no-fail-fast", without)
        self.assertIn(SNAPSHOTS, with_pictures)
        self.assertNotIn("--features", without)
        self.assertEqual(self.calls[0]["timeout"], 120 * 60)

    def test_the_window_of_a_check_is_always_off_screen(self):
        for inherited in ({}, {"PULSE_WINDOW_OFFSCREEN": "0"}):
            self.calls.clear()
            self.run_step("window", self.context(env=dict(inherited)))
            env = self.calls[0]["env"]
            self.assertEqual(env["PULSE_WINDOW_OFFSCREEN"], "1")
            self.assertEqual(Path(env["OUT"]), self.root / "out" / "window")
            self.assertNotIn("TARGET_DIR", env)
            for name in SOFTWARE:
                self.assertNotIn(name, env)

    def window_that_writes(self, seen: list[Path]):
        def window(name, argv, *, cwd, env, log, timeout=None, totals=None):
            spare = Path(env["OUT"])
            seen.append(spare)
            (spare / "shots").mkdir(parents=True, exist_ok=True)
            (spare / "shots" / "one.png").write_bytes(b"png")
            log.parent.mkdir(parents=True, exist_ok=True)
            log.write_text("window run: passed\n", encoding="utf-8")
            return ci_run.Outcome(name, "passed", seconds=1.0, log=log)

        return window

    def test_the_window_writes_elsewhere_when_the_logs_take_no_hard_links(self):
        # The window places a screenshot with a hard link; a build folder on exFAT has none.
        self.hard_links["logs"] = False
        seen: list[Path] = []
        self.patch(ci_run, "step", self.window_that_writes(seen))
        wanted = self.root / "out" / "window"
        (wanted / "shots").mkdir(parents=True)
        (wanted / "shots" / "earlier.png").write_bytes(b"old")
        outcome = self.run_step("window", self.context())
        self.assertEqual(outcome.state, "passed")
        self.assertNotEqual(seen[0], wanted)
        self.assertFalse(seen[0].exists(), "the temporary folder is removed")
        self.assertEqual((wanted / "shots" / "one.png").read_bytes(), b"png")
        self.assertFalse((wanted / "shots" / "earlier.png").exists(), "a screenshot of an earlier run is gone")
        log = (self.root / "out" / "window.log").read_text(encoding="utf-8")
        self.assertIn("window run: passed", log)
        self.assertIn("no hard links", log)
        self.assertIn(str(wanted), log)

    def test_the_files_of_the_window_stay_where_they_are_when_they_cannot_be_copied(self):
        self.hard_links["logs"] = False
        seen: list[Path] = []
        self.patch(ci_run, "step", self.window_that_writes(seen))
        self.patch(ci_steps.shutil, "copytree", mock.Mock(side_effect=OSError(28, "No space left on device")))
        outcome = self.run_step("window", self.context())
        self.addCleanup(shutil.rmtree, seen[0], True)
        self.assertEqual(outcome.state, "passed")
        self.assertEqual((seen[0] / "shots" / "one.png").read_bytes(), b"png")
        log = (self.root / "out" / "window.log").read_text(encoding="utf-8")
        self.assertIn("No space left on device", log)
        self.assertIn(f"still in {seen[0]}", log)

    def test_the_window_is_not_started_when_no_folder_takes_hard_links(self):
        self.hard_links = {"logs": False, "spare": False}
        made: list[Path] = []
        real = tempfile.mkdtemp

        def mkdtemp(**kwargs):
            made.append(Path(real(**kwargs)))
            return str(made[-1])

        self.patch(ci_steps.tempfile, "mkdtemp", mkdtemp)
        outcome = self.run_step("window", self.context())
        self.assertEqual(outcome.state, "failed")
        self.assertIn("hard links", outcome.note)
        self.assertEqual(self.calls, [])
        self.assertFalse(made[0].exists(), "the temporary folder is removed")
        self.assertIn("TEMP", (self.root / "out" / "window.log").read_text(encoding="utf-8"))

    def test_the_temporary_folder_of_the_window_is_removed_when_the_run_is_interrupted(self):
        self.hard_links["logs"] = False
        seen: list[Path] = []

        def window(name, argv, *, cwd, env, log, timeout=None, totals=None):
            seen.append(Path(env["OUT"]))
            raise KeyboardInterrupt

        self.patch(ci_run, "step", window)
        with self.assertRaises(KeyboardInterrupt):
            self.run_step("window", self.context())
        self.assertNotEqual(seen[0], self.root / "out" / "window")
        self.assertFalse(seen[0].exists())

    def test_a_folder_is_asked_for_hard_links_without_leaving_a_file(self):
        folder = self.root / "new" / "window"
        with mock.patch.object(ci_steps.os, "link") as link:
            self.assertTrue(self.real_hard_links(folder))
        self.assertEqual(link.call_count, 1)
        self.assertEqual(list(folder.iterdir()), [])
        with mock.patch.object(ci_steps.os, "link", side_effect=OSError(1, "Incorrect function")):
            self.assertFalse(self.real_hard_links(folder))
        self.assertEqual(list(folder.iterdir()), [])

    def test_a_folder_that_cannot_be_made_takes_no_hard_links(self):
        (self.root / "file").write_bytes(b"")
        self.assertFalse(self.real_hard_links(self.root / "file" / "window"))

    def test_the_window_gets_the_target_folder_of_the_settings(self):
        self.run_step("window", self.context(target_dir=self.root / "build"))
        self.assertEqual(self.calls[0]["env"]["TARGET_DIR"], str(self.root / "build"))

    def test_the_software_renderer_is_chosen_only_without_pictures_and_not_over_a_choice(self):
        self.run_step("window", self.context(pictures=False, env={"WGPU_BACKEND": "vulkan"}))
        env = self.calls[0]["env"]
        self.assertEqual(env["PULSE_UI_FEATURES"], "wgpu")
        self.assertEqual(env["WGPU_ADAPTER_NAME"], "Microsoft Basic Render Driver")
        self.assertEqual(env["WGPU_BACKEND"], "vulkan")

    def test_the_window_on_linux_builds_in_the_checkout(self):
        self.run_step("window", self.context(system="Linux", env={"SRC": "/src", "TARGET_DIR": "/cache"}))
        env = self.calls[0]["env"]
        self.assertEqual(env["SRC"], str(self.root))
        self.assertEqual(env["TARGET_DIR"], str(self.root / "target"))

    def test_the_window_is_skipped_with_a_reason_where_it_cannot_run(self):
        del self.programs["Xvfb"]
        linux = self.run_step("window", self.context(system="Linux"))
        mac = self.run_step("window", self.context(system="macOS"))
        self.assertEqual((linux.state, linux.note), ("skipped", "no Xvfb on this computer"))
        self.assertEqual(mac.state, "skipped")
        self.assertIn("Windows and Linux only", mac.note)
        self.assertEqual(self.calls, [])

    def test_no_step_changes_the_environment_of_the_run(self):
        for system in ("Windows", "Linux"):
            for pictures in (True, False):
                env = {"PATH": "x"}
                ctx = self.context(system=system, pictures=pictures, env=env, jobs=2)
                for step in ci_steps.STEPS:
                    step.run(ctx)
                self.assertEqual(env, {"PATH": "x"})

    def test_the_oracles_stop_at_the_first_script_that_fails(self):
        self.failing = {"oracle_inbox"}
        outcome = self.run_step("oracles", self.context())
        self.assertEqual(outcome.state, "failed")
        self.assertEqual([call["argv"][-1] for call in self.calls], list(ci_steps.ORACLES[:2]))
        self.assertFalse(self.changed.called)

    def test_the_oracles_share_the_time_of_the_step(self):
        self.run_step("oracles", self.context())
        self.assertEqual([call["timeout"] for call in self.calls], [1200, 1199, 1198])

    def test_the_oracles_fail_when_fixtures_differ_afterwards(self):
        self.changed.return_value = ["fixtures/a", "fixtures/b", "fixtures/c", "fixtures/d"]
        outcome = self.run_step("oracles", self.context())
        self.assertEqual(outcome.state, "failed")
        self.assertIn("4 files under fixtures differ", outcome.note)
        self.assertIn("and 1 more", outcome.note)
        self.assertIn("fixtures/d", outcome.log.read_text(encoding="utf-8"))

    def test_wrong_fixture_sums_are_named(self):
        self.sums.return_value = ["a (differs)", "b (missing)"]
        outcome = self.run_step("fixture-sums", self.context())
        self.assertEqual(outcome.state, "failed")
        self.assertEqual(outcome.note, "a (differs), b (missing)")
        self.assertIn("b (missing)", outcome.log.read_text(encoding="utf-8"))

    def test_the_checkout_passes_and_keeps_its_remarks(self):
        self.remarks.return_value = ["Do this."]
        outcome = self.run_step("checkout", self.context())
        self.assertEqual((outcome.state, outcome.note), ("passed", "1 remark"))
        self.assertEqual(outcome.remarks, ["Do this."])
        self.assertEqual(outcome.log.read_text(encoding="utf-8"), "Do this.\n")

    def test_linux_tests_fail_when_docker_does_not_answer(self):
        self.docker_info = 1
        outcome = self.run_step("linux-tests", self.context())
        self.assertEqual((outcome.state, outcome.note), ("failed", "Docker does not answer"))
        self.assertEqual(self.calls, [])

    def container(self) -> str:
        argv = self.calls[0]["argv"]
        return argv[argv.index("--name") + 1]

    def removals(self) -> list[list[str]]:
        return [call.args[0] for call in self.subprocess.call_args_list if call.args[0][1] == "rm"]

    def test_linux_tests_name_the_container_and_leave_a_passed_one_to_docker(self):
        self.run_step("linux-tests", self.context(jobs=3))
        argv = self.calls[0]["argv"]
        self.assertEqual(self.container(), f"pulse-ci-{os.getpid()}")
        self.assertEqual(argv[argv.index("--cpus") + 1], "3")
        self.assertIn("CARGO_BUILD_JOBS=3", argv)
        self.assertEqual(self.removals(), [])

    def test_linux_tests_remove_the_container_when_the_step_did_not_pass(self):
        self.failing = {"docker run"}
        self.run_step("linux-tests", self.context())
        self.assertEqual(self.removals(), [["docker", "rm", "-f", self.container()]])

    def test_linux_tests_remove_the_container_when_interrupted(self):
        with mock.patch.object(ci_run, "step", side_effect=KeyboardInterrupt):
            with self.assertRaises(KeyboardInterrupt):
                self.run_step("linux-tests", self.context())
        self.assertEqual(len(self.removals()), 1)


def made_up(name: str, state: str = "passed", error: BaseException | None = None) -> ci_steps.Step:
    def run(ctx):
        if error is not None:
            raise error
        return ci_run.Outcome(name, state, seconds=2.0)

    return ci_steps.Step(name, name, ("quick",), run)


class RunTests(FakeTools):
    def run_made_up(self, steps, keep_going=False):
        said: list[str] = []
        outcomes = ci.run_steps(steps, self.context(), keep_going, said.append)
        return outcomes, said

    def test_all_steps_pass(self):
        outcomes, said = self.run_made_up([made_up("a"), made_up("b"), made_up("c")])
        self.assertEqual([o.state for o in outcomes], ["passed"] * 3)
        self.assertTrue(any("[2/3] b" in line for line in said))

    def test_after_a_failed_step_the_rest_is_not_run(self):
        outcomes, said = self.run_made_up([made_up("a", "failed"), made_up("b"), made_up("c")])
        self.assertEqual([o.state for o in outcomes], ["failed", "skipped", "skipped"])
        self.assertEqual({o.note for o in outcomes[1:]}, {"not run: an earlier step failed"})
        self.assertFalse(any("[2/3]" in line for line in said))

    def test_keep_going_runs_the_rest(self):
        outcomes, _ = self.run_made_up([made_up("a", "failed"), made_up("b")], keep_going=True)
        self.assertEqual([o.state for o in outcomes], ["failed", "passed"])

    def test_a_step_that_raises_is_failed_with_the_text_in_ascii(self):
        outcomes, _ = self.run_made_up([made_up("a", error=RuntimeError("broken \u0142\nhere"))])
        self.assertEqual(outcomes[0].state, "failed")
        self.assertEqual(outcomes[0].note, "RuntimeError: broken \\u0142 here")

    def test_the_log_of_a_failed_step_is_shown(self):
        def run(ctx):
            log = self.root / "a.log"
            log.write_text("fine\nerror: this is why\n", encoding="utf-8")
            return ci_run.Outcome("a", "failed", seconds=1.0, log=log)

        _, said = self.run_made_up([ci_steps.Step("a", "a", ("quick",), run)])
        self.assertIn("        error: this is why", said)


class SummaryTests(FakeTools):
    def outcomes(self):
        return [
            ci_run.Outcome("checkout", "passed", seconds=1.0, note="1 remark", remarks=["Do this."]),
            ci_run.Outcome("tests", "passed", seconds=61.0, tests=ci_run.Totals(5, 0, 1)),
            ci_run.Outcome("window", "skipped", note="no Xvfb on this computer"),
        ]

    def test_the_dict_has_the_keys_of_the_specification(self):
        _, data = ci.summary("full", HEAD, self.context(), self.outcomes(), 62.0)
        self.assertEqual(
            set(data), {"level", "head", "system", "pictures", "seconds", "result", "steps"}
        )
        for step in data["steps"]:
            self.assertEqual(set(step), {"name", "state", "seconds", "note", "tests", "remarks"})
        self.assertEqual(data["steps"][1]["tests"], {"passed": 5, "failed": 0, "ignored": 1})
        self.assertIsNone(data["steps"][0]["tests"])

    def test_the_text_has_a_row_per_step_the_remarks_and_the_result(self):
        text, _ = ci.summary("full", HEAD, self.context(), self.outcomes(), 62.0)
        for name in ("checkout", "tests", "window"):
            self.assertRegex(text, rf"(?m)^\| {name} ")
        self.assertIn("5 passed, 0 failed, 1 ignored", text)
        self.assertIn("- Do this.", text)
        self.assertIn("Result: passed in 2 min", text)

    def test_a_step_skipped_for_a_reason_does_not_fail_the_run(self):
        self.assertEqual(ci.result(self.outcomes()), "passed")
        self.assertEqual(ci.result([ci_run.Outcome("a", "failed")]), "failed")

    def test_minutes_are_rounded_up_to_at_least_one(self):
        self.assertEqual([ci.minutes(s) for s in (0, 60, 61)], [1, 1, 2])


class MainTests(FakeTools):
    def setUp(self) -> None:
        super().setUp()
        environ = mock.patch.dict(os.environ)
        environ.start()
        self.addCleanup(environ.stop)
        for name in ("CARGO_TARGET_DIR", "PULSE_CI_JOBS", "PULSE_CI_LOCK_WAIT"):
            os.environ.pop(name, None)
        self.user = self.patch(ci_run, "read_user_file", mock.Mock(return_value={}))
        self.patch(ci_run, "interrupt_on_signals", mock.Mock())
        self.patch(ci_run, "lock_dir", mock.Mock(return_value=self.root / "lock"))
        self.patch(ci_run, "system", mock.Mock(return_value="Windows"))
        self.head = self.patch(ci_tree, "head", mock.Mock(return_value=HEAD))
        self.modified = self.patch(ci_tree, "modified", mock.Mock(return_value=[]))
        self.patch(ci_tree, "untracked", mock.Mock(return_value=[]))
        self.post = self.patch(ci_status, "post", mock.Mock(return_value=(True, "recorded")))
        self.said: list[str] = []
        self.out = self.root / "run"

    def main(self, *argv: str) -> int:
        self.stdout, self.stderr = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(self.stdout), contextlib.redirect_stderr(self.stderr):
            return ci.main(list(argv), say=self.said.append)

    def check(self, *argv: str) -> int:
        return self.main(*argv, "--no-lock", "--out", str(self.out))

    def test_list_prints_one_line_per_step(self):
        self.assertEqual(self.main("list"), 0)
        self.assertEqual([line.split()[0] for line in self.said], FULL)
        self.said.clear()
        self.assertEqual(self.main("list", "quick"), 0)
        self.assertEqual(len(self.said), len(QUICK))
        self.assertEqual(self.calls, [])

    def test_wrong_arguments_return_two(self):
        for argv in (
            [],
            ["nothing"],
            ["quick", "--jobs", "many"],
            ["quick", "--only", ""],
            ["quick", "--only", "nothing"],
            ["quick", "--only", "lint", "--skip", "lint"],
        ):
            with self.subTest(argv=argv):
                self.assertEqual(self.main(*argv), 2)
        self.assertEqual(self.calls, [])

    def test_help_returns_zero(self):
        self.assertEqual(self.main("--help"), 0)
        self.assertIn("exit codes", self.stdout.getvalue())

    def test_a_bad_setting_returns_two_before_the_lock(self):
        self.user.return_value = {"jobs": 0}
        with mock.patch.object(ci_run, "BuildLock") as lock:
            self.assertEqual(self.main("quick", "--out", str(self.out)), 2)
        self.assertFalse(lock.called)
        self.assertEqual(self.calls, [])

    def test_a_passed_run_returns_zero_and_writes_both_summaries(self):
        self.assertEqual(self.check("quick"), 0)
        data = json.loads((self.out / "summary.json").read_text(encoding="utf-8"))
        self.assertEqual((data["result"], data["head"]), ("passed", HEAD))
        self.assertEqual([step["name"] for step in data["steps"]], QUICK)
        self.assertIn("Result: passed", (self.out / "summary.md").read_text(encoding="utf-8"))
        self.assertFalse(self.post.called)

    def test_a_failed_step_returns_one(self):
        self.failing = {"cargo fmt"}
        self.assertEqual(self.check("quick"), 1)

    def test_the_commit_of_a_run_is_read_with_the_lock_held(self):
        order: list[str] = []
        lock = mock.MagicMock()
        lock.__enter__.side_effect = lambda: order.append("lock")
        lock.__exit__.side_effect = lambda *exc: order.append("free")
        self.head.side_effect = lambda root: order.append("head") or HEAD
        self.modified.side_effect = lambda root: order.append("modified") or []
        with mock.patch.object(ci_run, "BuildLock", return_value=lock):
            self.assertEqual(self.main("quick", "--out", str(self.out)), 0)
        self.assertEqual(order, ["lock", "head", "modified", "free"])

    def test_a_lock_that_is_not_free_in_time_returns_three(self):
        with mock.patch.object(ci_run, "BuildLock") as lock:
            lock.return_value.__enter__.side_effect = ci_run.LockTimeout("busy")
            self.assertEqual(self.main("quick", "--out", str(self.out)), 3)
        self.assertEqual(self.said, ["busy"])
        self.assertEqual(self.calls, [])

    def test_a_lock_that_cannot_be_made_returns_one(self):
        with mock.patch.object(ci_run, "BuildLock") as lock:
            lock.return_value.__enter__.side_effect = PermissionError("denied")
            self.assertEqual(self.main("quick", "--out", str(self.out)), 1)
        self.assertIn("The build lock cannot be taken", self.said[0])

    def test_an_interrupted_step_returns_130(self):
        with mock.patch.object(ci_run, "step", side_effect=KeyboardInterrupt):
            self.assertEqual(self.check("quick"), 130)
        self.assertEqual(self.said[-1], "Stopped.")

    def test_a_run_with_steps_left_out_is_not_recorded(self):
        self.assertEqual(self.check("quick", "--skip", "lint", "--report"), 0)
        self.assertTrue(any(line.startswith("Not recorded:") for line in self.said))
        self.assertFalse(self.post.called)

    def test_a_whole_passed_run_is_recorded_as_success(self):
        self.assertEqual(self.check("quick", "--report"), 0)
        _, sha, state, context, _ = self.post.call_args.args
        self.assertEqual((sha, state), (HEAD, "success"))
        self.assertEqual(context, ci_status.context("quick", "Windows", True))
        self.assertIn("Recorded: recorded", self.said)

    def test_a_git_error_while_packaging_returns_one(self):
        error = ci_tree.GitError("no git")
        with mock.patch.object(ci_package, "package", side_effect=error):
            self.assertEqual(self.main("package", "--no-lock", "--target-dir", str(self.root / "t")), 1)
        self.assertIn("Not packaged: GitError: no git", self.said)


if __name__ == "__main__":
    unittest.main()
