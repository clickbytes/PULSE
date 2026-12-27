"""Build the two programs in release mode and gather them into one folder.

The folder holds `pulse`, `pulse-ui` and BUILD.txt, which says from which commit and with which
compiler they were built, so that a copy of the folder can still be traced to its source. It is
made on this computer and stays there: nothing is uploaded or published anywhere.
"""

from __future__ import annotations

import re
import shutil
import subprocess
from datetime import datetime, timezone
from pathlib import Path
from typing import Callable

import ci_run
import ci_tree

PROGRAMS = ("pulse", "pulse-ui")


def version(root: Path) -> str:
    """Return the version of [package] in ui/Cargo.toml."""
    text = (root / "ui" / "Cargo.toml").read_text(encoding="utf-8", errors="replace")
    header = re.search(r"^\[package\][ \t]*(?:#.*)?$", text, re.MULTILINE)
    if header is not None:
        # The search ends at the next table, so that the version of a dependency is never taken.
        section = re.split(r"^\[", text[header.end():], maxsplit=1, flags=re.MULTILINE)[0]
        found = re.search(r'^version[ \t]*=[ \t]*"([^"]*)"', section, re.MULTILINE)
        if found is not None:
            return found.group(1)
    raise ValueError('ui/Cargo.toml has no version = "..." under [package]')


def package(
    root: Path,
    st: ci_run.Settings,
    env: dict[str, str],
    *,
    out: Path | None = None,
    allow_modified: bool = False,
    say: Callable[[str], None] = print,
    step: Callable[..., ci_run.Outcome] = ci_run.step,
) -> ci_run.Outcome:
    """Build the release programs and copy them, with BUILD.txt, into a folder of their own.

    Tracked files that differ from the commit, and files that git does not track, refuse the
    build unless `allow_modified`: BUILD.txt would name a commit that does not hold what was built.

    The outcome's note is the folder when it passed, and the reason when it did not.
    """
    changed = ci_tree.modified(root)
    untracked = ci_tree.untracked(root)
    if (changed or untracked) and not allow_modified:
        reasons = []
        if changed:
            reasons.append(f"{len(changed)} tracked files differ from the commit")
        if untracked:
            reasons.append(f"{len(untracked)} files in the folders of the repository are not committed")
        return ci_run.Outcome(
            name="package",
            state="failed",
            note=f"{' and '.join(reasons)}; commit them or pass --allow-modified",
        )
    # What cannot be read is found out before the long build, not after it.
    try:
        number = version(root)
    except (OSError, ValueError) as error:
        reason = str(error) if isinstance(error, ValueError) else "cannot read ui/Cargo.toml"
        return ci_run.Outcome(name="package", state="failed", note=reason)
    head = ci_tree.head(root)
    committed = ci_tree.commit_date(root)

    st.out.mkdir(parents=True, exist_ok=True)
    log = st.out / "package.log"
    # The folder is named to cargo, because a cargo configuration file could send the programs
    # elsewhere and leave older ones here. A relative folder is relative to the checkout.
    target = root / st.target_dir if st.target_dir else root / "target"
    say("Building pulse and pulse-ui in release mode.")
    built = step(
        "package",
        ["cargo", "build", "--release", "-p", "pulse", "-p", "pulse-ui", "--target-dir", str(target)],
        cwd=root,
        env=env,
        log=log,
        timeout=120 * 60,
    )
    if built.state != "passed":
        return built

    def failed(reason: str) -> ci_run.Outcome:
        return ci_run.Outcome(
            name="package", state="failed", seconds=built.seconds, note=reason, log=built.log
        )

    # A build for a named platform goes into a folder of that name.
    triple = env.get("CARGO_BUILD_TARGET")
    release = target / triple / "release" if triple else target / "release"
    system = ci_run.system()
    suffix = ".exe" if system == "Windows" else ""
    programs = [release / f"{name}{suffix}" for name in PROGRAMS]
    # All are looked for first, so that an earlier folder survives a build that lacks one.
    for program in programs:
        if not program.is_file():
            return failed(f"the build passed but {program.name} is missing")

    base = out if out is not None else target / "package"
    folder = base / f"pulse-{number}-{head[:7]}-{system.lower()}"
    lines = [
        f"version: {number}",
        f"commit: {head}",
        f"commit date: {committed}",
        f"rustc: {_rustc(root, env)}",
        f"built: {datetime.now(timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')}",
    ]
    # The build itself can rewrite a tracked file (Cargo.lock), so the tree is asked again.
    if changed or untracked or ci_tree.modified(root) or ci_tree.untracked(root):
        lines.append("note: the files on disk were not those of the commit")

    try:
        # A file left from an earlier build would seem to belong to this one.
        if folder.exists():
            shutil.rmtree(folder)
        folder.mkdir(parents=True)
        for program in programs:
            shutil.copy2(program, folder / program.name)
        with open(folder / "BUILD.txt", "w", encoding="utf-8", newline="\n") as file:
            file.write("\n".join(lines) + "\n")
    except OSError as error:
        return failed(f"cannot write the folder {folder.name}: {error.strerror or 'copy failed'}")

    return ci_run.Outcome(
        name="package", state="passed", seconds=built.seconds, note=str(folder), log=built.log
    )


def _rustc(root: Path, env: dict[str, str]) -> str:
    """Return what `rustc --version` says in the checkout, or "unknown"."""
    try:
        done = subprocess.run(
            ["rustc", "--version"], cwd=root, capture_output=True, text=True, env=env
        )
    except (OSError, UnicodeError):
        return "unknown"
    said = done.stdout.strip()
    return said if done.returncode == 0 and said else "unknown"
