"""Record the result of a local run on the commit, as a GitHub commit status.

A commit status is a small record that GitHub keeps on one commit: a state (success or failure), a
name (the context) and a short description. A pull request shows the statuses of its last commit
next to the checks.

The tool writes one because the hosted jobs do not start, so a pull request would otherwise show
nothing about whether its commit was checked. A status written from a person's computer is only as
good as the run behind it: GitHub cannot verify what ran. That is why `refusal` exists. A run that
left out steps, or that checked something other than the commit, is not recorded.
"""

from __future__ import annotations

import math
import subprocess
from pathlib import Path
from typing import Callable

import ci_run
import ci_tree

# GitHub cuts a longer description off.
DESCRIPTION_LIMIT = 140
NOT_RUN = "not run:"


def context(level: str, system: str, pictures: bool) -> str:
    """Return the name of the status, so that each level and system has its own."""
    # The quick level draws no picture, so leaving the pictures out does not weaken it.
    if level == "full" and not pictures:
        level = "full-no-pictures"
    return f"local-ci/{level}/{system.lower()}"


def describe(outcomes: list[ci_run.Outcome], system: str, seconds: float) -> str:
    """Say in one short ASCII line how the run went.

    `system` is not written: the context already names it. Nothing about the computer goes into
    the text, because the repository is public.
    """
    total = len(outcomes)
    # A step skipped for a reason of the platform counts as passed. A step that was not run
    # because an earlier one failed does not.
    passed = sum(
        1
        for outcome in outcomes
        if outcome.state == "passed"
        or (outcome.state == "skipped" and not outcome.note.startswith(NOT_RUN))
    )
    failed = [outcome.name for outcome in outcomes if outcome.state == "failed"]
    minutes = max(1, math.ceil(seconds / 60))
    counted = f"{passed} of {total} steps passed"

    if not failed:
        parts = [counted]
        totals = next((o.tests for o in outcomes if o.name == "tests" and o.tests is not None), None)
        if totals is not None:
            parts.append(
                f"{totals.passed} tests passed, {totals.failed} failed, {totals.ignored} ignored"
            )
        parts.append(f"{minutes} min")
        return _ascii("; ".join(parts))[:DESCRIPTION_LIMIT]

    text = ""
    for shown in range(len(failed), 0, -1):
        names = ", ".join(failed[:shown])
        if shown < len(failed):
            names += f" and {len(failed) - shown} more"
        text = _ascii(f"failed: {names}; {counted}; {minutes} min")
        if len(text) <= DESCRIPTION_LIMIT:
            break
    return text[:DESCRIPTION_LIMIT]


def refusal(
    *,
    planned: list[str],
    level_steps: list[str],
    outcomes: list[ci_run.Outcome],
    modified_before: list[str],
    modified_after: list[str],
    head_before: str,
    head_after: str,
    untracked: list[str],
) -> str | None:
    """Return why this run may not be recorded on the commit, or None when it may.

    A step that was not run because an earlier one failed is still planned, so it is no reason
    to refuse: the run is recorded as a failure.
    """
    left_out = [name for name in level_steps if name not in planned]
    if left_out:
        return f"Steps of the level were left out: {', '.join(left_out)}."
    modified = set(modified_before) | set(modified_after)
    if modified:
        return (
            f"Tracked files differed from the commit before or after the run ({len(modified)}), "
            "so the result is not that of the commit."
        )
    if untracked:
        names = ", ".join(untracked[:3])
        if len(untracked) > 3:
            names += f", and {len(untracked) - 3} more"
        return _ascii(
            f"{len(untracked)} files in the folders of the repository are not committed ({names}); "
            "the commit may not hold what was checked."
        )
    if head_before != head_after:
        return "The commit changed during the run, so the result belongs to no single commit."
    return None


def post(
    root: Path,
    sha: str,
    state: str,
    context: str,
    description: str,
    *,
    run: Callable[..., subprocess.CompletedProcess[str]] = subprocess.run,
) -> tuple[bool, str]:
    """Write the status with `gh` and return whether it worked, with one line for the person."""
    if state not in ("success", "failure"):
        raise ValueError(f"state must be success or failure, not {state!r}")
    try:
        origin = ci_tree.origin(root)
    except ci_tree.GitError as error:
        return False, _ascii(f"git failed: {error}")
    if origin is None:
        return False, "the remote origin is not on github.com"
    owner, repository = origin
    argv = [
        "gh", "api", "--method", "POST", f"repos/{owner}/{repository}/statuses/{sha}",
        "-f", f"state={state}",
        "-f", f"context={context}",
        "-f", f"description={description}",
    ]  # fmt: skip
    try:
        done = run(argv, capture_output=True, text=True, encoding="utf-8", errors="replace")
    except FileNotFoundError:
        return False, "gh is not installed"
    except OSError:
        return False, "gh cannot be started"
    if done.returncode != 0:
        errors = done.stderr or ""
        first = next(
            (line.strip() for line in errors.splitlines() if line.strip()),
            f"gh ended with exit code {done.returncode}",
        )
        if "HTTP 422" in errors:
            first += " (push the commit first)"
        return False, _ascii(first)
    # The answer of gh holds addresses, so none of it is repeated.
    return True, f"recorded as {context}"


def _ascii(text: str) -> str:
    """Replace what a Windows console or the description cannot safely hold."""
    return text.encode("ascii", "replace").decode("ascii")
