"""Render views of prototypes/PULSE_SEED.html headless, to compare them with window snapshots.

The prototype is copied into a temporary folder and a short script is appended to
the copy that opens one view or one SEED document. A headless Chrome or Edge
(--headless=new, which shows no window) saves a screenshot. The file in
prototypes/ is never changed.

Usage:
    py -3 tools/prototype_shots.py [--out DIR] [--size 1440x900] [--browser PATH] [SHOT ...]

Without SHOT every view is rendered. Shots:
    research queue linkz dev       the four lab views (Ctrl+1..4 in the prototype)
    graph                           the SEED desk with the relation graph
    claim finding conflict run      C-017, F-042, F-057 and R-041 documents
    history data formula            the claim history, the data explorer, the formula

The prototype's data is simulated: a picture shows a layout, never a result.
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROTOTYPE = ROOT / "prototypes" / "PULSE_SEED.html"

# What to run after the page has loaded. go(n) switches the lab view; enterX(key)
# opens a SEED document as a tab on the desk (prototype functions).
SHOTS = {
    "research": "go(0)",
    "queue": "go(1)",
    "linkz": "go(2)",
    "dev": "go(3)",
    "graph": "go(4)",
    "claim": "go(4);enterX('C-017')",
    "finding": "go(4);enterX('F-042')",
    "conflict": "go(4);enterX('F-057')",
    "run": "go(4);enterX('R-041')",
    "history": "go(4);enterX('Timeline')",
    "data": "go(4);enterX('Data')",
    "formula": "go(4);enterX('Formula')",
}

BROWSERS = [
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    "/usr/bin/google-chrome",
    "/usr/bin/chromium",
    "/usr/bin/chromium-browser",
]

# A screenshot smaller than this is a blank page, not a render.
MIN_BYTES = 20_000
TRIES = 3
TIMEOUT_S = 90


def find_browser(given: str | None) -> str:
    for candidate in ([given] if given else []) + [os.environ.get("PULSE_BROWSER")] + BROWSERS:
        if candidate and Path(candidate).is_file():
            return candidate
    sys.exit("No Chrome or Edge found. Pass --browser PATH or set PULSE_BROWSER.")


def page(work: Path, name: str, action: str) -> Path:
    """Write a copy of the prototype that opens one view after load."""
    html = PROTOTYPE.read_text(encoding="utf-8")
    hook = (
        "<script>addEventListener('load',()=>{try{" + action + "}"
        "catch(e){document.title='ERR '+e}})</script>"
    )
    target = work / f"{name}.html"
    target.write_text(html + hook, encoding="utf-8")
    return target


def shoot(browser: str, html: Path, png: Path, size: str, work: Path) -> bool:
    """Render one page. Each try uses its own browser profile: a shared profile
    made the second and later renders return nothing on 2026-12-18."""
    width, height = size.lower().split("x")
    for attempt in range(1, TRIES + 1):
        png.unlink(missing_ok=True)
        profile = work / f"profile-{png.stem}-{attempt}"
        args = [
            browser,
            "--headless=new",
            "--disable-gpu",
            "--hide-scrollbars",
            "--no-first-run",
            "--no-default-browser-check",
            f"--window-size={width},{height}",
            "--virtual-time-budget=3000",
            f"--user-data-dir={profile}",
            f"--screenshot={png}",
            html.as_uri(),
        ]
        try:
            subprocess.run(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                           timeout=TIMEOUT_S, check=False)
        except subprocess.TimeoutExpired:
            continue
        if png.is_file() and png.stat().st_size >= MIN_BYTES:
            return True
    return False


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("shots", nargs="*", metavar="SHOT", help=" ".join(SHOTS))
    parser.add_argument("--out", type=Path,
                        default=Path(tempfile.gettempdir()) / "pulse-prototype-shots")
    parser.add_argument("--size", default="1440x900")
    parser.add_argument("--browser")
    args = parser.parse_args()

    unknown = [s for s in args.shots if s not in SHOTS]
    if unknown:
        parser.error(f"unknown shot {', '.join(unknown)}; choose from {', '.join(SHOTS)}")
    if not PROTOTYPE.is_file():
        sys.exit(f"{PROTOTYPE} is missing")

    browser = find_browser(args.browser)
    args.out.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="pulse-prototype-"))
    failed = []
    try:
        for name in args.shots or list(SHOTS):
            png = (args.out / f"prototype_{name}.png").resolve()
            if shoot(browser, page(work, name, SHOTS[name]), png, args.size, work):
                print(png)
            else:
                failed.append(name)
                print(f"{name}: no picture after {TRIES} tries", file=sys.stderr)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
