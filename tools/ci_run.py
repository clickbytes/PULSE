"""The ground the local checks stand on: settings, processes, the build lock and test totals.

`tools/ci.py` and its other modules use this file to decide where a run builds and writes its
logs, to run one program at a time with all of its output kept in a log, to keep two builds of
one computer apart, and to read from a log how many tests passed. It knows nothing about the
steps of a check, and imports none of the other `ci_*` modules.

Standard library only. Nothing is read from the environment or the clock at import time.
"""

from __future__ import annotations

import ctypes
import json
import os
import platform
import re
import signal
import subprocess
import sys
import tempfile
import threading
import time
from collections.abc import Callable, Mapping
from dataclasses import dataclass, field
from datetime import datetime, timezone
from pathlib import Path

ROOT: Path = Path(__file__).resolve().parents[1]

_USER_KEYS = {"jobs": int, "target_dir": str, "lock_wait": int}
_DEFAULT_LOCK_WAIT = 1800
_LOCK_POLL = 3
_EXIT_TIMEOUT = 124
_EXIT_CANNOT_START = 127


def system() -> str:
    """Name the operating system as people write it, because the name ends up in reports."""
    name = platform.system()
    return "macOS" if name == "Darwin" else name


@dataclass(frozen=True)
class Totals:
    passed: int
    failed: int
    ignored: int

    def __str__(self) -> str:
        return f"{self.passed} passed, {self.failed} failed, {self.ignored} ignored"


@dataclass
class Outcome:
    name: str
    state: str  # "passed" | "failed" | "skipped"
    seconds: float = 0.0
    note: str = ""  # one line: why it was skipped, what failed, or a count
    log: Path | None = None
    tests: Totals | None = None
    remarks: list[str] = field(default_factory=list)  # for the person; they do not fail the step


@dataclass(frozen=True)
class Settings:
    root: Path
    jobs: int | None  # None: cargo decides
    target_dir: Path | None  # None: cargo decides (<root>/target)
    out: Path  # the folder of this run's logs
    lock: bool
    lock_wait: int  # seconds


def user_file(environ: Mapping[str, str] = os.environ) -> Path:
    """Where the settings of one person live: outside the checkout, so they are never committed."""
    if system() == "Windows":
        base = environ.get("APPDATA")
        folder = Path(base) if base else Path.home() / "AppData" / "Roaming"
    else:
        base = environ.get("XDG_CONFIG_HOME")
        folder = Path(base) if base else Path.home() / ".config"
    return folder / "pulse" / "ci.json"


def read_user_file(path: Path) -> dict:
    """Read the settings file strictly, so that a misspelled key is reported and not ignored.

    The messages name the file by its last two parts only, because the full path holds the name
    of a user and the message may be pasted somewhere public.
    """
    path = Path(path)
    short = "/".join(path.parts[-2:])
    try:
        # "utf-8-sig" also accepts the byte order mark that some Windows editors write.
        text = path.read_text(encoding="utf-8-sig", errors="replace")
    except (FileNotFoundError, NotADirectoryError):
        return {}
    except OSError as exc:
        raise ValueError(f"{short} cannot be read: {exc.strerror or type(exc).__name__}.") from None
    try:
        data = json.loads(text)
    except json.JSONDecodeError as exc:
        raise ValueError(f"{short} is not a JSON object: {exc.msg} in line {exc.lineno}.") from None
    if not isinstance(data, dict):
        raise ValueError(f"{short} is not a JSON object.")
    for key, value in data.items():
        kind = _USER_KEYS.get(key)
        if kind is None:
            raise ValueError(f'{short} has the unknown key "{key}"; the keys are {", ".join(_USER_KEYS)}.')
        # A boolean is an int to Python, but not to a person who writes a settings file.
        if not isinstance(value, kind) or isinstance(value, bool):
            expected = "a whole number" if kind is int else "a string"
            raise ValueError(f'{short}: the key "{key}" must be {expected}.')
    return data


def _env_number(environ: Mapping[str, str], name: str) -> int | None:
    text = environ.get(name, "")
    if not text:
        return None
    try:
        return int(text)
    except ValueError:
        raise ValueError(f"The environment variable {name} must be a whole number, not {text!r}.") from None


def _absolute(value: str | os.PathLike[str]) -> Path:
    # Links are not resolved: the person keeps seeing the path that they wrote.
    path = Path(value).expanduser()
    return path if path.is_absolute() else Path.cwd() / path


def settings(
    root: Path,
    *,
    jobs: int | None = None,
    target_dir: str | os.PathLike[str] | None = None,
    out: str | os.PathLike[str] | None = None,
    lock: bool = True,
    lock_wait: int | None = None,
    environ: Mapping[str, str] = os.environ,
    user: dict | None = None,
    head: str = "",
    now: datetime | None = None,
) -> Settings:
    """Decide each value on its own: the argument, else the environment, else the user file, else the default.

    The narrowest wish wins, so that one run can differ without anybody editing a file.
    """
    root = Path(root)
    if user is None:
        user = read_user_file(user_file(environ))

    if jobs is None:
        jobs = _env_number(environ, "PULSE_CI_JOBS")
    if jobs is None:
        jobs = user.get("jobs")
    if jobs is not None and jobs < 1:
        raise ValueError(f"The number of jobs must be at least 1, not {jobs}.")

    if lock_wait is None:
        lock_wait = _env_number(environ, "PULSE_CI_LOCK_WAIT")
    if lock_wait is None:
        lock_wait = user.get("lock_wait")
    if lock_wait is None:
        lock_wait = _DEFAULT_LOCK_WAIT
    if lock_wait < 0:
        raise ValueError(f"The lock wait must be 0 or more seconds, not {lock_wait}.")

    target: Path | None = None
    if target_dir:
        target = _absolute(target_dir)
    elif environ.get("CARGO_TARGET_DIR"):
        target = _absolute(environ["CARGO_TARGET_DIR"])
    elif user.get("target_dir"):
        # One file serves several checkouts, which must not share a target folder by accident.
        target = _absolute(user["target_dir"].replace("{checkout}", root.name))

    if out:
        folder = _absolute(out)
    else:
        moment = now if now is not None else datetime.now(timezone.utc)
        if moment.tzinfo is not None:
            moment = moment.astimezone(timezone.utc)
        base = target if target is not None else root / "target"
        folder = base / "ci" / f"{moment.strftime('%Y%m%dT%H%M%SZ')}-{head[:7]}"

    return Settings(root=root, jobs=jobs, target_dir=target, out=folder, lock=lock, lock_wait=lock_wait)


def cargo_env(st: Settings, environ: Mapping[str, str] = os.environ) -> dict[str, str]:
    """Build the environment of every step from a copy, so that the caller's own stays as it was.

    UPDATE_SNAPSHOTS is removed: with it the picture tests redraw the pictures and pass, and a
    check must compare them, never replace them. Colors are off because logs are read as text.
    """
    env = dict(environ)
    # Windows does not tell upper from lower case in these names.
    fold = str.upper if sys.platform == "win32" else str
    for key in [key for key in env if fold(key) == "UPDATE_SNAPSHOTS"]:
        del env[key]
    if st.target_dir:
        env["CARGO_TARGET_DIR"] = str(st.target_dir)
    elif env.get("CARGO_TARGET_DIR") == "":
        del env["CARGO_TARGET_DIR"]  # settings reads it as not set, but cargo refuses an empty folder
    if st.jobs:
        env["CARGO_BUILD_JOBS"] = str(st.jobs)
    env["CARGO_TERM_COLOR"] = "never"
    return env


def _interrupt(signum: int, frame: object) -> None:
    raise KeyboardInterrupt


def interrupt_on_signals() -> None:
    """Make the signals that would end Python without an exception act like Ctrl+C.

    A console that is closed or a `kill` must stop the build and release the lock, and only an
    exception does that. A signal that somebody already handles or ignores (nohup) is left alone.
    Python lets only the main thread set handlers, so other threads change nothing.
    """
    if threading.current_thread() is not threading.main_thread():
        return
    for name in ("SIGTERM", "SIGHUP", "SIGBREAK"):
        number = getattr(signal, name, None)
        if number is not None and signal.getsignal(number) == signal.SIG_DFL:
            signal.signal(number, _interrupt)


def _command_line(argv: list[str]) -> str:
    return " ".join(f'"{arg}"' if " " in arg or not arg else arg for arg in argv)


def _stop_tree(process: subprocess.Popen) -> None:
    """Stop a program and everything it started: cargo's compilers would otherwise keep running."""
    if sys.platform == "win32":
        try:
            subprocess.run(
                ["taskkill", "/PID", str(process.pid), "/T", "/F"],
                stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                check=False,
            )
        except OSError:
            pass
    else:
        try:
            # The group id is the process id (start_new_session), also after the leader is collected.
            os.killpg(process.pid, getattr(signal, "SIGKILL", 9))
        except OSError:
            pass
    try:
        process.kill()  # in case the tree could not be stopped as a whole
        process.wait(timeout=30)
    except (OSError, subprocess.TimeoutExpired):
        pass


def run(
    argv: list[str], *, cwd: Path, env: dict[str, str], log: Path, timeout: float | None = None
) -> tuple[int, float]:
    """Run one program with all of its output appended to a log, and return its exit code and seconds.

    The output goes straight to the file, so nothing is lost when this process is stopped. The
    program gets no input, so that a question cannot make a check wait for ever. It starts in its
    own process group so that it can be stopped together with everything it started.
    """
    log = Path(log)
    log.parent.mkdir(parents=True, exist_ok=True)
    started = time.monotonic()
    with open(log, "ab") as sink:
        sink.write(f"$ {_command_line(argv)}\n".encode("utf-8", "replace"))
        sink.flush()
        group: dict = (
            {"creationflags": getattr(subprocess, "CREATE_NEW_PROCESS_GROUP", 0)}
            if sys.platform == "win32"
            else {"start_new_session": True}
        )
        try:
            process = subprocess.Popen(
                argv,
                cwd=cwd,
                env=env,
                stdin=subprocess.DEVNULL,
                stdout=sink,
                stderr=subprocess.STDOUT,
                **group,
            )
        except OSError as exc:
            reason = f"cannot start {Path(argv[0]).name}: {exc.strerror or type(exc).__name__}\n"
            sink.write(reason.encode("utf-8", "replace"))
            return _EXIT_CANNOT_START, time.monotonic() - started
        try:
            # Short waits, because on Windows one endless wait does not let Ctrl+C through, and
            # the program, being in its own group, does not receive Ctrl+C itself.
            while True:
                slice_ = 0.2
                if timeout is not None:
                    left = timeout - (time.monotonic() - started)
                    if left <= 0 and process.poll() is None:
                        _stop_tree(process)
                        return _EXIT_TIMEOUT, time.monotonic() - started
                    slice_ = min(slice_, max(left, 0.0))
                try:
                    code = process.wait(timeout=slice_)
                    break
                except subprocess.TimeoutExpired:
                    continue
        except BaseException:
            _stop_tree(process)
            raise
    return code, time.monotonic() - started


def step(
    name: str,
    argv: list[str],
    *,
    cwd: Path,
    env: dict[str, str],
    log: Path,
    timeout: float | None = None,
    totals: Callable[[str], Totals | None] | None = None,
) -> Outcome:
    """Run one program as a step of a check and say how it went.

    Several commands may share one log, so only what this call added is counted. A failed test
    fails the step even when the program says that all is well.
    """
    log = Path(log)
    before = log.stat().st_size if log.exists() else 0
    code, seconds = run(argv, cwd=cwd, env=env, log=log, timeout=timeout)
    outcome = Outcome(name=name, state="passed", seconds=seconds, log=log)
    if code != 0:
        outcome.state = "failed"
        if code == _EXIT_CANNOT_START:
            outcome.note = f"cannot start {Path(argv[0]).name}"
        elif code == _EXIT_TIMEOUT and timeout is not None and seconds >= timeout:
            outcome.note = f"stopped after {timeout / 60:g} minutes"
        else:
            outcome.note = f"exit code {code}"
    if totals is not None:
        with open(log, "rb") as source:
            source.seek(before)
            added = source.read().decode("utf-8", "replace").replace("\r\n", "\n")
        outcome.tests = totals(added)
        if outcome.tests is not None and outcome.tests.failed > 0 and outcome.state == "passed":
            outcome.state = "failed"
            outcome.note = f"{outcome.tests.failed} tests failed"
    return outcome


_CARGO_RESULT = re.compile(r"^\s*test result: \S+ (\d+) passed; (\d+) failed; (\d+) ignored", re.MULTILINE)


def test_totals(text: str) -> Totals | None:
    """Add up the result lines of `cargo test`, which prints one for every test binary.

    None, and not zero, when there is no such line: nothing was counted.
    """
    found = _CARGO_RESULT.findall(text)
    if not found:
        return None
    passed, failed, ignored = (sum(int(line[i]) for line in found) for i in range(3))
    return Totals(passed=passed, failed=failed, ignored=ignored)


_UNITTEST_RAN = re.compile(r"^Ran (\d+) tests? in [\d.]+s\s*$", re.MULTILINE)
_UNITTEST_END = re.compile(r"^(?:OK|FAILED|NO TESTS RAN)(?: \(([^)\n]*)\))?[ \t\r]*$", re.MULTILINE)


def unittest_totals(text: str) -> Totals | None:
    """Read the summary of `python -m unittest`.

    The last summary counts, because a test may itself print the output of another run. A run
    without its closing line was cut off, so it has no totals.
    """
    runs = list(_UNITTEST_RAN.finditer(text))
    if not runs:
        return None
    end = _UNITTEST_END.search(text, runs[-1].end())
    if end is None:
        return None
    counts: dict[str, int] = {}
    for part in (end.group(1) or "").split(","):
        key, _, value = part.partition("=")
        if value.strip().isdigit():
            counts[key.strip()] = int(value)
    failed = counts.get("failures", 0) + counts.get("errors", 0) + counts.get("unexpected successes", 0)
    ignored = counts.get("skipped", 0)
    # Subtests can report more failures than there are tests.
    passed = max(int(runs[-1].group(1)) - failed - ignored, 0)
    return Totals(passed=passed, failed=failed, ignored=ignored)


_TAIL_STARTS = (
    "error",
    "FAILED",
    "failures:",
    "ERROR:",
    "FAIL:",
    "Traceback",
    "AssertionError",
    "---- ",
)
_TAIL_PARTS = (" ... FAILED", "panicked at")


def tail(text: str, limit: int = 30) -> list[str]:
    """Pick the lines of a failed log that say why, so that the console shows the cause.

    The first ones are taken, because later errors often only follow from the first. A log with
    no such line gives its last lines, where a program usually says why it gave up.
    """
    if limit <= 0:
        return []
    lines = [line.rstrip() for line in text.splitlines()]
    telling = [
        line for line in lines if line.startswith(_TAIL_STARTS) or any(part in line for part in _TAIL_PARTS)
    ]
    if telling:
        return telling[:limit]
    return [line for line in lines if line][-limit:]


def lock_dir(environ: Mapping[str, str] = os.environ) -> Path:
    """The folder that is the build lock of this computer.

    It is a fixed place outside every checkout, so that all checkouts and other build tools meet
    there: a computer should compile one large project at a time.
    """
    if system() == "Windows":
        local = environ.get("LOCALAPPDATA")
        if local:
            return Path(local) / "Temp" / "pulse-build.lock"
        return Path(tempfile.gettempdir()) / "pulse-build.lock"
    return Path("/tmp/pulse-build.lock")


class LockTimeout(Exception):
    """The build lock was not free in time."""


def pid_alive(pid: int) -> bool:
    """Say whether a process still runs. In doubt the answer is yes, so that no live lock is taken.

    `os.kill(pid, 0)` is not used on Windows, where it does not only ask.
    """
    if pid <= 0 or pid > 0xFFFFFFFF:
        return False
    if sys.platform == "win32":
        from ctypes import wintypes

        kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel32.OpenProcess.restype = wintypes.HANDLE
        kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        kernel32.GetExitCodeProcess.restype = wintypes.BOOL
        kernel32.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
        kernel32.CloseHandle.restype = wintypes.BOOL
        kernel32.CloseHandle.argtypes = [wintypes.HANDLE]

        handle = kernel32.OpenProcess(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
        if not handle:
            return ctypes.get_last_error() == 5  # access denied: it runs, as somebody else
        try:
            code = wintypes.DWORD()
            if not kernel32.GetExitCodeProcess(handle, ctypes.byref(code)):
                return True
            return code.value == 259  # STILL_ACTIVE
        finally:
            kernel32.CloseHandle(handle)
    try:
        os.kill(pid, 0)
    except PermissionError:
        return True
    except (OSError, OverflowError):
        return False
    return True


class BuildLock:
    """A lock that several checkouts and tools can share: whoever creates the folder holds it."""

    def __init__(
        self,
        path: Path,
        wait: float = _DEFAULT_LOCK_WAIT,
        *,
        say: Callable[[str], None] = print,
        sleep: Callable[[float], None] = time.sleep,
        clock: Callable[[], float] = time.monotonic,
        alive: Callable[[int], bool] = pid_alive,
        pid: int | None = None,
    ):
        self.path = Path(path)
        self.wait = wait
        self._say = say
        self._sleep = sleep
        self._clock = clock
        self._alive = alive
        self._pid = os.getpid() if pid is None else pid
        self._held = False

    def _owner(self) -> int | None:
        """The process number in owner.json, or None when the file does not tell."""
        try:
            data = json.loads((self.path / "owner.json").read_text(encoding="utf-8", errors="replace"))
        except (OSError, ValueError):
            return None
        pid = data.get("pid") if isinstance(data, dict) else None
        if isinstance(pid, int) and not isinstance(pid, bool) and pid > 0:
            return pid
        return None

    def _remove_dead(self) -> bool:
        """Remove the lock of a process that is gone. True when it is worth trying again at once.

        A second folder guards the takeover: two waiting runs can see the same dead owner, and
        one must not remove the fresh lock that the other has just taken.
        """
        guard = self.path.with_name(self.path.name + ".takeover")
        try:
            guard.mkdir()
        except FileExistsError:
            try:
                # Left by a run that died in that moment; it is gone for the next look.
                if time.time() - guard.stat().st_mtime > 60:
                    guard.rmdir()
            except OSError:
                pass
            return False
        except OSError:
            return False
        try:
            return self._remove_under_guard()
        finally:
            try:
                guard.rmdir()
            except OSError:
                pass

    def _remove_under_guard(self) -> bool:
        # Read again: another run may have taken the lock over since the first look.
        owner = self._owner()
        if owner is None or self._alive(owner):
            return False
        try:
            (self.path / "owner.json").unlink()
        except FileNotFoundError:
            pass
        except OSError:
            return False
        try:
            self.path.rmdir()
        except FileNotFoundError:
            pass
        except OSError:
            # Still there: not ours to remove, or not empty. Waiting is better than spinning.
            return not self.path.exists()
        return True

    def _take(self) -> None:
        self._held = True
        since = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        try:
            with open(self.path / "owner.json", "w", encoding="utf-8", newline="\n") as sink:
                sink.write(json.dumps({"pid": self._pid, "since": since}) + "\n")
        except BaseException:
            self._release()
            raise

    def __enter__(self) -> "BuildLock":
        """Take the lock, waiting for it for at most `wait` seconds.

        The lock of a process that no longer runs is taken over: a build that died, with the
        computer for example, must not block the next for ever. A folder without owner.json
        belongs to another tool, or to a run that is just writing the file, so it is left alone.
        """
        started = self._clock()
        told = False
        while True:
            try:
                self.path.mkdir()
            except FileExistsError:
                pass
            except PermissionError:
                # Windows answers like this while the folder is being removed by another run.
                if sys.platform != "win32":
                    raise
            else:
                self._take()
                return self
            owner = self._owner()
            if owner is not None and not self._alive(owner) and self._remove_dead():
                continue
            if self._clock() - started >= self.wait:
                raise LockTimeout(
                    f"The build lock was not free after {self.wait:g} seconds; "
                    f"if no build is running, remove the folder {self.path} and try again."
                )
            if not told:
                who = f"process {owner}" if owner is not None else "it does not say which process"
                self._say(f"Another build holds the lock ({who}); waiting.")
                told = True
            self._sleep(_LOCK_POLL)

    def _release(self) -> None:
        if not self._held:
            return
        self._held = False
        if self._owner() not in (None, self._pid):
            return
        # Windows refuses to remove a file while a waiting run reads it, so try a few times.
        for _ in range(5):
            try:
                (self.path / "owner.json").unlink(missing_ok=True)
                self.path.rmdir()
                return
            except FileNotFoundError:
                return
            except OSError:
                time.sleep(0.1)

    def __exit__(self, *exc) -> None:
        """Free the lock if this object took it. Never raises: the result of the build matters more."""
        self._release()
