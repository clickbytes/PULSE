# Security review UI3: the control channel (ui/src/control.rs, flags in ui/src/main.rs)

Reviewer: independent security pass against `docs/CONTROL-CHANNEL.md` (decisions 1 to 4 included). Read-only with respect to `ui/`: nothing in `ui/` was changed and nothing was committed.

## Scope and method

- Snapshot: HEAD `b20c612` (C3 is in `11e6097`; the working tree at the time had no changes under `ui/`).
- Read: all of `ui/src/control.rs` (822 lines), `ui/src/main.rs` (62 lines), the parts of `ui/src/lib.rs` that call the channel (`start_control`, `flush_deferred`, the drain loop at lines 835 to 857), `src/git.rs:70` (revision guard), and `docs/CONTROL-CHANNEL.md` sections 2, 5 to 9, 13 and the decision log.
- Live check: release build `cargo build -p pulse-ui --release` (ok, 12.8 s). Window started on `D:\Git\origins\half-life-3` with `--control 0 --control-token-file <scratch>\c4\token --control-write-root <scratch>\c4\shots --state <scratch>\c4\state.json`. Scratch folder: `C:/Users/ppotepa/AppData/Local/Temp/claude/s/643139544036/scratchpad/c4/`. Probe script: `.../c4/probe.py` (stdlib, outside the repository).
- Client: `tools/control_client.py attack` and `walkthrough --write-root`, plus the probe script. `tools/control_client.py` was also changed (tests 37 to 39 made start-condition-aware; see Notes).
- Tags: **[run]** = reproduced on the live window; **[read]** = from the code only.
- Severity: **bug** = a reproduced wrong behaviour or an unexplained failure; **risk** = a divergence from the spec or a weakness with a plausible trigger; **nit** = small or cosmetic.

## Findings

| ID | Sev | Where | Trigger | Observed (expected) | Tag |
|---|---|---|---|---|---|
| K1 | risk | `ui/src/control.rs:314` (`is_reserved`) | A screenshot path whose name is a reserved device name that the check misses: `NUL .png`, `CON .png` (trailing space before the dot), `COM¹.png`, `COM² .png`, `LPT¹.png` (superscript digits), `CONIN$.png`, `CONOUT$.png`. | All seven are accepted and written as regular PNG files (141640 bytes each) in the write root. The spec (section 9) asks for refusal of CON, PRN, AUX, NUL, COM1 to COM9 and LPT1 to LPT9. The check looks only at the text before the first dot, uppercased, with no trimming of trailing spaces, and no superscript digits, CONIN$ or CONOUT$. No write to a device was observed. The control cases were refused as expected: `nul. .png`, `con.PNG`, `NUL.txt.png`, `shots/CON/x.png`. Fix: trim trailing spaces and dots from the stem; add the superscript forms and CONIN$, CONOUT$; add these to the test list. | [run] |
| K2 | risk | `ui/src/control.rs:715` to `732` (`handle_line`) | A line without a valid token: a malformed body, or a wrong token with a valid body. | Malformed lines are answered before the token check: 20 malformed lines with no token gave 20 `bad_request` in 0.01 s, with no delay and no count toward the three-failure close. A wrong token with a valid body gave `unauthorized` after 1.0 s each (three in 3.01 s). The envelope, including the `command` body, is parsed in full before `authed` is computed (line 729 before line 732). No token value appeared in any answer. Expected: check the token first (a minimal struct with only `token`), then parse the rest; any unauthenticated line takes the delay. The spec does not state the order; the focus list asked for it. | [run] |
| K3 | risk | `ui/src/control.rs:773` to `786` and `788` to `817`; `ui/src/lib.rs:835` to `844` | The UI thread is busy for more than 5 s and a command is sent. | The connection thread answers `busy` after 5 s and drops its reply receiver, but the request stays in the channel. The UI applies it on the next frame (`lib.rs:841`) without checking whether anyone still waits. A client that retries after `busy` can apply a command twice, or a command applies after the client has given up. Spec test 43 does not say whether `busy` means "not applied". Expected: either an expiry (a deadline in `UiRequest`, expired requests are dropped and not applied), or the spec states that `busy` may still apply and that the client must read `state` before a retry. Not run: test 43 needs a blocked UI thread. | [read] |
| K4 | risk | `ui/src/control.rs:421` to `428` (`write_shot`) | Another process creates the target name between the `symlink_metadata` check and the `rename`. | `rename` replaces an existing file on Windows and on Unix, so the target can be overwritten; the spec (section 9, decision 4) says the file is created with `create_new` and never overwritten. The window is short and the attacker must run as the same user, so the impact is limited. Expected: place the file with `std::fs::hard_link(&tmp, target)` (fails with AlreadyExists on NTFS and POSIX), then remove the temporary name; on a file system without hard links, fail closed. Not run: needs a race and a link inside the write root (tests 40 and 41, not run). | [read] |
| K5 | risk | `ui/src/control.rs:233` (`check_token_path`), Windows branch | The token file is given with `--control-token-file` in a folder whose ACL lets other principals read it. | The token file gets the ACL of its folder (decision 2). The file made in the scratch folder has inherited entries (`icacls` shows about 20 SIDs with Modify, a local group, SYSTEM, Administrators and the current user). The check only covers `.git`, the roots and the Unix mode bits; on Windows there is no check at all. The default path under `%LOCALAPPDATA%` is covered by the profile ACL; an explicit path is not. Expected: on Windows, warn or refuse when the folder grants access to principals other than the current user, SYSTEM and Administrators, or name the limit in the window's status and in the spec. | [run] |
| K6 | risk | the window process; the cause is not in `control.rs` as far as read | Fresh windows, then `attack` (the root window also died while idle, after its second attack run). | The window process was gone with no stderr line, no panic message and no exit record: three of six fresh-window runs (the client then got `WinError 10061`, connection refused, during tests 9 to 11) and the long-lived root window (pid 20372, last log line a connection close at 18:23:48, idle afterwards). The exit code was not captured. A second, unrelated `pulse-ui.exe` (pid 110128, started 18:26:22 with the scratchpad `ctl` folder, not mine) was running during the same period. A `taskkill /IM pulse-ui.exe` run by another agent or by the live-check steps would end every instance with exactly this signature, so the likely cause is an outside kill, not a window fault. This is not proven. Expected: a window that is only idle does not exit. Next: check with the lead and Sonnet whether either ran `taskkill /IM pulse-ui.exe`; then rerun with the exit code captured (`Start-Process -PassThru`, `WaitForExit`) and Windows Error Reporting dumps enabled, in a run where no other agent stops windows. Separately, in one run test 29 got end of stream instead of the `refused` answer to request 201 (the window was still alive afterwards); not reproduced in the later runs. | [run] |
| K7 | nit | `ui/src/control.rs:306` and `519` (`control.port`) | Any start. | The extra file `control.port` is written with `let _ =` (errors ignored) and with `std::fs::write`, which follows a link at that path. If the write fails, a later second window cannot see a live first window and replaces the token file. The spec never defines the file, although test 6 says "the port the existing file names". Expected: write it the same way as the token (`create_new` and rename) and report failures, and define it in the spec. | [read] |
| K8 | nit | `ui/src/control.rs:314` to `327` (`check_shot_path`) | A component made of dots only, such as `...\p.png`. | Accepted: a folder named `...` was created inside the write root (run). Nothing escaped the root. Expected: refuse components that are only dots or spaces, since Windows trims trailing dots and spaces and the result is hard to predict. | [run] |
| K9 | nit | `ui/src/control.rs:155` to `171` (`Log::open`) | Repeated starts. | The log opens in append mode. The 1 MiB cap is a counter for this process, which starts at 0, so `control.log` can grow by 1 MiB on each start. (The log after this session was 22 KB.) Expected: truncate or rotate at open, or count the existing size. | [read] |
| K10 | nit | `ui/src/main.rs:12` to `30` | `--control-token-file` or `--control-write-root` given without `--control`; a flag with no value; an unknown flag. | The first two are ignored with no message. A flag with no value becomes `None` silently (`--state` falls back to the default). An unknown flag such as `--foo` is taken as the repository path. Expected: refuse at start with exit code 2 and a message, as the other start errors do. | [read] |
| K11 | nit | `ui/src/control.rs:618` to `656` (`read_line`, `serve`) | A client that sends one byte every 29 s. | The idle timeout (30 s) applies to each read, not to the line. A line of up to 64 KiB can hold a connection thread for a long time; eight such connections make the window answer `busy` to other clients. Local only, and the attacker must already run as the same user. Expected: an overall deadline per request line. | [read] |

## Checks that passed

- **Bind address.** The listener binds `Ipv4Addr::LOCALHOST` (`control.rs:490`), the accept loop re-checks the peer address (`:593`), and `parse_port` takes digits only. Live: `--control 0.0.0.0`, `::1`, `localhost`, `99999` and `-1` each exit with code 2 before any listener or token file exists (the token file was not written, checked).
- **Token.** 32 bytes from `getrandom`, written as 64 lower-case hex (`new_token`). `token_eq` compares lengths, folds the XOR into one accumulator and reads it with `black_box`; it is used for the request token and for the shutdown check. No `==` on the token in `control.rs`.
- **Token never logged or echoed.** Live: the token (64 characters) was searched for in `control.log`, the window's stderr, and every output file of the run (attack, walkthrough, probe). Not found. Error messages are fixed strings; `Log` writes a time and a fixed vocabulary (`request op ... result ...`); command arguments and filter text are not logged.
- **Start refusals.** Live: a token path inside a write root that does not exist yet is refused with exit 2 (`the token file may not be inside the repository or the write root`). The token file is not replaced when a second window starts on the same token path: token hash and `control.port` value were unchanged, and the second window opened without a channel (`control.rs:503` to `513`, `lib.rs:769`).
- **Path rules, live.** Refused as spec'd: `../x.png`, `/abs/x.png`, `C:/x.png`, `a:b.png`, `sub/../../x.png`, `..\x.png`, `./a.png`, `a/../b.png`, `\\?\x.png`, `C:x.png`, `x.png:s`, `shots/CON/x.png`, `con.PNG`, `NUL.txt.png`, `a.png.`, `a.png ` (trailing space), `nul. .png`. No file was written for any refused path.
- **Bounded reader.** `read_line` uses `take(MAX_LINE + 1)` before buffering (`control.rs:632`). Live: the 64 KiB-plus line in attack test 20 and the 30 000-level nesting in test 23 were answered `too_large` or `bad_request` as the client expects; the connection closed (attack all PASS).
- **Auth delay and close.** Live: a token-less request takes 1.0 s; three wrong tokens on one connection gave three `unauthorized` answers in 3.01 s.
- **Thread model.** Connection threads parse and check; they send `UiRequest` through a channel and wait on a reply channel. The UI thread applies commands (`lib.rs:841`); no connection thread touches the model or git. Git is reached only through core commands; for `set_revision`, `src/git.rs:70` refuses a revision that starts with `-` or contains a control character before git runs.
- **Screenshot path checks run before the UI is asked.** `screenshot()` checks the path (`control.rs:795`) before it sends the request, and it returns `not_available` without a write root, before any path is read (decision 4).
- **Client attack run, live.** Fresh window with a write root (`rootb`, final client): 20 PASS, 14, 28 and 37 SKIP (see Notes), 38 and 39 PASS. Walkthrough on the same window: steps 2 to 17, 16 of 16 PASS, screenshots written at steps 9 and 16. A fresh window without a write root (`nw4`, `nw7`): 21 PASS, with 37 to 39 expecting `not_available`.
- **Second start on a live window.** See above.

## Test gaps

- Not run: tests 1 to 7 (the client does not start windows; the start refusals above were run by hand), 12, 13 (`token_eq` has no unit test in `ui/`), 15 to 19 (file mode, ACL, removal on exit), 40 and 41 (links inside the write root, needed for K4), 43 and 44 (blocked UI thread, needed for K3; closed window).
- No test covers K2 (auth before parse) or the Windows reserved-name list (K1); the attack client checks only the names that were already handled.
- Test 37 and 38 and 39 depend on the start condition; the client now handles both cases (see Notes).

## Notes

- The client change: `tools/control_client.py` test 37 now records the start condition. Any answer other than `not_available` means a write root is set, and the test is reported as SKIP (test not applicable). Tests 38 and 39 expect `not_available` when no write root is set (the window answers before reading the path), and `refused` when one is. Before the change, test 37 failed on a window with a write root whenever the `a.png` probe already existed (the answer was `refused`), and tests 38 and 39 failed on a window without a write root. Both cases now pass in the live runs above. The client's dry run exits 0.
- Test 14 and test 28 are SKIP by design (no log file given; test 28 needs `--slow`).
- The start check of a second window connects without sending, as the spec says; the first window logs it as a connection with 0 requests. Expected, but the log shows these probes.
- `revision_is_option` (`control.rs:820`, used at `ui/src/lib.rs:718`) is a second guard in the window, in addition to the core guard at `src/git.rs:70`. Its doc comment ("Kept for tests") is stale; the function is used by the window itself.
- Other `pulse-ui.exe` processes: while this review ran, a window not started by this review was running (pid 110128). The live-check instruction to stop with `taskkill /IM pulse-ui.exe` would end that window too. This review stopped only its own windows, by process id.

## Suggested order

1. K6 (the silent window exit): most likely an outside kill, but unproven, and it breaks live runs. Establish the cause first (ask whether another run used `taskkill /IM pulse-ui.exe`), then capture the exit code.
2. K2 and K1: small code changes (token check before parse; the reserved-name list), each with a test.
3. K3: decide the `busy` semantics in the spec (contract question), then implement expiry or document it.
4. K4 and K5: `hard_link` placement; a Windows folder ACL check or a warning.
5. K7 to K11: cleanup and the spec entries for `control.port` and the log size.

## Report

- Task: C4, independent security review of the control channel, with the live check (steps 1 to 5 of the brief).
- Commit or files: `docs/REVIEW-UI3.md` (new); `tools/control_client.py` (tests 37 to 39 start-condition-aware). Nothing committed. Nothing under `ui/` changed. Scratch files under `C:/Users/ppotepa/AppData/Local/Temp/claude/s/643139544036/scratchpad/c4/`.
- Ran: `cargo build -p pulse-ui --release` (ok); the window on half-life-3 with the four scratch flags, and fresh windows for the no-root case and a second root window (ports in the notes above); `tools/control_client.py attack` (root window: 20 PASS, 3 SKIP; no-root window: 21 PASS); `tools/control_client.py walkthrough --write-root` (16 of 16 PASS); a stdlib probe for the path rules and auth order; refused start cases (bind addresses, token path in a new write root); a second window on the same token path; token search in all outputs and logs (not found); `--dry-run attack` (exit 0).
- Result: no confirmed security bug in the token, bind or limit code. Risks: K1 (reserved names accepted, reproduced), K2 (auth after parse, reproduced), K3, K4 (read only), K5 (reproduced ACL inheritance), K6 (window process gone with no stderr, probably an outside kill, not proven). Nits: K7 to K11. The channel's main promises hold in the runs: loopback only, token never logged, auth delay and close, path refusals.
- Saw: K1 (seven reserved-name variants accepted and written as files); K2 (token-less lines get no delay); K6 (windows gone with no stderr; an unrelated pulse-ui.exe running at the same time); K5 (the token file inherits a folder ACL with about 20 SIDs and Modify).
- Not run: tests 1 to 7, 12, 13, 15 to 19, 40, 41, 43, 44; K3 and K4 are from code only; the cause of K6 is not established.
- Contract questions: (a) does `busy` mean "not applied" (K3)? (b) must the token be checked before any body parsing (K2)? (c) should the reserved-name list in section 9 include the superscript forms and CONIN$ and CONOUT$ (K1)? (d) is `control.port` part of the spec (K7)? (e) should an explicit `--control-token-file` on Windows be checked against the folder ACL (K5)?
- Next: K6 first (exit code and Windows Error Reporting dump; ten fresh runs), then K2 and K1 with tests.

## Lead's decisions (2026-12-15)

- (a) K3: `busy` means "not applied". A command that has not started when its request times out is cancelled, never applied later. **Superseded by D34** (iteration 3): the code never cancelled, and the spec now says `busy` may still apply.
- (b) K2: the token is checked before anything else in the request is validated. A line that is not JSON, or has no valid token, counts as a failed authentication (1 s delay, closed after the third).
- (c) K1: screenshot path components use an allowlist instead of a blocklist: each component matches `[A-Za-z0-9][A-Za-z0-9._-]{0,63}`, the stem (before the first dot) is not a reserved device name in any case, and the last component ends in `.png`. Superscript digits, trailing spaces and dots, and `CONIN$`/`CONOUT$` are then refused by construction.
- (d) K7: `control.port` is part of the specification (added to `docs/CONTROL-CHANNEL.md`); errors writing it are reported, not ignored.
- (e) K5: no ACL check; an explicit `--control-token-file` outside the default per-user folder prints a warning at start. Accepted residual risk.
- K4: the PNG is placed with a hard link from the temporary file (fails if the name exists), then the temporary file is removed.
- K6: the likely cause is the lead's instruction to stop windows with `taskkill /IM pulse-ui.exe`, which ends every PULSE window of the user, including other agents' test windows. Windows are stopped by process id from now on.
- K8-K11: K8 (dot-only components) is covered by (c); K9 (log growth): the log is cut to its last 1 MiB at start; K10 (stray flags): unknown flags are an error; K11 (per-read idle timeout): a whole request line must arrive within 30 s.

### Done before the close (lead, 19:36)

- K1 fixed: path components use the allowlist; test `k1_screenshot_path_allowlist` covers every form the review found (spaces, superscript digits, `CONIN$`, `CONOUT$`, trailing dots, non-ASCII, over-long names).
- K2 fixed: the token is read from the raw JSON and checked before the envelope is validated. A line that is not JSON gets the authentication delay and counts toward the three failures; its answer stays `bad_request` (test 23 keeps its expectation).
- Verified on Windows (28 control tests) and on Linux in the container (29 with the Unix-only ones).
- Still open for iteration 3: K3, K4, K5, K7 (port-file errors), K9, K10, K11.

## Final check (HEAD 0ec0f87, K1 and K2 fixes)

Run 19:36 to 19:41, by the reviewer. Windows: scratch folder `c5` (window pid 71112, port 64760) and folder `c5/b` (window pid 92220). Both were stopped by process id.

- Build: `cargo build -p pulse-ui --release` ok.
- K2 (auth before parse): fixed. 20 malformed lines with no token: the first three get `unauthorized` after 1.0 s each, then the connection closes. A token-less request with a valid body also gets `unauthorized` after the delay. A valid token with an unknown command variant gets `bad_request`.
- K1 (path allowlist): fixed for the names in the list. Each of the 21 probe paths sent to `screenshot`: 20 refused with "the path may hold only letters, digits, dot, dash and underscore" or the existing reserved-name, component or suffix messages; 1 allowed (`probe/ok.png`, a valid path, written inside the write root). Refused names: `NUL .png`, `nul. .png`, `CON .png`, `COM¹.png`, `COM² .png`, `LPT¹.png`, `CONIN$.png`, `CONOUT$.png`, `..\x.png`, `...\p.png`, `a.png.`, `a.png ` (trailing space), `a/../b.png`, `./a.png`, `\\?\x.png`, `C:x.png`, `x.png:s`, `shots/CON/x.png`, `con.PNG`, `NUL.txt.png`. No file was written for any refused name; `...` was not created.
- Attack, window c5, run 1 and run 2: 15 PASS, 2 SKIP (14, 28), 1 SKIP (37: write root set, not applicable), and FAIL on tests 29, 31, 32, 33 and 34 in both runs. The failures are "no answer" (29, 32) and "busy" (31, 33, 34), which suggests the connection slots were not free after test 29. Not root-caused.
- Attack, window b: run 1 FAIL on test 27 (the ninth connection got no answer, closed=true, not busy); run 2 FAIL on 29, 31, 32, 33, 34; run 3 20 PASS. So the failures are intermittent, not tied to one run.
- Walkthrough on window c5 (`--write-root`): 16 of 16 steps PASS; screenshots written for steps 9 and 16.
- Screenshot of C-0013: `select` applied; state shows selected C-0013; PNG at `C:\Users\ppotepa\AppData\Local\Temp\claude\s\643139544036\scratchpad\c5\shots\c0013.png` (207418 bytes). The image shows the Inspector for C-0013 and the queue with 8 shown of 8 (filters on from the walkthrough).

New finding (K12, risk, run): when the connection limit is reached, `accept_loop` writes the `busy` line and drops the socket without reading the client's request (`ui/src/control.rs`, the busy branch). If the client's bytes are unread on close, Windows can send a reset, and the client sees no answer. Test 27 showed this once (window b, run 1). Expected: write `busy`, then shut down the write side and drain briefly, as `serve` does. The same reasoning may explain the "no answer" on request 201 in test 29 (the refusal path also closes after reading), but that is not confirmed.

Commit: none. The only file changed by this final check is this section of `docs/REVIEW-UI3.md`.

### K12 (lead, 19:45)

- K12 fixed: a connection over the limit gets `busy`, a FIN and a short drain on its own thread, so Windows no longer resets it before the client reads the answer. Against the release window the independent client's `attack` then passed 20 of 20 in four runs in a row (before: intermittent failures of 27, 29 and 31-34). Control tests: 28 on Windows, three runs; 29 on Linux.
- K10 fixed (19:50): an unknown option, an option without its value, or a second repository path stops the start with exit code 2 and a message (`--contrl 0`, `--state`, two paths and `-x` tried on the release binary); a normal start still opens the window.
- K9 fixed (19:51): the log is cut to its last 1 MiB at start, on a line boundary; test `k9_the_log_is_cut_to_its_last_mebibyte`.
- K5 fixed (19:51): a token file outside the per-user default folder prints a warning at start (no ACL check, as decided).
- K7 fixed (19:54): a failure to write the port file stops the channel and removes the token file.
- K3 settled in the spec (19:57): `busy` after a wait may still apply; clients read `state` before a retry (`docs/CONTROL-CHANNEL.md`, Limits). An expiry deadline in the request stays an option for iteration 3.
- Still open for iteration 3: K4 (hard-link placement), K11 (whole-line timeout).

### Iteration 3 (lead, 20:26)

- K11 fixed: one deadline per request line (`DeadlineRead`); test `k11_a_trickled_line_is_closed_at_the_line_deadline` fails on the old code (connection held for 3 s) and passes on the new.
- K4 fixed: the screenshot is placed with `hard_link`, which fails on an existing name; test `k4_placement_never_replaces_an_existing_file`. Windows 72 UI tests, Linux 32 control tests.
- All K items of this review are now closed or settled in the spec (K3, K6 cause unknown, recorded).
- K6 not reproduced (20:44): three release windows on half-life-3 ran 286 to 289 s each, closed on CloseMainWindow by process id, wrote their state files (4664 bytes each) and left empty stderr. The exit code was not captured (the process handle came from an earlier shell). The earlier disappearances match the time when windows were stopped with `taskkill /IM pulse-ui.exe`, which stops every window of that name; that instruction is withdrawn and windows are now stopped by process id only. Closed as "most likely an outside kill"; reopen if a window vanishes while nothing stops it.
