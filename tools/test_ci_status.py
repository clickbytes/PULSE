"""Tests for tools/ci_status.py (the commit status) and tools/ci_package.py (the release folder).

Nothing is started and nothing is sent: `gh`, cargo, rustc and git are replaced, and files live in
temporary folders.

Run:  python -m unittest tools/test_ci_status.py
"""

from __future__ import annotations

import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ci_run  # noqa: E402
import ci_tree  # noqa: E402
import ci_status  # noqa: E402
import ci_package  # noqa: E402

HEAD = "0123456789abcdef0123456789abcdef01234567"
DATE = "2026-01-02T03:04:05+00:00"
NOT_RUN = "not run: an earlier step failed"
NAMES = ["checkout", "baseline", "format", "lint", "tool-tests", "oracles", "fixture-sums", "tests", "window"]


def passed(name: str, **more) -> ci_run.Outcome:
    return ci_run.Outcome(name, "passed", **more)


def nine_passed() -> list[ci_run.Outcome]:
    outcomes = [passed(name) for name in NAMES]
    outcomes[NAMES.index("tests")].tests = ci_run.Totals(1285, 0, 22)
    return outcomes


class ContextTests(unittest.TestCase):
    def test_each_level_and_system_has_its_own_lower_case_name(self):
        for system in ("Windows", "Linux", "macOS"):
            for level in ("quick", "full"):
                with self.subTest(system=system, level=level):
                    self.assertEqual(
                        ci_status.context(level, system, True), f"local-ci/{level}/{system.lower()}"
                    )

    def test_a_full_run_without_pictures_is_named_as_such(self):
        self.assertEqual(
            ci_status.context("full", "Windows", False), "local-ci/full-no-pictures/windows"
        )

    def test_pictures_do_not_matter_for_the_quick_level(self):
        self.assertEqual(ci_status.context("quick", "Linux", False), "local-ci/quick/linux")


class DescribeTests(unittest.TestCase):
    def test_a_passed_run_counts_steps_tests_and_minutes(self):
        self.assertEqual(
            ci_status.describe(nine_passed(), "Windows", 14.2 * 60),
            "9 of 9 steps passed; 1285 tests passed, 0 failed, 22 ignored; 15 min",
        )

    def test_without_a_step_named_tests_no_tests_are_reported(self):
        outcomes = [passed("format"), passed("tool-tests", tests=ci_run.Totals(5, 0, 0))]
        self.assertEqual(ci_status.describe(outcomes, "Linux", 120), "2 of 2 steps passed; 2 min")

    def test_a_step_skipped_for_a_stated_reason_counts_as_passed(self):
        outcomes = [
            passed("format"),
            ci_run.Outcome("window", "skipped", note="no Xvfb on this computer"),
        ]
        self.assertEqual(ci_status.describe(outcomes, "Linux", 60), "2 of 2 steps passed; 1 min")

    def test_two_failed_steps_are_both_named(self):
        outcomes = nine_passed()
        for name in ("tests", "window"):
            outcomes[NAMES.index(name)].state = "failed"
        self.assertEqual(
            ci_status.describe(outcomes, "Windows", 14 * 60),
            "failed: tests, window; 7 of 9 steps passed; 14 min",
        )

    def test_steps_not_run_count_in_the_total_and_not_as_passed(self):
        outcomes = [
            passed("checkout"),
            ci_run.Outcome("lint", "failed"),
            ci_run.Outcome("tests", "skipped", note=NOT_RUN),
            ci_run.Outcome("window", "skipped", note=NOT_RUN),
        ]
        self.assertEqual(
            ci_status.describe(outcomes, "Windows", 60),
            "failed: lint; 1 of 4 steps passed; 1 min",
        )

    def test_many_long_failed_names_are_cut_to_the_limit_and_counted(self):
        outcomes = [ci_run.Outcome(f"a-very-long-step-name-{i:02}", "failed") for i in range(12)]
        text = ci_status.describe(outcomes, "Windows", 600)
        self.assertLessEqual(len(text), 140)
        names = text.split(";")[0]
        self.assertRegex(names, r" and \d+ more$")
        shown = names.count("a-very-long-step-name-")
        self.assertEqual(shown + int(re.search(r"and (\d+) more", names).group(1)), 12)
        self.assertIn("0 of 12 steps passed; 10 min", text)

    def test_the_text_is_ascii(self):
        text = ci_status.describe([ci_run.Outcome("za\u017c\u00f3\u0142\u0107", "failed")], "Windows", 60)
        self.assertTrue(text.isascii(), text)

    def test_less_than_a_minute_reads_one_minute(self):
        for seconds in (0, 3):
            self.assertTrue(
                ci_status.describe([passed("format")], "Windows", seconds).endswith("; 1 min")
            )


def why(**changed) -> str | None:
    arguments = {
        "planned": list(NAMES),
        "level_steps": list(NAMES),
        "outcomes": nine_passed(),
        "modified_before": [],
        "modified_after": [],
        "head_before": HEAD,
        "head_after": HEAD,
        "untracked": [],
    }
    arguments.update(changed)
    return ci_status.refusal(**arguments)


class RefusalTests(unittest.TestCase):
    def test_a_complete_run_of_the_commit_is_recorded(self):
        self.assertIsNone(why())

    def test_an_added_step_is_no_reason(self):
        self.assertIsNone(why(planned=NAMES + ["linux-tests"]))

    def test_a_run_with_a_step_left_out_is_not_recorded(self):
        reason = why(planned=[name for name in NAMES if name not in ("lint", "window")])
        self.assertIn("left out", reason)
        self.assertIn("lint, window", reason)

    def test_tracked_files_that_differed_before_the_run_refuse_it(self):
        self.assertIn("Tracked files differed", why(modified_before=["a.rs"]))

    def test_tracked_files_that_differed_after_the_run_refuse_it(self):
        self.assertIn("(2)", why(modified_before=["a.rs"], modified_after=["a.rs", "b.rs"]))

    def test_files_that_are_not_committed_refuse_the_run_and_three_are_named(self):
        reason = why(untracked=["src/a.rs", "src/b.rs", "src/c.rs", "src/d.rs", "src/e.rs"])
        self.assertTrue(reason.startswith("5 files in the folders of the repository are not committed"))
        self.assertIn("src/a.rs, src/b.rs, src/c.rs, and 2 more", reason)
        self.assertNotIn("src/d.rs", reason)
        self.assertNotIn("more", why(untracked=["src/a.rs"]))

    def test_a_commit_that_changed_during_the_run_refuses_it(self):
        self.assertIn("commit changed", why(head_after="f" * 40))

    def test_the_first_reason_in_the_order_is_given(self):
        everything = {
            "planned": NAMES[:-1],
            "modified_after": ["a.rs"],
            "untracked": ["b.rs"],
            "head_after": "f" * 40,
        }
        self.assertIn("left out", why(**everything))
        del everything["planned"]
        self.assertIn("Tracked files differed", why(**everything))
        del everything["modified_after"]
        self.assertIn("not committed", why(**everything))
        del everything["untracked"]
        self.assertIn("commit changed", why(**everything))

    def test_a_step_not_run_because_an_earlier_one_failed_is_no_reason(self):
        outcomes = nine_passed()
        outcomes[3].state = "failed"
        for outcome in outcomes[4:]:
            outcome.state, outcome.note = "skipped", NOT_RUN
        self.assertIsNone(why(outcomes=outcomes))


class FakeRun:
    def __init__(self, returncode=0, stdout="", stderr="", error: Exception | None = None):
        self.answer = SimpleNamespace(returncode=returncode, stdout=stdout, stderr=stderr)
        self.error = error
        self.calls: list[tuple[list[str], dict]] = []

    def __call__(self, argv, **options):
        self.calls.append((argv, options))
        if self.error:
            raise self.error
        return self.answer


class PostTests(unittest.TestCase):
    def post(self, run: FakeRun, state="success", origin=("owner", "repository")):
        with mock.patch.object(ci_tree, "origin", return_value=origin):
            return ci_status.post(
                Path("."), HEAD, state, "local-ci/quick/linux", "1 of 1 steps passed", run=run
            )

    def test_gh_is_given_exactly_the_status(self):
        run = FakeRun()
        self.post(run, state="failure")
        argv, options = run.calls[0]
        self.assertEqual(
            argv,
            [
                "gh", "api", "--method", "POST", f"repos/owner/repository/statuses/{HEAD}",
                "-f", "state=failure",
                "-f", "context=local-ci/quick/linux",
                "-f", "description=1 of 1 steps passed",
            ],
        )  # fmt: skip
        self.assertEqual(
            options,
            {"capture_output": True, "text": True, "encoding": "utf-8", "errors": "replace"},
        )

    def test_success_says_what_was_recorded_and_nothing_of_the_answer(self):
        run = FakeRun(stdout='{"url": "https://example.invalid/secret"}')
        self.assertEqual(self.post(run), (True, "recorded as local-ci/quick/linux"))

    def test_without_an_origin_on_github_gh_is_not_called(self):
        run = FakeRun()
        self.assertEqual(
            self.post(run, origin=None), (False, "the remote origin is not on github.com")
        )
        self.assertEqual(run.calls, [])

    def test_a_missing_gh_is_said(self):
        self.assertEqual(
            self.post(FakeRun(error=FileNotFoundError())), (False, "gh is not installed")
        )

    def test_a_commit_github_does_not_know_asks_for_a_push(self):
        run = FakeRun(1, stderr="\ngh: No commit found for SHA (HTTP 422)\nmore\n")
        self.assertEqual(
            self.post(run),
            (False, "gh: No commit found for SHA (HTTP 422) (push the commit first)"),
        )

    def test_the_digits_422_inside_an_address_give_no_hint(self):
        run = FakeRun(1, stderr="gh: Not Found: repos/o/r/statuses/ab422cd (HTTP 404)\n")
        done, message = self.post(run)
        self.assertFalse(done)
        self.assertNotIn("push the commit first", message)

    def test_a_state_other_than_success_or_failure_is_refused(self):
        run = FakeRun()
        with self.assertRaises(ValueError):
            self.post(run, state="pending")
        self.assertEqual(run.calls, [])


def manifest(root: Path, text: str) -> None:
    (root / "ui").mkdir(parents=True, exist_ok=True)
    (root / "ui" / "Cargo.toml").write_text(text, encoding="utf-8", newline="\n")


class VersionTests(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)

    def test_the_version_of_the_window_is_read(self):
        root = Path(__file__).resolve().parents[1]
        self.assertRegex(ci_package.version(root), r"^\d+\.\d+\.\d+$")

    def test_a_manifest_without_a_version_is_an_error(self):
        manifest(self.root, '[package]\nname = "x"\n')
        with self.assertRaises(ValueError):
            ci_package.version(self.root)

    def test_the_version_of_another_table_is_not_taken(self):
        manifest(self.root, '[package]\nname = "x"\n\n[dependencies.y]\nversion = "9.9.9"\n')
        with self.assertRaises(ValueError):
            ci_package.version(self.root)


class PackageTests(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name) / "checkout"
        manifest(self.root, '[package]\nname = "pulse-ui"\nversion = "1.2.3"\n')
        self.target = Path(folder.name) / "build"
        self.st = ci_run.Settings(
            root=self.root,
            jobs=None,
            target_dir=self.target,
            out=Path(folder.name) / "logs",
            lock=False,
            lock_wait=0,
        )
        self.suffix = ".exe" if ci_run.system() == "Windows" else ""
        self.folder = self.target / "package" / f"pulse-1.2.3-{HEAD[:7]}-{ci_run.system().lower()}"
        self.changed: list[str] = []
        self.new: list[str] = []
        self.state = "passed"
        self.made = ("pulse", "pulse-ui")
        self.triple = ""
        self.argv: list[str] = []
        self.built: ci_run.Outcome | None = None
        for name, value in (
            ("modified", lambda root: list(self.changed)),
            ("untracked", lambda root: list(self.new)),
            ("head", lambda root: HEAD),
            ("commit_date", lambda root: DATE),
        ):
            patcher = mock.patch.object(ci_tree, name, side_effect=value)
            patcher.start()
            self.addCleanup(patcher.stop)
        rustc = mock.patch(
            "ci_package.subprocess.run",
            return_value=subprocess.CompletedProcess([], 0, stdout="rustc 1.0.0\n", stderr=""),
        )
        rustc.start()
        self.addCleanup(rustc.stop)

    def step(self, name, argv, **options):
        self.argv = argv
        release = Path(argv[argv.index("--target-dir") + 1]) / self.triple / "release"
        release.mkdir(parents=True, exist_ok=True)
        for program in self.made:
            (release / f"{program}{self.suffix}").write_bytes(program.encode())
        self.built = ci_run.Outcome(name, self.state, seconds=7.0, log=options["log"])
        return self.built

    def package(self, env=None, **options) -> ci_run.Outcome:
        return ci_package.package(
            self.root, self.st, env or {}, say=lambda text: None, step=self.step, **options
        )

    def build_text(self) -> str:
        return (self.folder / "BUILD.txt").read_bytes().decode("utf-8")

    def test_the_folder_holds_both_programs_and_says_what_they_were_built_from(self):
        outcome = self.package()
        self.assertEqual((outcome.state, outcome.note), ("passed", str(self.folder)))
        self.assertEqual(
            sorted(path.name for path in self.folder.iterdir()),
            sorted(["BUILD.txt", f"pulse{self.suffix}", f"pulse-ui{self.suffix}"]),
        )
        text = self.build_text()
        self.assertNotIn("\r", text)
        lines = dict(line.split(": ", 1) for line in text.splitlines())
        self.assertEqual(list(lines), ["version", "commit", "commit date", "rustc", "built"])
        self.assertEqual(
            (lines["version"], lines["commit"], lines["commit date"], lines["rustc"]),
            ("1.2.3", HEAD, DATE, "rustc 1.0.0"),
        )
        self.assertRegex(lines["built"], r"^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$")

    def test_cargo_is_told_the_build_folder(self):
        self.package()
        self.assertEqual(
            self.argv,
            ["cargo", "build", "--release", "-p", "pulse", "-p", "pulse-ui",
             "--target-dir", str(self.target)],
        )  # fmt: skip

    def test_tracked_changes_are_refused_before_anything_is_built(self):
        self.changed = ["src/lib.rs"]
        outcome = self.package()
        self.assertEqual(outcome.state, "failed")
        self.assertIn("--allow-modified", outcome.note)
        self.assertEqual(self.argv, [])

    def test_allowed_changes_are_noted_in_the_folder(self):
        self.changed = ["src/lib.rs"]
        self.assertEqual(self.package(allow_modified=True).state, "passed")
        self.assertIn("note: the files on disk were not those of the commit\n", self.build_text())

    def test_a_package_with_files_that_git_does_not_track_is_refused(self):
        self.new = ["src/a.rs", "src/b.rs"]
        outcome = self.package()
        self.assertEqual(outcome.state, "failed")
        self.assertIn("2 files in the folders of the repository are not committed", outcome.note)
        self.assertNotIn("tracked files", outcome.note)
        self.assertEqual(self.argv, [])
        self.changed = ["src/lib.rs"]
        self.assertIn("1 tracked files differ from the commit and 2 files", self.package().note)

    def test_allowed_untracked_files_are_noted_in_the_folder(self):
        self.new = ["src/a.rs"]
        self.assertEqual(self.package(allow_modified=True).state, "passed")
        self.assertIn("note: the files on disk were not those of the commit\n", self.build_text())

    def test_a_failed_build_is_returned_as_it_is_and_nothing_is_copied(self):
        self.state = "failed"
        outcome = self.package()
        self.assertIs(outcome, self.built)
        self.assertFalse((self.target / "package").exists())

    def test_a_missing_program_fails_and_is_named_without_its_folder(self):
        self.made = ("pulse",)
        outcome = self.package()
        self.assertEqual(outcome.state, "failed")
        self.assertEqual(outcome.note, f"the build passed but pulse-ui{self.suffix} is missing")
        self.assertFalse(self.folder.exists())

    def test_an_older_folder_of_the_same_name_is_replaced(self):
        self.folder.mkdir(parents=True)
        (self.folder / "stale").write_text("old", encoding="utf-8")
        self.assertEqual(self.package().state, "passed")
        self.assertFalse((self.folder / "stale").exists())
        self.assertTrue((self.folder / "BUILD.txt").is_file())

    def test_a_named_platform_moves_where_the_programs_are_read(self):
        self.triple = "some-triple"
        outcome = self.package({"CARGO_BUILD_TARGET": "some-triple"})
        self.assertEqual(outcome.state, "passed", outcome.note)
        self.assertTrue((self.folder / f"pulse{self.suffix}").is_file())

    def test_a_given_folder_takes_the_package(self):
        out = self.root.parent / "elsewhere"
        outcome = self.package(out=out)
        self.assertEqual(Path(outcome.note).parent, out)


if __name__ == "__main__":
    unittest.main()
