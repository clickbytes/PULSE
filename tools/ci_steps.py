"""The steps of the local CI (tools/ci.py) and their order.

The table of steps mirrors `.github/workflows/ci.yml`: the hosted jobs do not
start, so a person runs the same checks here. A change of one needs a change of
the other.

A step is a function that takes a Context and returns a ci_run.Outcome. Every
step that runs or inspects something leaves <out>/<name>.log, so that a result
can be looked into afterwards.

Standard library only.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import time
from dataclasses import dataclass
from pathlib import Path
from typing import Callable

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ci_run  # noqa: E402
import ci_tree  # noqa: E402

LEVELS = ("quick", "full")
BOTH = ("quick", "full")
FULL = ("full",)

# The step functions and the table below both read this, so a limit is written once.
MINUTES = {
    "checkout": 5,
    "baseline": 5,
    "format": 10,
    "lint": 60,
    "tool-tests": 15,
    "oracles": 20,
    "fixture-sums": 5,
    "tests": 120,
    "window": 60,
    "linux-tests": 180,
}

SNAPSHOTS = "pulse-ui/snapshots"
ORACLES = ("tools/oracle_real.py", "tools/oracle_inbox.py", "tools/oracle_view.py")
LINUX_IMAGE = "rust:1-bookworm"
DOCKER_SILENT = "Docker does not answer"
# A computer without a GPU: the choice ci.yml makes for its runner, which has neither a GPU nor an
# OpenGL 2 driver, so the window draws with wgpu on DX12 through the software adapter.
SOFTWARE_WINDOW = {
    "PULSE_UI_FEATURES": "wgpu",
    "WGPU_BACKEND": "dx12",
    "WGPU_ADAPTER_NAME": "Microsoft Basic Render Driver",
}


@dataclass
class Context:
    root: Path
    settings: ci_run.Settings
    env: dict[str, str]
    pictures: bool
    system: str
    say: Callable[[str], None] = print


@dataclass(frozen=True)
class Step:
    name: str
    title: str
    levels: tuple[str, ...]
    run: Callable[[Context], ci_run.Outcome]
    builds: bool = False
    minutes: int = 30


def _log_path(ctx: Context, name: str) -> Path:
    return ctx.settings.out / f"{name}.log"


def _write_log(path: Path, lines: list[str], *, append: bool = False) -> None:
    """Write what a step found itself; a step that runs no program has no other log."""
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a" if append else "w", encoding="utf-8", newline="\n") as handle:
        handle.writelines(line + "\n" for line in lines)


def _command(
    ctx: Context,
    name: str,
    argv: list[str],
    *,
    env: dict[str, str] | None = None,
    totals: Callable[[str], ci_run.Totals | None] | None = None,
    timeout: float | None = None,
) -> ci_run.Outcome:
    return ci_run.step(
        name,
        argv,
        cwd=ctx.root,
        env=dict(ctx.env) if env is None else env,
        log=_log_path(ctx, name),
        timeout=MINUTES[name] * 60 if timeout is None else timeout,
        totals=totals,
    )


def _first_three(names: list[str]) -> str:
    text = ", ".join(names[:3])
    if len(names) > 3:
        text += f" and {len(names) - 3} more"
    return text


def _features(ctx: Context) -> list[str]:
    # A computer without a GPU cannot draw the pictures, so the feature is left out there.
    return ["--features", SNAPSHOTS] if ctx.pictures else []


def _checkout(ctx: Context) -> ci_run.Outcome:
    started = time.monotonic()
    remarks = ci_tree.remarks(ctx.root)
    log = _log_path(ctx, "checkout")
    _write_log(log, remarks or ["Nothing to remark on the checkout."])
    note = ""
    if remarks:
        note = f"{len(remarks)} remark" + ("" if len(remarks) == 1 else "s")
    return ci_run.Outcome(
        "checkout",
        "passed",
        seconds=time.monotonic() - started,
        note=note,
        log=log,
        remarks=remarks,
    )


def _baseline(ctx: Context) -> ci_run.Outcome:
    return _command(ctx, "baseline", [sys.executable, "tools/verify.py"])


def _format(ctx: Context) -> ci_run.Outcome:
    return _command(ctx, "format", ["cargo", "fmt", "--all", "--check"])


def _lint(ctx: Context) -> ci_run.Outcome:
    head = ["cargo", "clippy", "--workspace", "--all-targets"]
    deny = ["--", "-D", "warnings"]
    outcome = _command(ctx, "lint", [*head, *_features(ctx), *deny])
    if ctx.pictures and outcome.state == "passed":
        # ci.yml lints without the feature: what only the picture tests use is dead code there.
        first = outcome.seconds
        outcome = _command(ctx, "lint", [*head, *deny])
        outcome.seconds += first
    return outcome


def _tool_tests(ctx: Context) -> ci_run.Outcome:
    argv = [sys.executable, "-m", "unittest", "discover", "-s", "tools", "-p", "test_*.py"]
    return _command(ctx, "tool-tests", argv, totals=ci_run.unittest_totals)


def _oracles(ctx: Context) -> ci_run.Outcome:
    seconds = 0.0
    budget = MINUTES["oracles"] * 60
    for script in ORACLES:
        # The three scripts share the time of the step.
        left = max(1.0, budget - seconds)
        outcome = _command(ctx, "oracles", [sys.executable, script], timeout=left)
        seconds += outcome.seconds
        if outcome.state != "passed":
            outcome.seconds = seconds
            if outcome.note.startswith("stopped after"):
                outcome.note = f"stopped after {MINUTES['oracles']} minutes"
            return outcome
    started = time.monotonic()
    changed = ci_tree.fixtures_changed(ctx.root)
    outcome.seconds = seconds + (time.monotonic() - started)
    if changed:
        _write_log(outcome.log or _log_path(ctx, "oracles"), ["Changed under fixtures:", *changed], append=True)
        outcome.state = "failed"
        # The list also holds what was changed before the oracles ran, so they are not blamed.
        outcome.note = (
            f"{len(changed)} files under fixtures differ from the commit after the oracles ran: "
            f"{_first_three(changed)}"
        )
    return outcome


def _fixture_sums(ctx: Context) -> ci_run.Outcome:
    started = time.monotonic()
    wrong = ci_tree.fixture_sums(ctx.root)
    log = _log_path(ctx, "fixture-sums")
    _write_log(log, wrong or ["Every file listed in fixtures/real/SHA256SUMS matches."])
    note = _first_three(wrong)
    return ci_run.Outcome(
        "fixture-sums",
        "failed" if wrong else "passed",
        seconds=time.monotonic() - started,
        note=note,
        log=log,
    )


def _tests(ctx: Context) -> ci_run.Outcome:
    argv = ["cargo", "test", "--workspace", *_features(ctx), "--no-fail-fast"]
    return _command(ctx, "tests", argv, totals=ci_run.test_totals)


def _window(ctx: Context) -> ci_run.Outcome:
    env = dict(ctx.env)
    env["OUT"] = str(ctx.settings.out / "window")
    if ctx.settings.target_dir:
        env["TARGET_DIR"] = str(ctx.settings.target_dir)
    if ctx.system == "Windows":
        # The window of a check is never shown on a desktop, whatever the environment says.
        env["PULSE_WINDOW_OFFSCREEN"] = "1"
        if not ctx.pictures:
            for key, value in SOFTWARE_WINDOW.items():
                env.setdefault(key, value)
        shell = shutil.which("pwsh") or shutil.which("powershell") or "powershell"
        return _command(ctx, "window", [shell, "-NoProfile", "-File", "tools/windows_window.ps1"], env=env)
    if ctx.system == "Linux":
        if not shutil.which("Xvfb"):
            return ci_run.Outcome("window", "skipped", note="no Xvfb on this computer")
        # The script's defaults belong to its Docker setup (/src, /cache/target). ci.yml passes the
        # checkout's own folders, and so does this, whatever the environment already holds.
        env["SRC"] = str(ctx.root)
        env["TARGET_DIR"] = str(ctx.settings.target_dir or ctx.root / "target")
        return _command(ctx, "window", ["sh", "tools/linux_window.sh"], env=env)
    return ci_run.Outcome("window", "skipped", note="the window is checked on Windows and Linux only")


def _docker_answers(docker: str, env: dict[str, str]) -> bool:
    try:
        done = subprocess.run([docker, "info"], capture_output=True, timeout=30, env=env)
    except (OSError, subprocess.TimeoutExpired):
        return False
    return done.returncode == 0


def _remove_container(docker: str, name: str, env: dict[str, str]) -> None:
    # After an ordinary failure --rm has removed it already, so the answer of docker is ignored.
    try:
        subprocess.run([docker, "rm", "-f", name], capture_output=True, timeout=60, env=env)
    except (OSError, subprocess.TimeoutExpired):
        pass


def _linux_tests(ctx: Context) -> ci_run.Outcome:
    started = time.monotonic()
    docker = shutil.which("docker")
    if docker is None or not _docker_answers(docker, dict(ctx.env)):
        # A failure and not a skip: the person asked for these tests with --linux.
        log = _log_path(ctx, "linux-tests")
        _write_log(log, ["docker is not on the path." if docker is None else "`docker info` did not succeed."])
        return ci_run.Outcome(
            "linux-tests",
            "failed",
            seconds=time.monotonic() - started,
            note=DOCKER_SILENT,
            log=log,
        )
    jobs = ctx.settings.jobs
    root = ctx.root.as_posix()
    # A name, because a time limit or Ctrl+C stops only the docker client: the container would
    # go on compiling after the build lock is free.
    name = f"pulse-ci-{os.getpid()}"
    argv = [docker, "run", "--rm", "--name", name]
    if jobs:
        argv += ["--cpus", str(jobs)]
    argv += [
        "-v", f"{root}:/src:ro",
        "-v", f"{root}/tools/linux_test.sh:/t.sh:ro",
        "-v", "pulse-cargo-cache:/cache",
        "-e", "CARGO_HOME=/cache/cargo",
    ]
    if jobs:
        argv += ["-e", f"CARGO_BUILD_JOBS={jobs}"]
    argv += [LINUX_IMAGE, "sh", "/t.sh", "--workspace", "--no-fail-fast"]
    env = dict(ctx.env)
    try:
        outcome = _command(ctx, "linux-tests", argv, env=env, totals=ci_run.test_totals)
    except BaseException:
        _remove_container(docker, name, env)
        raise
    if outcome.state != "passed":
        _remove_container(docker, name, env)
    return outcome


def _step(
    name: str,
    title: str,
    levels: tuple[str, ...],
    run: Callable[[Context], ci_run.Outcome],
    *,
    builds: bool = False,
) -> Step:
    return Step(name, title, levels, run, builds=builds, minutes=MINUTES[name])


STEPS: tuple[Step, ...] = (
    _step("checkout", "what a person should know about the checkout", BOTH, _checkout),
    _step("baseline", "the handoff baseline (tools/verify.py)", BOTH, _baseline),
    _step("format", "cargo fmt --check of every crate", BOTH, _format),
    _step("lint", "cargo clippy with warnings as errors", BOTH, _lint, builds=True),
    _step("tool-tests", "the unit tests of the tools", BOTH, _tool_tests),
    _step("oracles", "the oracles reproduce the frozen answers", FULL, _oracles),
    _step("fixture-sums", "the checksums of the fixtures", FULL, _fixture_sums),
    _step("tests", "cargo test of the workspace", FULL, _tests, builds=True),
    _step("window", "the real window, off screen", FULL, _window, builds=True),
    _step("linux-tests", "the tests in a Linux container (only with --linux)", (), _linux_tests, builds=True),
)


def plan(
    level: str,
    *,
    only: list[str] | None = None,
    skip: list[str] | None = None,
    linux: bool = False,
) -> list[Step]:
    """The steps to run, in the order of STEPS. ValueError for a name that cannot be meant."""
    if level not in LEVELS:
        raise ValueError(f"unknown level: {level}")
    known = [step.name for step in STEPS]
    for name in [*(only or []), *(skip or [])]:
        if name not in known:
            raise ValueError(f"unknown step: {name} (the steps are {', '.join(known)})")
    steps = [step for step in STEPS if level in step.levels or (linux and step.name == "linux-tests")]
    planned = [step.name for step in steps]
    for name in only or []:
        if name not in planned:
            hint = "add --linux" if name == "linux-tests" else "it belongs to full"
            raise ValueError(f"step {name} is not in the level {level}: {hint}")
    if only is not None:
        steps = [step for step in steps if step.name in only]
    if skip:
        steps = [step for step in steps if step.name not in skip]
    return steps
