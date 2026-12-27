"""What the checkout and git say, for the local checks (tools/ci.py).

A result is only worth something when it is clear what was checked. Twice the
files on disk, and not the commit, decided what a check saw: two pictures of the
window and a fingerprint depended on the checkout (issue #41). The line endings
a file has on disk, files that were never committed and pictures left from an
earlier failed comparison all take part in a local run, and git does not point
at all of them by itself. The functions here find them, so that a run can say so
before its result is read, and can refuse to record that result on a commit that
does not hold what was checked. They also check the frozen fixtures against
their sums.

Nothing here changes the checkout. Standard library only; this module imports
none of the other ci_* modules, so that they can all use it.
"""

from __future__ import annotations

import hashlib
import re
import subprocess
from pathlib import Path

SUMS = "fixtures/real/SHA256SUMS"
SNAPSHOTS = "ui/tests/snapshots"

# The four ways a remote on github.com is written. The host has to be followed
# at once by the separator, so a longer host that only begins like it is refused.
_GITHUB = re.compile(
    r"(?:https://(?:[^/@]+@)?github\.com/|git@github\.com:|ssh://git@github\.com/)"
    r"([^/]+)/([^/]+?)(?:\.git)?/?",
    re.IGNORECASE,
)
# A line of SHA256SUMS in the text form (two spaces) or the binary form (" *").
_SUM_LINE = re.compile(r"([0-9a-fA-F]{64})(?:  | \*)(.+)")


class GitError(Exception):
    """git is not installed, or it answered with an error."""


def git(root: Path, *args: str) -> str:
    """Return what git prints for `args` in the checkout at `root`.

    The checkout is named as safe for this one call, because git refuses a
    folder on a drive that does not record owners, and no setting of the person
    is to be changed for a check. Raises GitError with the first line git wrote
    about the failure, or when git cannot be started.
    """
    command = ["git", "-c", "safe.directory=" + root.as_posix(), "-C", str(root), *args]
    try:
        done = subprocess.run(command, capture_output=True)
    except FileNotFoundError as error:
        raise GitError("git is not installed") from error
    except OSError as error:
        raise GitError(f"git cannot be started: {error.strerror or type(error).__name__}") from error
    if done.returncode != 0:
        lines = done.stderr.decode("utf-8", errors="replace").splitlines()
        reason = next((line.strip() for line in lines if line.strip()), "")
        raise GitError(reason or f"git {args[0] if args else ''} failed")
    return done.stdout.decode("utf-8", errors="replace")


def head(root: Path) -> str:
    """Return the full id of the HEAD commit."""
    return git(root, "rev-parse", "HEAD").strip()


def commit_date(root: Path) -> str:
    """Return the committer date of HEAD in the strict ISO 8601 form."""
    return git(root, "show", "-s", "--format=%cI", "HEAD").strip()


def _status_paths(output: str) -> list[str]:
    """Return the paths of `git status --porcelain -z`.

    A renamed or copied file is followed by one more entry that holds only its
    old name; that entry is not a file of its own and is left out.
    """
    paths: list[str] = []
    entries = iter(output.split("\0"))
    for entry in entries:
        if not entry:
            continue
        paths.append(entry[3:])
        if "R" in entry[:2] or "C" in entry[:2]:
            next(entries, None)
    return paths


def modified(root: Path) -> list[str]:
    """Return the tracked files that differ from HEAD, staged or not."""
    return _status_paths(git(root, "status", "--porcelain", "-z", "--untracked-files=no"))


def origin(root: Path) -> tuple[str, str] | None:
    """Return (owner, repository) of the remote "origin" on github.com.

    None when there is no such remote, or when it is somewhere else.
    """
    try:
        url = git(root, "remote", "get-url", "origin").strip()
    except GitError:
        return None
    found = _GITHUB.fullmatch(url)
    return (found.group(1), found.group(2)) if found else None


def stale_line_endings(root: Path) -> list[str]:
    """Return the files that have CRLF on disk although the repository asks for LF.

    Only files whose index holds LF count: the content of the commit is right,
    and what is on disk was written before the rule or by another program. A
    path with unusual characters stays in the quoted form that git prints.
    """
    stale: list[str] = []
    for line in git(root, "ls-files", "--eol").splitlines():
        columns, tab, path = line.partition("\t")
        if not tab:
            continue
        # The third column can hold spaces ("attr/text=auto eol=lf").
        words = columns.split()
        if words[:2] == ["i/lf", "w/crlf"] and "eol=lf" in " ".join(words[2:]):
            stale.append(path)
    return stale


def leftover_pictures(root: Path) -> list[str]:
    """Return the pictures that an earlier failed comparison left next to the snapshots."""
    folder = root / SNAPSHOTS
    return sorted(
        path.relative_to(root).as_posix()
        for pattern in ("*.new.png", "*.diff.png", "*.old.png")
        for path in folder.glob(pattern)
    )


def _sha256(path: Path) -> str:
    """Return the SHA-256 of a file, read in pieces because some fixtures are large."""
    digest = hashlib.sha256()
    with path.open("rb") as file:
        while piece := file.read(1024 * 1024):
            digest.update(piece)
    return digest.hexdigest()


def fixture_sums(root: Path) -> list[str]:
    """Return the fixtures that do not match fixtures/real/SHA256SUMS.

    Each entry is a name with " (missing)" or " (differs)". A line of the list
    that cannot be read is returned too, and so is a list with no line, so that a
    damaged list never passes. An empty result means that every file matches.
    """
    sums = root / SUMS
    if not sums.is_file():
        return [f"{SUMS} (missing)"]
    lines = [line for line in sums.read_text(encoding="utf-8", errors="replace").splitlines() if line.strip()]
    if not lines:
        return [f"{SUMS} (empty)"]
    wrong: list[str] = []
    for line in lines:
        found = _SUM_LINE.fullmatch(line)
        if not found:
            wrong.append(f"{line} (unreadable line)")
            continue
        expected, name = found.group(1).lower(), found.group(2)
        path = sums.parent / name
        if not path.is_file():
            wrong.append(f"{name} (missing)")
        elif _sha256(path) != expected:
            wrong.append(f"{name} (differs)")
    return wrong


def fixtures_changed(root: Path) -> list[str]:
    """Return what differs from HEAD under fixtures, new files included."""
    return _status_paths(git(root, "status", "--porcelain", "-z", "--untracked-files=all", "--", "fixtures"))


def untracked(root: Path) -> list[str]:
    """Return the files git neither tracks nor ignores inside a top-level folder of the commit.

    A new source file that was never added takes part in a build here and is
    missing from the commit, so a result recorded on that commit would be wrong.
    A file directly in the root and a whole new top-level folder are left out on
    purpose: a person keeps notes and tools of their own there, and they take no
    part in a build.
    """
    folders = set(git(root, "ls-tree", "-d", "--name-only", "-z", "HEAD").split("\0")) - {""}
    status = git(root, "status", "--porcelain", "-z", "--untracked-files=all")
    found: list[str] = []
    for entry in status.split("\0"):
        if entry.startswith("?? "):
            first, slash, _ = entry[3:].partition("/")
            if slash and first in folders:
                found.append(entry[3:])
    return found


def _first_three(names: list[str]) -> str:
    """Name the first three of a list in ASCII and count the rest."""
    text = ", ".join(name.encode("ascii", "backslashreplace").decode("ascii") for name in names[:3])
    return f"{text} and {len(names) - 3} more" if len(names) > 3 else text


def remarks(root: Path) -> list[str]:
    """Return what a person should know about the checkout before reading a result.

    Each entry is one sentence that says what to do. Nothing here fails a run,
    so a git that cannot be asked becomes a sentence as well.
    """
    said: list[str] = []
    try:
        changed = modified(root)
        if changed:
            what = "1 tracked file differs" if len(changed) == 1 else f"{len(changed)} tracked files differ"
            said.append(
                f"{what} from the commit, so the result is of the working files and cannot be "
                "recorded on the commit; commit or set aside the changes and run again to record it."
            )
        stale = stale_line_endings(root)
        if stale:
            what = "1 file has" if len(stale) == 1 else f"{len(stale)} files have"
            if changed:
                count = "1 changed file" if len(changed) == 1 else f"{len(changed)} changed files"
                advice = (
                    f"Commit or put away the {count} first; then `git rm --cached -r -q .` and "
                    "`git reset --hard -q` write every file again from the commit, and they discard "
                    "every change that is not committed."
                )
            else:
                advice = (
                    "Run `git rm --cached -r -q .` and then `git reset --hard -q`: they write every "
                    "file again from the commit and leave files that git does not track alone."
                )
            said.append(
                f"{what} Windows line endings on disk though the repository asks for LF "
                f"({_first_three(stale)}), and a fingerprint is of the bytes on disk. {advice}"
            )
        new = untracked(root)
        if new:
            what = "1 file is" if len(new) == 1 else f"{len(new)} files are"
            said.append(
                f"{what} not tracked by git in folders of the commit ({_first_three(new)}), so the "
                "result cannot be recorded on the commit until they are committed or removed."
            )
    except GitError as error:
        reason = str(error).replace(root.as_posix(), "<checkout>").replace(str(root), "<checkout>")
        reason = reason.encode("ascii", "backslashreplace").decode("ascii")
        said.append(f"git could not be asked about the checkout: {reason}")
    pictures = leftover_pictures(root)
    if pictures:
        what = "1 picture is" if len(pictures) == 1 else f"{len(pictures)} pictures are"
        said.append(
            f"{what} left from an earlier comparison that failed ({_first_three(pictures)}); "
            "git ignores such files and you can delete them."
        )
    return said
