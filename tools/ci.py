"""Run on this computer the checks of .github/workflows/ci.yml, one build at a time.

    python tools/ci.py quick  [options]
        the checkout, baseline, format, lint, tests of the tools
    python tools/ci.py full   [options]
        everything of quick, then oracles, fixture sums, all tests with
        pictures, the window off screen
    python tools/ci.py list   [quick|full]
        the steps of a level; nothing is run (default: full)
    python tools/ci.py package [--out DIR] [--allow-modified]
        release build of the two programs into one folder

options of quick and full
  --only a,b        run only these steps
  --skip a,b        leave these steps out
  --keep-going      go on after a failed step (default: stop at the first one)
  --no-pictures     build and run the tests of the window without the pictures
                    (a computer without a GPU)
  --linux           also run the tests in the Linux container (needs Docker)
  --report          write the result to the commit on GitHub as a commit status

options of quick, full and package
  --jobs N   --target-dir DIR   --out DIR   --no-lock   --lock-wait SECONDS

exit codes: 0 every step passed or was skipped for a stated reason; 1 a step
failed; 2 wrong arguments; 3 the build lock was not free in time;
130 interrupted.

More in docs/LOCAL-CI.md.
"""

from __future__ import annotations

import argparse
import contextlib
import json
import math
import sys
import time
from pathlib import Path
from typing import Callable, Iterator

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ci_package  # noqa: E402
import ci_run  # noqa: E402
import ci_status  # noqa: E402
import ci_steps  # noqa: E402
import ci_tree  # noqa: E402

NOT_RUN = "not run: an earlier step failed"

Say = Callable[[str], None]


def _names(text: str) -> list[str]:
    names = [name.strip() for name in text.split(",") if name.strip()]
    if not names:
        raise argparse.ArgumentTypeError("expected names of steps separated by commas")
    return names


def build_parser() -> argparse.ArgumentParser:
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument("--jobs", type=int, metavar="N", help="how many jobs cargo may run")
    common.add_argument("--target-dir", metavar="DIR", help="the build folder of cargo")
    common.add_argument("--out", metavar="DIR", help="the folder of the logs; for package, of the programs")
    common.add_argument("--no-lock", action="store_true", help="do not wait for other builds")
    common.add_argument("--lock-wait", type=int, metavar="SECONDS", help="how long to wait for another build")

    checks = argparse.ArgumentParser(add_help=False)
    checks.add_argument("--only", type=_names, metavar="a,b", help="run only these steps")
    checks.add_argument("--skip", type=_names, metavar="a,b", help="leave these steps out")
    checks.add_argument("--keep-going", action="store_true", help="go on after a failed step")
    checks.add_argument("--no-pictures", action="store_true", help="the tests of the window without pictures")
    checks.add_argument("--linux", action="store_true", help="also the tests in the Linux container")
    checks.add_argument("--report", action="store_true", help="write the result to the commit on GitHub")

    parser = argparse.ArgumentParser(
        prog="ci.py", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    sub = parser.add_subparsers(dest="cmd", required=True)
    sub.add_parser("quick", parents=[common, checks], help="the fast checks")
    sub.add_parser("full", parents=[common, checks], help="all checks")
    listing = sub.add_parser("list", help="the steps of a level")
    listing.add_argument("level", nargs="?", default="full", choices=ci_steps.LEVELS)
    package = sub.add_parser("package", parents=[common], help="release build into one folder")
    package.add_argument("--allow-modified", action="store_true", help="build although the files on disk are not those of the commit")
    return parser


def minutes(seconds: float) -> int:
    return max(1, math.ceil(seconds / 60))


def result(outcomes: list[ci_run.Outcome]) -> str:
    return "failed" if any(outcome.state == "failed" for outcome in outcomes) else "passed"


def _one_line(error: BaseException) -> str:
    text = " ".join(str(error).split()).encode("ascii", "backslashreplace").decode("ascii")
    return f"{type(error).__name__}: {text}" if text else type(error).__name__


def _say_tail(log: Path, say: Say) -> None:
    say(f"      log: {log}")
    try:
        text = log.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return
    for line in ci_run.tail(text):
        say(f"        {line}")


def run_steps(
    steps: list[ci_steps.Step], ctx: ci_steps.Context, keep_going: bool, say: Say
) -> list[ci_run.Outcome]:
    """Run the steps in order and say how each went; one Outcome for every step."""
    outcomes: list[ci_run.Outcome] = []
    stopped = False
    for number, step in enumerate(steps, 1):
        if stopped:
            outcomes.append(ci_run.Outcome(step.name, "skipped", note=NOT_RUN))
            continue
        say(f"[{number}/{len(steps)}] {step.name} ...")
        started = time.monotonic()
        try:
            outcome = step.run(ctx)
        except Exception as error:  # a broken step must not lose the results of the others
            log = ctx.settings.out / f"{step.name}.log"
            outcome = ci_run.Outcome(
                step.name, "failed", note=_one_line(error), log=log if log.is_file() else None
            )
        if not outcome.seconds and outcome.state != "skipped":
            outcome.seconds = time.monotonic() - started
        outcomes.append(outcome)

        line = f"      {outcome.state}, {outcome.seconds:.0f} s"
        detail = outcome.note or (str(outcome.tests) if outcome.tests else "")
        say(f"{line}: {detail}" if detail else line)
        if outcome.state == "failed":
            if outcome.log is not None:
                _say_tail(outcome.log, say)
            stopped = not keep_going
    return outcomes


def _table(rows: list[tuple[str, ...]]) -> list[str]:
    """A Markdown table with padded columns, so that it also reads well on a console."""
    widths = [max(len(row[column]) for row in rows) for column in range(len(rows[0]))]

    def line(cells: tuple[str, ...]) -> str:
        return "| " + " | ".join(cell.ljust(width) for cell, width in zip(cells, widths)) + " |"

    rule = "|" + "|".join("-" * (width + 2) for width in widths) + "|"
    return [line(rows[0]), rule, *(line(row) for row in rows[1:])]


def _cell(text: str) -> str:
    return " ".join(text.split()).replace("|", "\\|")


def summary(
    level: str,
    head: str,
    ctx: ci_steps.Context,
    outcomes: list[ci_run.Outcome],
    seconds: float,
) -> tuple[str, dict]:
    """The text of summary.md and the content of summary.json."""
    state = result(outcomes)
    rows: list[tuple[str, ...]] = [("step", "state", "seconds", "note")]
    steps: list[dict] = []
    remarks: list[str] = []
    for outcome in outcomes:
        tests = outcome.tests
        detail = outcome.note or (str(tests) if tests else "")
        rows.append((outcome.name, outcome.state, f"{outcome.seconds:.0f}", _cell(detail)))
        remarks.extend(outcome.remarks)
        steps.append(
            {
                "name": outcome.name,
                "state": outcome.state,
                "seconds": round(outcome.seconds, 1),
                "note": outcome.note,
                "tests": None
                if tests is None
                else {"passed": tests.passed, "failed": tests.failed, "ignored": tests.ignored},
                "remarks": list(outcome.remarks),
            }
        )

    pictures = "with pictures" if ctx.pictures else "without pictures"
    lines = [f"# Local CI: {level}", "", f"Commit {head[:7]}, {ctx.system}, {pictures}.", ""]
    lines += _table(rows)
    if remarks:
        lines += ["", "Remarks:", ""] + [f"- {remark}" for remark in remarks]
    lines += ["", f"Result: {state} in {minutes(seconds)} min"]
    data = {
        "level": level,
        "head": head,
        "system": ctx.system,
        "pictures": ctx.pictures,
        "seconds": round(seconds, 1),
        "result": state,
        "steps": steps,
    }
    return "\n".join(lines) + "\n", data


def _write(path: Path, text: str) -> None:
    path.write_text(text, encoding="utf-8", newline="\n")


class LockUnavailable(Exception):
    """The folder of the build lock cannot be made at all, so waiting would not help."""


@contextlib.contextmanager
def _build_lock(st: ci_run.Settings, builds: bool, say: Say) -> Iterator[None]:
    if not (st.lock and builds):
        yield
        return
    lock = ci_run.BuildLock(ci_run.lock_dir(), st.lock_wait, say=say)
    try:
        lock.__enter__()
    except OSError as error:
        # Only taking the lock is guarded: an OSError of the run itself is not one of the lock.
        raise LockUnavailable(f"The build lock cannot be taken: {_one_line(error)}") from error
    try:
        yield
    finally:
        lock.__exit__(None, None, None)


def report(
    level: str,
    linux: bool,
    head: str,
    ctx: ci_steps.Context,
    planned: list[str],
    outcomes: list[ci_run.Outcome],
    modified_before: list[str],
    seconds: float,
    say: Say,
) -> None:
    """Write the result on the commit, or say why not. It never changes the exit code."""
    try:
        reason = ci_status.refusal(
            planned=planned,
            level_steps=[step.name for step in ci_steps.plan(level, linux=linux)],
            outcomes=outcomes,
            modified_before=modified_before,
            modified_after=ci_tree.modified(ctx.root),
            head_before=head,
            head_after=ci_tree.head(ctx.root),
            untracked=ci_tree.untracked(ctx.root),
        )
        if reason:
            say(f"Not recorded: {reason}")
            return
        done, message = ci_status.post(
            ctx.root,
            head,
            "success" if result(outcomes) == "passed" else "failure",
            ci_status.context(level, ctx.system, ctx.pictures),
            ci_status.describe(outcomes, ctx.system, seconds),
        )
    except ci_tree.GitError as error:
        say(f"Not recorded: {error}")
        return
    say(f"{'Recorded' if done else 'Not recorded'}: {message}")


def _list(level: str, say: Say) -> int:
    steps = ci_steps.plan(level)
    width = max(len(step.name) for step in steps)
    for step in steps:
        say(f"{step.name.ljust(width)}  {step.title}")
    return 0


def _settings(args: argparse.Namespace, root: Path, head: str, out: str | None) -> ci_run.Settings:
    return ci_run.settings(
        root,
        jobs=args.jobs,
        target_dir=args.target_dir,
        out=out,
        lock=not args.no_lock,
        lock_wait=args.lock_wait,
        head=head,
    )


def _wrong(error: BaseException) -> int:
    print(f"ci.py: {error}", file=sys.stderr)
    return 2


def _check(args: argparse.Namespace, root: Path, say: Say) -> int:
    level = args.cmd
    try:
        steps = ci_steps.plan(level, only=args.only, skip=args.skip, linux=args.linux)
        if not steps:
            raise ValueError("no step is left to run")
        # Read once without a commit, so that a wrong value is told before a long wait for the lock.
        wanted = _settings(args, root, "", args.out)
    except ValueError as error:
        return _wrong(error)
    with _build_lock(wanted, any(step.builds for step in steps), say):
        # The commit is read with the lock held: one made during the wait is the commit of this run.
        try:
            head = ci_tree.head(root)
            st = _settings(args, root, head, args.out)
            st.out.mkdir(parents=True, exist_ok=True)
        except (ValueError, OSError, ci_tree.GitError) as error:
            return _wrong(error)
        ctx = ci_steps.Context(
            root=root,
            settings=st,
            env=ci_run.cargo_env(st),
            pictures=not args.no_pictures,
            system=ci_run.system(),
            say=say,
        )
        before = ci_tree.modified(root)
        # The clock starts with the lock: waiting for another build is no part of this run.
        started = time.monotonic()
        outcomes = run_steps(steps, ctx, args.keep_going, say)
        seconds = time.monotonic() - started

    text, data = summary(level, head, ctx, outcomes, seconds)
    say("")
    say(text.rstrip("\n"))
    _write(st.out / "summary.md", text)
    _write(st.out / "summary.json", json.dumps(data, indent=2) + "\n")
    say(f"Logs: {st.out}")

    if args.report:
        planned = [step.name for step in steps]
        report(level, args.linux, head, ctx, planned, outcomes, before, seconds, say)
    return 0 if result(outcomes) == "passed" else 1


def _package(args: argparse.Namespace, root: Path, say: Say) -> int:
    try:
        wanted = _settings(args, root, "", None)
    except ValueError as error:
        return _wrong(error)
    with _build_lock(wanted, True, say):
        try:
            head = ci_tree.head(root)
            # --out names the folder of the programs here; the log goes to the default folder.
            st = _settings(args, root, head, None)
            st.out.mkdir(parents=True, exist_ok=True)
        except (ValueError, OSError, ci_tree.GitError) as error:
            return _wrong(error)
        try:
            outcome = ci_package.package(
                root,
                st,
                ci_run.cargo_env(st),
                out=Path(args.out).resolve() if args.out else None,
                allow_modified=args.allow_modified,
                say=say,
            )
        except (OSError, ci_tree.GitError) as error:
            say(f"Not packaged: {_one_line(error)}")
            return 1
    if outcome.state == "passed":
        say(f"Packaged: {outcome.note}")
        return 0
    say(f"Not packaged: {outcome.note}")
    if outcome.log is not None:
        _say_tail(outcome.log, say)
    return 1


def main(argv: list[str] | None = None, *, say: Say = print) -> int:
    reconfigure = getattr(sys.stdout, "reconfigure", None)
    if reconfigure is not None:
        # Line buffering, so that the progress of a long run also shows through a pipe.
        reconfigure(errors="replace", line_buffering=True)
    # A closed terminal or a stop request must end the build and free the lock, like Ctrl+C.
    ci_run.interrupt_on_signals()
    try:
        args = build_parser().parse_args(argv)
    except SystemExit as error:
        return error.code if isinstance(error.code, int) else 2
    root = ci_run.ROOT
    try:
        if args.cmd == "list":
            return _list(args.level, say)
        if args.cmd == "package":
            return _package(args, root, say)
        return _check(args, root, say)
    except ci_run.LockTimeout as error:
        say(str(error))
        return 3
    except LockUnavailable as error:
        say(str(error))
        return 1
    except ci_tree.GitError as error:
        print(f"ci.py: {error}", file=sys.stderr)
        return 2
    except KeyboardInterrupt:
        say("Stopped.")
        return 130


if __name__ == "__main__":
    sys.exit(main())
