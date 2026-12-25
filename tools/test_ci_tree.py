"""Tests for tools/ci_tree.py: what the checkout and git say.

Git runs only in temporary repositories that the tests make, with the person's own
settings switched off. Nothing uses the network.

Run:  py -3 -m unittest tools/test_ci_tree.py
"""

from __future__ import annotations

import hashlib
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ci_tree  # noqa: E402

DATE = "2020-01-02T03:04:05+02:00"
IGNORE = "*.log\nui/tests/snapshots/*.new.png\nui/tests/snapshots/*.diff.png\nui/tests/snapshots/*.old.png\n"
_environment: mock._patch_dict
_settings: tempfile.TemporaryDirectory


def setUpModule() -> None:
    """Keep the person's git settings, ignore files and GIT_* variables out of every call."""
    global _environment, _settings
    _settings = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
    _environment = mock.patch.dict(os.environ)
    _environment.start()
    for key in [key for key in os.environ if key.upper().startswith("GIT_")]:
        del os.environ[key]
    os.environ.update(
        GIT_CONFIG_GLOBAL=os.devnull,
        GIT_CONFIG_NOSYSTEM="1",
        XDG_CONFIG_HOME=_settings.name,
        GIT_AUTHOR_DATE=DATE,
        GIT_COMMITTER_DATE=DATE,
    )


def tearDownModule() -> None:
    _environment.stop()
    _settings.cleanup()


def run_git(root: Path, *args: str) -> str:
    command = ["git", "-c", "safe.directory=" + root.as_posix(), "-C", str(root), *args]
    return subprocess.run(command, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def write(root: Path, name: str, content: str | bytes) -> None:
    path = root / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(content.encode("utf-8") if isinstance(content, str) else content)


def folder(case: type[unittest.TestCase] | unittest.TestCase) -> Path:
    """A temporary folder that goes away with the test or the class."""
    temporary = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
    if isinstance(case, type):
        case.addClassCleanup(temporary.cleanup)
    else:
        case.addCleanup(temporary.cleanup)
    return Path(temporary.name)


def repository(case: type[unittest.TestCase] | unittest.TestCase, files: dict[str, str]) -> Path:
    """A temporary repository that holds `files` in one commit."""
    root = folder(case)
    run_git(root, "init", "-q")
    for key, value in (("user.name", "Test"), ("user.email", "test@example.invalid"),
                       ("core.autocrlf", "false"), ("commit.gpgsign", "false")):
        run_git(root, "config", key, value)
    for name, content in files.items():
        write(root, name, content)
    run_git(root, "add", "-A")
    run_git(root, "commit", "-q", "-m", "start")
    return root


class Git(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.root = repository(cls, {"a.txt": "a\n"})

    def test_git_returns_what_the_command_prints(self):
        self.assertEqual(ci_tree.git(self.root, "ls-files"), "a.txt\n")

    def test_a_failing_command_raises_with_the_first_line_of_git(self):
        with self.assertRaises(ci_tree.GitError) as raised:
            ci_tree.git(self.root, "rev-parse", "--verify", "no-such-revision")
        self.assertTrue(str(raised.exception).startswith("fatal:"), str(raised.exception))
        self.assertNotIn("\n", str(raised.exception))

    def test_a_git_that_is_not_installed_raises_git_error(self):
        with mock.patch.object(ci_tree.subprocess, "run", side_effect=FileNotFoundError()):
            with self.assertRaisesRegex(ci_tree.GitError, "git is not installed"):
                ci_tree.git(self.root, "status")

    def test_a_git_that_cannot_be_started_raises_git_error(self):
        with mock.patch.object(ci_tree.subprocess, "run", side_effect=PermissionError(13, "Access is denied")):
            with self.assertRaisesRegex(ci_tree.GitError, "cannot be started: Access is denied"):
                ci_tree.git(self.root, "status")

    def test_head_is_the_full_id_of_the_commit(self):
        self.assertEqual(ci_tree.head(self.root), run_git(self.root, "rev-parse", "HEAD").strip())
        self.assertRegex(ci_tree.head(self.root), r"^[0-9a-f]{40,64}$")

    def test_commit_date_is_the_committer_date_in_iso_form(self):
        self.assertEqual(ci_tree.commit_date(self.root), DATE)


class Modified(unittest.TestCase):
    def setUp(self) -> None:
        self.root = repository(self, {"a.txt": "one\ntwo\nthree\n", "with space.txt": "x\n"})

    def test_a_clean_repository_has_no_modified_files(self):
        self.assertEqual(ci_tree.modified(self.root), [])

    def test_a_changed_file_and_a_path_with_a_space_are_listed_as_they_are(self):
        write(self.root, "a.txt", "changed\n")
        write(self.root, "with space.txt", "changed\n")
        self.assertEqual(ci_tree.modified(self.root), ["a.txt", "with space.txt"])

    def test_a_staged_new_file_is_listed(self):
        write(self.root, "new.txt", "new\n")
        run_git(self.root, "add", "new.txt")
        self.assertEqual(ci_tree.modified(self.root), ["new.txt"])

    def test_a_renamed_file_is_one_entry_with_the_new_name(self):
        run_git(self.root, "mv", "a.txt", "b.txt")
        write(self.root, "with space.txt", "changed\n")
        self.assertEqual(sorted(ci_tree.modified(self.root)), ["b.txt", "with space.txt"])

    def test_an_untracked_file_is_not_modified(self):
        write(self.root, "new.txt", "new\n")
        self.assertEqual(ci_tree.modified(self.root), [])


class Untracked(unittest.TestCase):
    def test_only_new_files_inside_folders_of_the_commit_are_listed(self):
        root = repository(self, {".gitignore": IGNORE, "src/a.rs": "a\n"})
        write(root, "src/new.rs", "n\n")
        write(root, "src/deep/er/new.rs", "n\n")
        write(root, "src/build.log", "ignored\n")
        write(root, "notes.txt", "in the root\n")
        write(root, "mine/tool.py", "a new top-level folder\n")
        self.assertEqual(sorted(ci_tree.untracked(root)), ["src/deep/er/new.rs", "src/new.rs"])


class Origin(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.root = repository(cls, {"a.txt": "a\n"})
        run_git(cls.root, "remote", "add", "origin", "https://github.com/o/r")

    def origin_of(self, url: str):
        run_git(self.root, "remote", "set-url", "origin", url)
        return ci_tree.origin(self.root)

    def test_every_form_of_a_github_address_gives_owner_and_repository(self):
        forms = ("https://github.com/Own/Re.po", "git@github.com:Own/Re.po", "ssh://git@github.com/Own/Re.po",
                 "https://user@github.com/Own/Re.po", "https://user:secret@github.com/Own/Re.po",
                 "https://GitHub.COM/Own/Re.po")
        for form in forms:
            for end in ("", ".git", "/", ".git/"):
                with self.subTest(url=form + end):
                    self.assertEqual(self.origin_of(form + end), ("Own", "Re.po"))

    def test_another_host_gives_none(self):
        for url in ("https://gitlab.com/o/r.git", "https://github.com.example.org/o/r",
                    "git@notgithub.com:o/r.git", "https://github.com/o/r/extra"):
            with self.subTest(url=url):
                self.assertIsNone(self.origin_of(url))

    def test_no_remote_gives_none(self):
        self.assertIsNone(ci_tree.origin(repository(self, {"a.txt": "a\n"})))


class StaleLineEndings(unittest.TestCase):
    def test_a_file_with_crlf_that_git_calls_clean_is_stale(self):
        root = repository(self, {
            ".gitattributes": "* text=auto eol=lf\nraw/** -text !eol\n",
            "src/stale name.txt": "a\n", "src/good.txt": "a\n", "raw/kept.txt": "a\n",
        })
        write(root, "src/stale name.txt", b"a\r\n")
        write(root, "raw/kept.txt", b"a\r\n")
        run_git(root, "add", "src/stale name.txt")
        self.assertNotIn("src", run_git(root, "status", "--porcelain"))
        self.assertEqual(ci_tree.stale_line_endings(root), ["src/stale name.txt"])


class LeftoverPictures(unittest.TestCase):
    def test_the_three_kinds_of_left_pictures_are_listed_sorted(self):
        root = folder(self)
        for name in ("b.new.png", "c.old.png", "a.diff.png", "ordinary.png"):
            write(root, "ui/tests/snapshots/" + name, b"")
        self.assertEqual(ci_tree.leftover_pictures(root), [
            "ui/tests/snapshots/a.diff.png", "ui/tests/snapshots/b.new.png", "ui/tests/snapshots/c.old.png",
        ])

    def test_an_absent_folder_gives_no_pictures(self):
        self.assertEqual(ci_tree.leftover_pictures(folder(self)), [])


class FixtureSums(unittest.TestCase):
    def setUp(self) -> None:
        self.root = folder(self)
        for name in ("one.json", "two.bundle"):
            write(self.root, "fixtures/real/" + name, name)

    def sums(self, *lines: str) -> list[str]:
        write(self.root, "fixtures/real/SHA256SUMS", "".join(line + "\n" for line in lines))
        return ci_tree.fixture_sums(self.root)

    def line(self, name: str, middle: str = " *") -> str:
        return hashlib.sha256(name.encode()).hexdigest() + middle + name

    def test_matching_files_give_nothing_in_both_line_forms(self):
        self.assertEqual(self.sums(self.line("one.json"), "", self.line("two.bundle", "  ")), [])

    def test_a_different_and_a_missing_file_are_named(self):
        other = self.line("one.json").replace("one.json", "two.bundle")
        self.assertEqual(self.sums(other, self.line("gone.json")), ["two.bundle (differs)", "gone.json (missing)"])

    def test_an_unreadable_line_is_reported(self):
        self.assertEqual(self.sums(self.line("one.json"), "not a sum"), ["not a sum (unreadable line)"])

    def test_an_empty_list_never_passes(self):
        self.assertEqual(self.sums("", "  "), ["fixtures/real/SHA256SUMS (empty)"])

    def test_no_list_at_all_is_reported(self):
        self.assertEqual(ci_tree.fixture_sums(self.root), ["fixtures/real/SHA256SUMS (missing)"])


class FixturesChanged(unittest.TestCase):
    def test_changed_and_new_files_under_fixtures_are_listed_one_by_one(self):
        root = repository(self, {"fixtures/a.json": "a\n", "src/a.rs": "a\n"})
        run_git(root, "config", "status.showUntrackedFiles", "no")
        write(root, "fixtures/a.json", "changed\n")
        write(root, "fixtures/new/one.json", "1\n")
        write(root, "fixtures/new/two.json", "2\n")
        write(root, "src/a.rs", "changed\n")
        self.assertEqual(sorted(ci_tree.fixtures_changed(root)),
                         ["fixtures/a.json", "fixtures/new/one.json", "fixtures/new/two.json"])


class Remarks(unittest.TestCase):
    def setUp(self) -> None:
        self.root = repository(self, {
            ".gitattributes": "* text=auto eol=lf\n", ".gitignore": IGNORE,
            "src/a.txt": "a\n", "src/b.txt": "b\n", "ui/c.txt": "c\n",
        })

    def said(self, count: int) -> list[str]:
        remarks = ci_tree.remarks(self.root)
        self.assertEqual(len(remarks), count, remarks)
        self.assertTrue(all(remark.isascii() for remark in remarks), remarks)
        return remarks

    def make_stale(self) -> None:
        write(self.root, "src/a.txt", b"a\r\n")
        run_git(self.root, "add", "src/a.txt")

    def test_a_clean_repository_has_nothing_to_remark(self):
        self.said(0)

    def test_a_changed_file_means_the_result_cannot_be_recorded(self):
        write(self.root, "src/b.txt", "changed\n")
        [remark] = self.said(1)
        self.assertIn("1 tracked file differs", remark)
        self.assertIn("cannot be recorded", remark)

    def test_stale_line_endings_in_a_clean_checkout_advise_to_write_the_files_again(self):
        self.make_stale()
        [remark] = self.said(1)
        self.assertIn("1 file has Windows line endings", remark)
        self.assertIn("src/a.txt", remark)
        self.assertIn("Run `git rm --cached -r -q .` and then `git reset --hard -q`", remark)
        self.assertNotIn("discard", remark)

    def test_stale_line_endings_with_changed_files_warn_that_changes_are_discarded(self):
        self.make_stale()
        write(self.root, "src/b.txt", "changed\n")
        remark = self.said(2)[1]
        self.assertIn("Commit or put away the 1 changed file first", remark)
        self.assertIn("discard every change that is not committed", remark)

    def test_an_untracked_file_means_the_result_cannot_be_recorded(self):
        write(self.root, "src/n\u00e9w.txt", "n\n")
        [remark] = self.said(1)
        self.assertIn("1 file is not tracked", remark)
        self.assertIn("cannot be recorded", remark)

    def test_left_pictures_are_counted_and_three_are_named(self):
        for name in "abcd":
            write(self.root, f"ui/tests/snapshots/{name}.new.png", b"")
        [remark] = self.said(1)
        self.assertIn("4 pictures are left", remark)
        self.assertIn("c.new.png and 1 more", remark)

    def test_a_folder_that_is_no_repository_gives_one_remark(self):
        self.root = folder(self)
        with mock.patch.dict(os.environ, GIT_CEILING_DIRECTORIES=self.root.parent.as_posix()):
            [remark] = self.said(1)
        self.assertIn("git could not be asked", remark)

    def test_the_folder_of_the_checkout_is_not_named_when_git_fails(self):
        error = ci_tree.GitError(f"fatal: bad {self.root.as_posix()}/x and {self.root}")
        with mock.patch.object(ci_tree, "git", side_effect=error):
            [remark] = self.said(1)
        self.assertIn("<checkout>/x", remark)
        self.assertNotIn(self.root.name, remark)


if __name__ == "__main__":
    unittest.main()
