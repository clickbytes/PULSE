# Local CI

**Status: current** · checked against the code 2026-12-27

## What it is and why

The jobs of the [hosted workflow](../.github/workflows/ci.yml) do not start at present. So the checks run on the computer of whoever works on the repository, with `tools/ci.py`.

Run it from `<checkout>`, the folder of your clone. It needs git, Python 3.10 or newer, and Rust with `rustfmt` and `clippy`.

| Level | What it is for |
|---|---|
| `quick` | A check while you work: the checkout, the handoff baseline, formatting, lint and the tests of the tools. |
| `full` | Whether a change is good: everything of `quick`, then the oracles, the fixture sums, all tests with pictures and the real window, off screen. |

`quick` also compiles the workspace, because `lint` does.

## The commands

```
python tools/ci.py quick
```

```
python tools/ci.py full
```

```
python tools/ci.py list
python tools/ci.py list quick
python tools/ci.py list full
```

`list` prints the steps of a level and runs nothing. Without a level it lists `full`.

```
python tools/ci.py package
```

Options of `quick` and `full`:

| Option | What it does |
|---|---|
| `--only a,b` | Run only these steps. |
| `--skip a,b` | Leave these steps out. |
| `--keep-going` | Go on after a failed step. Without it the run stops at the first one. |
| `--no-pictures` | Test the window without the pictures. |
| `--linux` | Also run the tests in a Linux container. |
| `--report` | Write the result to the commit on GitHub. |

Options of `quick`, `full` and `package`:

| Option | What it does |
|---|---|
| `--jobs N` | How many jobs cargo may run. |
| `--target-dir DIR` | The build folder of cargo. |
| `--out DIR` | `quick`, `full`: the folder of the logs. `package`: the folder for the programs. |
| `--no-lock` | Do not wait for other builds. |
| `--lock-wait SECONDS` | How long to wait for another build. |

Option of `package` only:

| Option | What it does |
|---|---|
| `--allow-modified` | Build although the files on disk are not those of the commit. |

For example:

```
python tools/ci.py full --only tests,window
python tools/ci.py full --keep-going --jobs 4
```

## The steps

The last column names the job and the step of the workflow that the local step stands for.

| Step | What it runs | Level | In `ci.yml` |
|---|---|---|---|
| `checkout` | Looks at the files and at git, and prints remarks. It always passes. | `quick`, `full` | none |
| `baseline` | `python tools/verify.py` | `quick`, `full` | `check`: Handoff baseline |
| `format` | `cargo fmt --all --check` | `quick`, `full` | `check`: `cargo fmt --check`; `ui`: `cargo fmt -p pulse-ui --check` |
| `lint` | `cargo clippy --workspace --all-targets -- -D warnings`. With pictures it runs first with `--features pulse-ui/snapshots` and then without. | `quick`, `full` | the `cargo clippy` lines of `check` and `ui` |
| `tool-tests` | `python -m unittest discover -s tools -p "test_*.py"` | `quick`, `full` | none |
| `oracles` | `tools/oracle_real.py`, `tools/oracle_inbox.py`, `tools/oracle_view.py`. Then nothing under `fixtures` may differ from the commit. | `full` | `check`: Oracle reproduces the frozen answers |
| `fixture-sums` | Compares the files with `fixtures/real/SHA256SUMS`. | `full` | `check`: Fixture checksums |
| `tests` | `cargo test --workspace --no-fail-fast`, with `--features pulse-ui/snapshots` when pictures are on | `full` | the `cargo test` lines of `check` and `ui` |
| `window` | The real window, see [The window step](#the-window-step) | `full` | `window-windows`, `window-linux` |
| `linux-tests` | The tests in a container, see [Tests on Linux](#tests-on-linux) | only with `--linux` | the Ubuntu runs of `check` and `ui`, tests only |

A step is stopped when it takes too long:

| Step | Limit in minutes |
|---|---|
| `checkout`, `baseline`, `fixture-sums` | 5 |
| `format` | 10 |
| `tool-tests` | 15 |
| `oracles` | 20 |
| `lint`, `window` | 60 |
| `tests` | 120 |
| `linux-tests` | 180 |

With pictures, each of the two commands of `lint` has the limit of `lint`.

## What a run prints and writes

Each step prints a line when it starts and a line when it ends:

```
[3/5] format ...
      passed, 2 s
```

After a failed step the run also prints the path of its log and the lines of the log that say why. After it, the remaining steps are not run, unless you gave `--keep-going`. At the end comes a table with every step, the remarks, the result and the folder of the logs.

The folder of the logs is, unless you give `--out`:

```
<build folder>/ci/<UTC date and time>-<first 7 characters of the commit>
```

`<build folder>` is the build folder of cargo. When none is set, it is `<checkout>/target`.

| File | What it holds |
|---|---|
| `<step>.log` | The output of one step. |
| `summary.md` | The commit, the system, with or without pictures, the table of steps, the remarks and the result. |
| `summary.json` | The same for programs. |
| `window/` | What the window step wrote. |

Keys of `summary.json`: `level`, `head`, `system`, `pictures`, `seconds`, `result` (`passed` or `failed`) and `steps`. Each entry of `steps` has `name`, `state` (`passed`, `failed` or `skipped`), `seconds`, `note`, `tests` and `remarks`. `tests` is `null` or holds `passed`, `failed` and `ignored`.

| Exit code | Meaning |
|---|---|
| 0 | Every step passed, or was skipped for a stated reason. For `package`: the folder was made. |
| 1 | A step failed, `package` did not make the folder, or the build lock could not be made at all. |
| 2 | Wrong arguments, a wrong setting, or git cannot be asked. |
| 3 | The build lock was not free in time. |
| 130 | Interrupted. |

Ctrl+C and a request to stop the process (SIGTERM or SIGHUP, and Ctrl+Break on Windows) end the build and free the lock. An interrupted run writes no summary. Closing the console window on Windows may not reach the tool: the lock of the dead run is then taken over by the next run, but look for a build that is still running.

## The remarks of the checkout step

A remark does not fail the run. It tells you what else took part in the result.

**Tracked files differ from the commit.** The result is of your working files, not of the commit. Commit the changes or set them aside, and run again if you want to record the result.

**Files that git does not track, inside folders of the repository.** A new file that was never added takes part in a build on your computer, but the commit does not hold it. Commit the file or remove it. Files directly in `<checkout>`, whole new folders there, and ignored files are not looked at.

**Windows line endings on disk.** The repository asks for LF, but the file on disk has CRLF. A fingerprint is of the bytes on disk, so a result can differ. A plain `git checkout` does not rewrite a file that git calls clean. First commit or put away every change, because the second command discards all changes that are not committed. Then run:

```
git rm --cached -r -q .
git reset --hard -q
```

They write every tracked file again from the commit. They leave files that git does not track alone.

**Pictures left from a failed comparison.** Files `*.new.png`, `*.diff.png` or `*.old.png` lie in `ui/tests/snapshots`. Git ignores them. You can delete them.

When git cannot be asked about the checkout, a remark says so.

## One build at a time

A run that compiles Rust takes a lock first and holds it to its end. Large builds that run at the same time can overload a computer. `lint`, `tests`, `window`, `linux-tests` and `package` compile. A run of only other steps takes no lock.

The lock is a folder:

| System | Folder |
|---|---|
| Windows | `%LOCALAPPDATA%\Temp\pulse-build.lock` |
| Elsewhere | `/tmp/pulse-build.lock` |

Whoever creates the folder holds the lock. All checkouts on a computer use the same one. Other build tools can share it: they create the same folder before they build and remove it afterwards.

The file `owner.json` in the folder holds the process number of the owner and the time it took the lock.

- When the lock is held, the run says so once, with the process number if it is known. It looks again every 3 seconds.
- It gives up after 1800 seconds, or after the time you set, with exit code 3. `--lock-wait 0` does not wait at all.
- When the process in `owner.json` no longer runs, the run takes the lock over. A short-lived folder `pulse-build.lock.takeover` beside it keeps two waiting runs from doing that at once.
- A folder without a readable `owner.json` is never removed by the tool. It may belong to another tool.

If a run waits for ever, first make sure that no build is running. Then remove the lock folder by hand. This can be needed when another tool left the folder behind, or when the number of a dead owner now belongs to another process.

`--no-lock` neither takes nor waits for the lock. Use it only when you know that nothing else is building.

## The settings of a computer

Each value is taken from the first of these that gives it: the option, the environment variable, the settings file, the default.

| Value | Option | Environment variable | Key in the file | Default |
|---|---|---|---|---|
| Jobs of cargo | `--jobs N` (at least 1) | `PULSE_CI_JOBS` | `jobs` | cargo decides |
| Build folder | `--target-dir DIR` | `CARGO_TARGET_DIR` | `target_dir` | cargo decides |
| Wait for the lock, in seconds | `--lock-wait SECONDS` (0 or more) | `PULSE_CI_LOCK_WAIT` | `lock_wait` | 1800 |
| Folder of the logs | `--out DIR` | none | none | `<build folder>/ci/...` |

For `package`, `--out` names the folder of the programs, and the log goes to the default folder.

The settings file lies outside the repository:

| System | File |
|---|---|
| Windows | `%APPDATA%\pulse\ci.json` |
| Elsewhere | `$XDG_CONFIG_HOME/pulse/ci.json`, or `~/.config/pulse/ci.json` |

For example:

```json
{"jobs": 4, "target_dir": "<build folder>/{checkout}/cargo"}
```

`{checkout}` stands for the name of the folder of your checkout, so that two checkouts do not share a build folder by accident. Two checkouts must not build into one folder: cargo names what it builds by the place of a package inside its workspace, so one checkout can take the build of the other for its own, and a check then passes or fails for code that is not there. It works only in the settings file. In JSON, write a Windows path with `/` or with `\\`. An unknown key or a value of the wrong type is an error.

Nothing of this is kept in the repository.

## Recording the result with --report

```
python tools/ci.py full --report
```

A commit status is a small record that GitHub keeps on one commit: success or failure, a name and a short description. A pull request shows the statuses of its last commit with its checks. GitHub cannot verify what ran on your computer.

The name is `local-ci/<level>/<system>`, for example `local-ci/full/windows` or `local-ci/quick/linux`. A `full` run with `--no-pictures` is named `local-ci/full-no-pictures/<system>`.

The description has at most 140 characters. After a pass it holds the number of steps that passed, the test counts of the `tests` step if it ran, and the minutes. After a failure it names the failed steps, how many passed and the minutes. It holds nothing about your computer.

A status needs `gh`, signed in, a remote `origin` on github.com, and the commit pushed to it.

A result is only as good as the run behind it. So the tool refuses to record when:

| Reason | Why |
|---|---|
| Steps of the level were left out with `--only` or `--skip`. | The name of the status would promise more than was checked. |
| Tracked files differed from the commit before or after the run. | The result is not that of the commit. |
| Files that git does not track lie in folders of the repository. | The commit may not hold what was checked. |
| The commit changed during the run. | The result belongs to no single commit. |

It also records nothing when git or `gh` fails, `gh` is missing or `origin` is not on github.com. The message says which. A run that stopped at a failed step is recorded as a failure. Recording never changes the exit code.

## Pictures

The tests with pictures draw the window and compare it with the files in `ui/tests/snapshots`. They need a GPU. On a computer without one, run:

```
python tools/ci.py full --no-pictures
```

A check never redraws a picture: the tool removes `UPDATE_SNAPSHOTS` from the environment of every step. To redraw on purpose, in a POSIX shell:

```
UPDATE_SNAPSHOTS=1 cargo test -p pulse-ui --features snapshots
```

In PowerShell:

```
$env:UPDATE_SNAPSHOTS = "1"
cargo test -p pulse-ui --features snapshots
Remove-Item Env:UPDATE_SNAPSHOTS
```

Then look at every changed picture before you commit it.

## The window step

The step builds `pulse-ui` in release mode, starts the real window and drives it through the control channel. It is never shown on your desktop.

| System | What it starts |
|---|---|
| Windows | `tools/windows_window.ps1` with `pwsh`, or `powershell`. It always sets `PULSE_WINDOW_OFFSCREEN=1`, so the window opens off screen and takes no focus. |
| Linux | `tools/linux_window.sh` under a virtual X server. It is skipped when `Xvfb` is not installed. The libraries the script needs must be installed; see the job `window-linux` in the workflow. |
| Other | Skipped. |

The window places a screenshot with a hard link, so that it never replaces a file, and exFAT and FAT have no hard links. When the folder of the logs lies on such a drive, the window writes to a temporary folder of the system, and the tool copies its files to the logs afterwards. The log of the step says so. When the temporary folder has no hard links either, the step fails without starting the window: point `--out`, or the temporary folder of the system, at a drive that has them.

On Windows the window uses its default renderer. With `--no-pictures` the step asks for the software renderer (wgpu on DirectX 12), as the workflow does. It keeps any of `PULSE_UI_FEATURES`, `WGPU_BACKEND` and `WGPU_ADAPTER_NAME` that you set yourself.

## Tests on Linux

```
python tools/ci.py full --linux
```

This needs Docker. If `docker` is missing or does not answer, the step fails.

The step runs `tools/linux_test.sh` in the image `rust:1-bookworm` with `cargo test --workspace --no-fail-fast`, without pictures. The checkout is mounted read-only. The build cache stays in the Docker volume `pulse-cargo-cache`, not in your build folder. `--jobs` also limits the processors of the container.

The container is removed when it ends. After a failure, a time limit or an interrupt the tool removes it by force.

`--linux` works with `quick` too.

## package

```
python tools/ci.py package
python tools/ci.py package --out "<build folder>/release"
```

It runs `cargo build --release -p pulse -p pulse-ui` and copies the two programs into one folder:

```
<build folder>/package/pulse-<version>-<first 7 of the commit>-<windows, linux or macos>/
```

With `--out DIR` that folder is made inside `DIR`. A folder of the same name is replaced.

`BUILD.txt` in the folder holds the version, the commit, the date of the commit, the version of `rustc` and the date of the build. It has one more line when the files on disk were not those of the commit.

The command refuses when tracked files differ from the commit, or when files that git does not track lie in folders of the repository, unless you pass `--allow-modified`. It runs no check, so run `full` first. Nothing is uploaded or published.

## The git hook

`.githooks/pre-push` runs before `git push`:

```
python tools/ci.py quick --only checkout,format,baseline
```

A failed check stops the push. The hook checks the files of your checkout, not the commits that you push. It does not compile and takes no lock.

Turn it on, once per clone:

```
git config core.hooksPath .githooks
```

Turn it off again:

```
git config --unset core.hooksPath
```

## What a local run does not cover

A local pass is not the same as a pass of the workflow.

- The result is of one computer and one system. The workflow runs its checks on Ubuntu and on Windows.
- On Windows nothing lints or tests the code that is only for Linux. `--linux` adds the tests only: no lint there, and no window.
- Without `--linux` there is nothing about Linux at all on another system.
- The window step checks the window on your system only. On Windows it uses the default renderer, and the workflow uses the software renderer.
- The workflow starts from a clean clone. A local run uses your folder, your installed tools and your build cache.
- Nothing runs by itself on a pull request. Somebody has to run it.

A local `full` run also does things the workflow does not: the pictures, the tests of the tools and the remarks about the checkout.

## Changing a check

`tools/ci_steps.py` and `.github/workflows/ci.yml` change together. A test in `tools/test_ci.py` keeps them in step.
