"""Tests for tools/ci_run.py: totals, settings, processes, the build lock and signals.

Nothing here touches the lock folder or the settings file of this computer: every folder is a
temporary one, and environments and user settings are passed in.

Run:  py -3 -m unittest tools/test_ci_run.py
"""

from __future__ import annotations

import json
import os
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ci_run  # noqa: E402

NOW = datetime(2026, 3, 4, 5, 6, 7, tzinfo=timezone.utc)
HEAD = "0123456789abcdef"
DEAD = 4242
LIVE = 4343


class TempTest(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.tmp = Path(folder.name)


class TotalsTests(unittest.TestCase):
    def test_totals_read_as_a_sentence(self):
        self.assertEqual(str(ci_run.Totals(1285, 0, 22)), "1285 passed, 0 failed, 22 ignored")

    def test_the_lines_of_all_cargo_test_binaries_are_summed(self):
        text = (
            "running 3 tests\n"
            "test result: ok. 491 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 21.40s\n"
            "test result: FAILED. 10 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n"
        )
        self.assertEqual(ci_run.test_totals(text), ci_run.Totals(501, 1, 3))

    def test_no_cargo_result_line_gives_no_totals(self):
        self.assertIsNone(ci_run.test_totals("error: could not compile\n"))

    def unittest_text(self, ran: int, end: str) -> str:
        return f"....\n{'-' * 70}\nRan {ran} tests in 11.4s\n\n{end}\n"

    def test_unittest_summaries_are_read(self):
        cases = [
            ("OK", ci_run.Totals(10, 0, 0)),
            ("OK (skipped=2)", ci_run.Totals(8, 0, 2)),
            ("FAILED (errors=1)", ci_run.Totals(9, 1, 0)),
            ("FAILED (failures=1, errors=2, skipped=3)", ci_run.Totals(4, 3, 3)),
            ("OK (expected failures=2)", ci_run.Totals(10, 0, 0)),
            ("FAILED (unexpected successes=1, expected failures=2)", ci_run.Totals(9, 1, 0)),
        ]
        for end, expected in cases:
            with self.subTest(end=end):
                self.assertEqual(ci_run.unittest_totals(self.unittest_text(10, end)), expected)

    def test_a_run_without_its_closing_line_has_no_totals(self):
        self.assertIsNone(ci_run.unittest_totals("Ran 10 tests in 1.0s\n\n"))
        self.assertIsNone(ci_run.unittest_totals("OK\n"))

    def test_tail_gives_the_lines_that_say_why(self):
        text = "noise\nerror[E0308]: mismatched  \nmore noise\ntest a ... FAILED\nthread 'x' panicked at y\n"
        self.assertEqual(
            ci_run.tail(text),
            ["error[E0308]: mismatched", "test a ... FAILED", "thread 'x' panicked at y"],
        )

    def test_tail_keeps_the_first_telling_lines_up_to_the_limit(self):
        text = "".join(f"error {n}\n" for n in range(5))
        self.assertEqual(ci_run.tail(text, 2), ["error 0", "error 1"])

    def test_tail_without_a_telling_line_gives_the_last_lines(self):
        self.assertEqual(ci_run.tail("a\nb\n\nc\n\n", 2), ["b", "c"])
        self.assertEqual(ci_run.tail("a\n", 0), [])


class SettingsTests(TempTest):
    def settings(self, environ=None, user=None, **arguments):
        arguments.setdefault("head", HEAD)
        arguments.setdefault("now", NOW)
        return ci_run.settings(self.tmp / "checkout", environ=environ or {}, user=user or {}, **arguments)

    def test_the_defaults_leave_the_choice_to_cargo(self):
        st = self.settings()
        self.assertEqual((st.jobs, st.target_dir, st.lock, st.lock_wait), (None, None, True, 1800))
        self.assertEqual(st.out, self.tmp / "checkout" / "target" / "ci" / "20260304T050607Z-0123456")

    def test_jobs_come_from_argument_then_environment_then_user_file(self):
        environ, user = {"PULSE_CI_JOBS": "3"}, {"jobs": 2}
        self.assertEqual(self.settings(environ, user, jobs=4).jobs, 4)
        self.assertEqual(self.settings(environ, user).jobs, 3)
        self.assertEqual(self.settings({"PULSE_CI_JOBS": ""}, user).jobs, 2)

    def test_lock_wait_comes_from_argument_then_environment_then_user_file(self):
        environ, user = {"PULSE_CI_LOCK_WAIT": "30"}, {"lock_wait": 20}
        self.assertEqual(self.settings(environ, user, lock_wait=0).lock_wait, 0)
        self.assertEqual(self.settings(environ, user).lock_wait, 30)
        self.assertEqual(self.settings({"PULSE_CI_LOCK_WAIT": ""}, user).lock_wait, 20)

    def test_the_target_folder_comes_from_argument_then_environment_then_user_file(self):
        environ = {"CARGO_TARGET_DIR": str(self.tmp / "env")}
        user = {"target_dir": str(self.tmp / "user")}
        self.assertEqual(self.settings(environ, user, target_dir=self.tmp / "arg").target_dir, self.tmp / "arg")
        self.assertEqual(self.settings(environ, user).target_dir, self.tmp / "env")
        self.assertEqual(self.settings({"CARGO_TARGET_DIR": ""}, user).target_dir, self.tmp / "user")

    def test_a_relative_target_folder_becomes_absolute(self):
        self.assertEqual(self.settings(target_dir="built").target_dir, Path.cwd() / "built")

    def test_checkout_is_replaced_only_in_the_value_of_the_user_file(self):
        template = str(self.tmp / "{checkout}")
        self.assertEqual(self.settings(user={"target_dir": template}).target_dir, self.tmp / "checkout")
        self.assertEqual(self.settings(target_dir=template).target_dir, Path(template))
        self.assertEqual(self.settings({"CARGO_TARGET_DIR": template}).target_dir, Path(template))

    def test_the_out_folder_is_the_argument_or_lies_in_the_target_folder(self):
        self.assertEqual(self.settings(out=self.tmp / "logs").out, self.tmp / "logs")
        st = self.settings(target_dir=self.tmp / "t")
        self.assertEqual(st.out, self.tmp / "t" / "ci" / "20260304T050607Z-0123456")

    def test_the_stamp_of_the_out_folder_is_in_utc(self):
        local = NOW.astimezone(timezone(timedelta(hours=2)))
        self.assertEqual(self.settings(now=local).out.name, "20260304T050607Z-0123456")

    def test_wrong_numbers_are_refused(self):
        for name in ("PULSE_CI_JOBS", "PULSE_CI_LOCK_WAIT"):
            with self.subTest(name=name), self.assertRaisesRegex(ValueError, name):
                self.settings({name: "many"})
        with self.assertRaises(ValueError):
            self.settings(jobs=0)
        for arguments in ({"lock_wait": -1}, {"environ": {"PULSE_CI_LOCK_WAIT": "-1"}}, {"user": {"lock_wait": -1}}):
            with self.subTest(arguments=arguments), self.assertRaisesRegex(ValueError, "0 or more"):
                self.settings(**arguments)

    def test_without_given_user_settings_the_file_of_the_environment_is_read(self):
        environ = {"APPDATA": str(self.tmp), "XDG_CONFIG_HOME": str(self.tmp)}
        (self.tmp / "pulse").mkdir()
        (self.tmp / "pulse" / "ci.json").write_text('{"jobs": 7}', encoding="utf-8")
        self.assertEqual(ci_run.settings(self.tmp, environ=environ).jobs, 7)


class UserFileTests(TempTest):
    def write(self, text: str) -> Path:
        path = self.tmp / "private-folder" / "pulse" / "ci.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        return path

    def test_an_absent_file_gives_no_settings(self):
        self.assertEqual(ci_run.read_user_file(self.tmp / "pulse" / "ci.json"), {})

    def test_a_good_file_is_read_with_or_without_a_byte_order_mark(self):
        text = '{"jobs": 2, "target_dir": "x", "lock_wait": 5}'
        for mark in ("", "\ufeff"):
            with self.subTest(mark=mark):
                self.assertEqual(ci_run.read_user_file(self.write(mark + text)), json.loads(text))

    def test_a_bad_file_is_refused_and_named_without_the_folders_above(self):
        cases = {
            "{": "not a JSON object",
            "[1]": "not a JSON object",
            '{"job": 2}': '"job"',
            '{"jobs": "2"}': '"jobs"',
            '{"jobs": true}': '"jobs"',
            '{"target_dir": 1}': '"target_dir"',
            '{"lock_wait": 1.5}': '"lock_wait"',
        }
        for text, part in cases.items():
            with self.subTest(text=text):
                with self.assertRaises(ValueError) as caught:
                    ci_run.read_user_file(self.write(text))
                message = str(caught.exception)
                self.assertIn("pulse/ci.json", message)
                self.assertIn(part, message)
                self.assertNotIn("private-folder", message)

    def test_a_file_that_cannot_be_read_is_refused_without_its_full_path(self):
        path = self.tmp / "private-folder" / "pulse" / "ci.json"
        path.mkdir(parents=True)
        with self.assertRaises(ValueError) as caught:
            ci_run.read_user_file(path)
        self.assertIn("pulse/ci.json", str(caught.exception))
        self.assertNotIn("private-folder", str(caught.exception))


class PlaceTests(unittest.TestCase):
    def on(self, name: str):
        return mock.patch.object(ci_run, "system", return_value=name)

    def test_the_user_file_on_windows_is_under_appdata(self):
        with self.on("Windows"):
            self.assertEqual(ci_run.user_file({"APPDATA": "roaming"}), Path("roaming", "pulse", "ci.json"))

    def test_the_user_file_elsewhere_is_under_the_config_folder(self):
        with self.on("Linux"):
            self.assertEqual(ci_run.user_file({"XDG_CONFIG_HOME": "conf"}), Path("conf", "pulse", "ci.json"))
            self.assertEqual(ci_run.user_file({}), Path.home() / ".config" / "pulse" / "ci.json")

    def test_the_lock_folder_on_windows_is_in_the_local_temp_folder(self):
        with self.on("Windows"):
            self.assertEqual(ci_run.lock_dir({"LOCALAPPDATA": "local"}), Path("local", "Temp", "pulse-build.lock"))
            self.assertEqual(ci_run.lock_dir({}), Path(tempfile.gettempdir()) / "pulse-build.lock")

    def test_the_lock_folder_elsewhere_is_in_tmp(self):
        with self.on("Linux"):
            self.assertEqual(ci_run.lock_dir({"LOCALAPPDATA": "local"}), Path("/tmp/pulse-build.lock"))


class CargoEnvTests(TempTest):
    def env(self, environ: dict, **arguments) -> dict:
        st = ci_run.settings(self.tmp, environ={}, user={}, **arguments)
        given = dict(environ)
        result = ci_run.cargo_env(st, environ)
        self.assertEqual(environ, given, "the mapping that was given must stay as it was")
        return result

    def test_only_colors_are_set_when_nothing_is_asked(self):
        self.assertEqual(self.env({"A": "1"}), {"A": "1", "CARGO_TERM_COLOR": "never"})

    def test_target_folder_and_jobs_are_set_when_asked(self):
        env = self.env({}, target_dir=self.tmp / "t", jobs=3)
        self.assertEqual(env["CARGO_TARGET_DIR"], str(self.tmp / "t"))
        self.assertEqual(env["CARGO_BUILD_JOBS"], "3")

    def test_pictures_are_never_redrawn(self):
        self.assertNotIn("UPDATE_SNAPSHOTS", self.env({"UPDATE_SNAPSHOTS": "1"}))

    def test_an_empty_target_folder_is_not_passed_on(self):
        self.assertNotIn("CARGO_TARGET_DIR", self.env({"CARGO_TARGET_DIR": ""}))


class ProcessTest(TempTest):
    def setUp(self) -> None:
        super().setUp()
        self.log = self.tmp / "logs" / "a.log"

    def python(self, code: str) -> list:
        return [sys.executable, "-c", code]

    def run_it(self, argv, **arguments):
        return ci_run.run(argv, cwd=self.tmp, env=dict(os.environ), log=self.log, **arguments)

    def step(self, argv, **arguments):
        return ci_run.step("s", argv, cwd=self.tmp, env=dict(os.environ), log=self.log, **arguments)

    def text(self) -> str:
        return self.log.read_text(encoding="utf-8", errors="replace")


class RunTests(ProcessTest):
    def test_the_log_holds_the_command_and_both_streams(self):
        code, seconds = self.run_it(self.python("import sys; print('out'); print('err', file=sys.stderr); sys.exit(3)"))
        self.assertEqual(code, 3)
        self.assertGreaterEqual(seconds, 0)
        lines = self.text().splitlines()
        self.assertTrue(lines[0].startswith("$ "))
        self.assertIn('-c "import sys;', lines[0])
        self.assertIn("out", lines[1:])
        self.assertIn("err", lines[1:])

    def test_the_program_gets_no_input(self):
        self.run_it(self.python("import sys; print(repr(sys.stdin.read()))"))
        self.assertIn("''", self.text().splitlines()[1:])

    def test_a_second_run_appends(self):
        self.run_it(self.python("print('one')"))
        self.run_it(self.python("print('two')"))
        self.assertEqual([line for line in self.text().splitlines() if line in ("one", "two")], ["one", "two"])

    def test_a_program_that_does_not_exist_gives_127_and_one_line(self):
        code, _ = self.run_it([str(self.tmp / "private-folder" / "no-such-program")])
        self.assertEqual(code, 127)
        lines = self.text().splitlines()
        self.assertEqual(len(lines), 2)
        self.assertTrue(lines[1].startswith("cannot start no-such-program: "))
        self.assertNotIn("private-folder", lines[1])

    def test_the_time_limit_stops_the_program_and_what_it_started(self):
        pids = self.tmp / "pids"
        code = (
            "import os, subprocess, sys, time\n"
            "child = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(30)'])\n"
            f"open({str(pids)!r}, 'w').write(f'{{os.getpid()}} {{child.pid}}')\n"
            "time.sleep(30)\n"
        )
        started = time.monotonic()
        result, _ = self.run_it(self.python(code), timeout=1.5)
        self.assertEqual(result, 124)
        self.assertLess(time.monotonic() - started, 10)
        for pid in map(int, pids.read_text().split()):
            # The system needs a moment to end a process that was not waited for here.
            for _ in range(100):
                if not ci_run.pid_alive(pid) or self.is_zombie(pid):
                    break
                time.sleep(0.05)
            else:
                self.fail(f"process {pid} still runs")

    @staticmethod
    def is_zombie(pid: int) -> bool:
        """An ended grandchild can stay listed on Linux until something collects it."""
        try:
            return Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0] == "Z"
        except OSError:
            return False


class StepTests(ProcessTest):
    def test_exit_code_zero_passes(self):
        outcome = self.step(self.python("pass"))
        self.assertEqual((outcome.name, outcome.state, outcome.note, outcome.log), ("s", "passed", "", self.log))
        self.assertIsNone(outcome.tests)

    def test_another_exit_code_fails_and_is_named(self):
        outcome = self.step(self.python("raise SystemExit(5)"))
        self.assertEqual((outcome.state, outcome.note), ("failed", "exit code 5"))

    def test_a_program_that_cannot_start_is_named_without_its_folder(self):
        outcome = self.step([str(self.tmp / "private-folder" / "no-such-program")])
        self.assertEqual((outcome.state, outcome.note), ("failed", "cannot start no-such-program"))

    def test_a_step_over_its_time_limit_says_so(self):
        outcome = self.step(self.python("import time; time.sleep(30)"), timeout=0.6)
        self.assertEqual((outcome.state, outcome.note), ("failed", "stopped after 0.01 minutes"))

    def test_a_program_that_itself_exits_with_124_is_not_called_stopped(self):
        outcome = self.step(self.python("raise SystemExit(124)"), timeout=60)
        self.assertEqual(outcome.note, "exit code 124")

    def test_totals_count_only_what_this_call_added(self):
        self.log.parent.mkdir(parents=True)
        self.log.write_text("test result: ok. 100 passed; 0 failed; 0 ignored;\n", encoding="utf-8")
        outcome = self.step(
            self.python("print('test result: ok. 2 passed; 0 failed; 1 ignored;')"), totals=ci_run.test_totals
        )
        self.assertEqual(outcome.tests, ci_run.Totals(2, 0, 1))
        self.assertEqual(outcome.state, "passed")

    def test_failed_tests_fail_the_step_even_with_exit_code_zero(self):
        outcome = self.step(
            self.python("print('test result: FAILED. 1 passed; 2 failed; 0 ignored;')"), totals=ci_run.test_totals
        )
        self.assertEqual((outcome.state, outcome.note), ("failed", "2 tests failed"))


class LockTests(TempTest):
    def setUp(self) -> None:
        super().setUp()
        self.path = self.tmp / "pulse-build.lock"
        self.guard = self.tmp / "pulse-build.lock.takeover"
        self.now = 0.0
        self.said: list[str] = []

    def sleep(self, seconds: float) -> None:
        self.now += seconds

    def lock(self, wait: float = 10) -> ci_run.BuildLock:
        return ci_run.BuildLock(
            self.path,
            wait,
            say=self.said.append,
            sleep=self.sleep,
            clock=lambda: self.now,
            alive=lambda pid: pid != DEAD,
            pid=1111,
        )

    def held_by(self, pid: int) -> None:
        self.path.mkdir()
        (self.path / "owner.json").write_text(json.dumps({"pid": pid, "since": "x"}), encoding="utf-8")

    def owner(self) -> int:
        return json.loads((self.path / "owner.json").read_text(encoding="utf-8"))["pid"]

    def test_a_free_lock_is_taken_and_given_back(self):
        with self.lock():
            self.assertEqual(self.owner(), 1111)
        self.assertFalse(self.path.exists())
        self.assertEqual(self.said, [])

    def test_the_lock_is_given_back_when_the_build_raises(self):
        with self.assertRaises(RuntimeError), self.lock():
            raise RuntimeError("build")
        self.assertFalse(self.path.exists())

    def test_a_lock_of_a_live_process_is_waited_for_and_then_given_up(self):
        self.held_by(LIVE)
        with self.assertRaises(ci_run.LockTimeout) as caught, self.lock():
            self.fail("the lock is not free")
        self.assertIn(str(self.path), str(caught.exception))
        self.assertEqual(len(self.said), 1)
        self.assertIn(str(LIVE), self.said[0])
        self.assertGreaterEqual(self.now, 10)
        self.assertEqual(self.owner(), LIVE)

    def test_a_lock_that_becomes_free_is_taken(self):
        self.held_by(LIVE)

        def release(seconds: float) -> None:
            (self.path / "owner.json").unlink()
            self.path.rmdir()

        self.sleep = release
        with self.lock():
            self.assertEqual(self.owner(), 1111)

    def test_a_lock_left_by_a_dead_process_is_taken_over(self):
        self.held_by(DEAD)
        with self.lock():
            self.assertEqual(self.owner(), 1111)
        self.assertEqual(self.now, 0)
        self.assertFalse(self.path.exists())
        self.assertFalse(self.guard.exists())

    def test_a_folder_without_an_owner_is_never_removed(self):
        self.path.mkdir()
        with self.assertRaises(ci_run.LockTimeout), self.lock():
            self.fail("the lock is not free")
        self.assertTrue(self.path.is_dir())
        self.assertEqual(len(self.said), 1)

    def test_leaving_keeps_a_lock_that_names_another_process(self):
        with self.lock():
            (self.path / "owner.json").write_text(json.dumps({"pid": LIVE}), encoding="utf-8")
        self.assertEqual(self.owner(), LIVE)

    def test_a_fresh_takeover_guard_keeps_the_lock_from_being_removed(self):
        self.held_by(DEAD)
        self.guard.mkdir()
        with self.assertRaises(ci_run.LockTimeout), self.lock():
            self.fail("somebody else is taking over")
        self.assertEqual(self.owner(), DEAD)
        self.assertTrue(self.guard.is_dir())

    def test_an_old_takeover_guard_is_cleared(self):
        self.held_by(DEAD)
        self.guard.mkdir()
        old = time.time() - 120
        os.utime(self.guard, (old, old))
        with self.lock():
            self.assertEqual(self.owner(), 1111)
        self.assertFalse(self.guard.exists())


class PidTests(unittest.TestCase):
    def test_this_process_is_alive(self):
        self.assertTrue(ci_run.pid_alive(os.getpid()))

    def test_a_child_that_has_ended_is_not_alive(self):
        child = subprocess.Popen([sys.executable, "-c", "pass"])
        child.wait()
        self.assertFalse(ci_run.pid_alive(child.pid))

    def test_numbers_that_no_process_has_are_not_alive(self):
        self.assertFalse(ci_run.pid_alive(0))
        self.assertFalse(ci_run.pid_alive(-1))


class SignalTests(unittest.TestCase):
    def setUp(self) -> None:
        names = ("SIGTERM", "SIGHUP", "SIGBREAK")
        self.numbers = [getattr(signal, name) for name in names if hasattr(signal, name)]
        for number in self.numbers:
            before = signal.getsignal(number)
            if before is not None:
                self.addCleanup(signal.signal, number, before)
            signal.signal(number, signal.SIG_DFL)

    def test_default_handlers_become_an_interrupt(self):
        ci_run.interrupt_on_signals()
        for number in self.numbers:
            handler = signal.getsignal(number)
            self.assertTrue(callable(handler))
            with self.assertRaises(KeyboardInterrupt):
                handler(number, None)

    def test_a_handler_of_somebody_else_stays(self):
        number = signal.SIGTERM
        signal.signal(number, signal.SIG_IGN)
        ci_run.interrupt_on_signals()
        self.assertEqual(signal.getsignal(number), signal.SIG_IGN)

    def test_another_thread_changes_nothing(self):
        thread = threading.Thread(target=ci_run.interrupt_on_signals)
        thread.start()
        thread.join()
        for number in self.numbers:
            self.assertEqual(signal.getsignal(number), signal.SIG_DFL)


if __name__ == "__main__":
    unittest.main()
