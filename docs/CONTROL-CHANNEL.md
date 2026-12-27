# Control channel (C3): threat model and test list

Status: proposed, not implemented. Task C3 in section 11 of `docs/PLAN-IT2.md`. The channel is off by default. Nothing in this document is committed to code yet; the lead records the decision (D24) when accepted.

Sources: section 1.9 and section 9 of `docs/PLAN-IT2.md`, and the design inputs in the task message (token file with mode 0600, read and write roots). Section 1.9 does not say how PhotoCraft's protocol is built, so the PhotoCraft details here are the task's description, not checked against PhotoCraft's code. Nothing here copies PhotoCraft code (D22).

## 1. Scope

In scope: a single user on a Windows 10 workstation (CI runs Linux too, and the channel must behave the same way there), with the window running under that user's account.

Assets:

- research content shown in the window: record titles, statements, fields, evidence lists;
- the state file (saved selection, revision, filter, layout, frozen snapshots);
- the screen, which can show research content in a screenshot;
- the token itself.

Out of scope: a local administrator (who can read any file and any process memory), and kernel or hardware attacks. A process running as the same user is covered in section 3; it is accepted, not defended against.

## 2. What each request can do

| Operation | Reads | Writes | Notes |
|---|---|---|---|
| `state` | the UiState and the visible rows of the queue, Inspector and Evidence | nothing | Returns research text; token required. |
| `open`, `show` (new frame only) | nothing further | the open pages, the panels shown and the list of keys; pages and panels are saved in the state file on the next save | Fixed names and a checked record id only; no path. |
| `command` | the repository through git (for `set_revision` and `capture`) | UiState in memory; for `capture`, one snapshot in the state file; for `reset_layout`, the saved layout on the next save | Accepts the `pulse::command::Command` variants only. |
| `screenshot` | the window | one PNG file under the write root | Refused unless a write root is set at start. |

Roots:

- Read root: the repository the window was started with. No request can change it, and no request names a path to read.
- Write root: the directory given by `--control-write-root <dir>` at start. Screenshots are written only inside it. With no write root, `screenshot` is refused.
- State file: the path given at start (`--state`, or the default). Requests cannot name a path, so `capture` writes only there.
- No operation takes a repository path, a state path, a token path or any other file path as input. Adding such an operation needs a new threat review before it is merged.

## 3. Who can connect and what they can do

| Actor | Can reach | Can do | Control |
|---|---|---|---|
| Another local user | the loopback port (Windows does not isolate loopback between accounts) | connect, send bytes, try tokens, use connections | cannot read the token file (its ACL is owner only, section 7); tokens are 256 bits; the connection and request limits (section 8) stop flooding |
| A browser page on this machine, by a POST or a fetch, or by DNS rebinding (the page's host name resolves to 127.0.0.1 after the page loads) | the loopback port | a browser can send only HTTP requests; it cannot send a raw line-delimited byte stream | the first line of an HTTP request is not a JSON object, so it is refused (section 8); with no HTTP transport, rebinding gives the page no way to make a valid request, and without the token it reads nothing |
| Another process of the same user | the loopback port and the token file | everything the user can do, including reading the repositories and the state file directly | accepted: such a process already has the same reach without the channel; the token separates other users and browsers, not this process |
| A local administrator | everything | everything | out of scope |
| A remote machine | nothing | nothing | bind to 127.0.0.1 only, so a remote peer cannot connect |

If a future transport is HTTP or WebSocket, it needs its own review, with Host and Origin checks and tests for both. C3 is a raw line protocol and has neither.

## 4. Bind address and port

- The bind address is `127.0.0.1`, fixed in code. The option takes a port number and nothing else. Any host text (`0.0.0.0`, an address, `localhost`, an IPv6 address, a name) is refused at start with exit code 2, before any window or listener exists. Names are never resolved.
- Port `0` is allowed: the operating system picks a free port, and the window writes the chosen port into the token file.
- The listener binds before the token file is written. If the bind fails, no token file is written.
- Each accepted peer is checked: its address must be `127.0.0.1`. Anything else is closed at once. This is a second check on top of the bind.
- Not verified here: whether `std::net::TcpListener::bind` on Windows sets `SO_REUSEADDR`, which would let a second bind take a port a live listener holds. Test 5 must confirm that a second bind fails on Windows, and the channel must refuse to start if it does not.

## 5. Two windows that want the same port

Two cases.

- Same port: the second window's bind fails. It opens without a control channel and says so in the status bar ("control port N is in use; this window has no control channel"). It does not touch the token file, so the first window's token keeps working. Test 5.
- Different ports, same token path: before writing the token file, the window reads the port the existing file names and tries to connect to it (without sending anything). If the connection succeeds, another control channel is live, and the second window refuses to replace the file. If the connection is refused, the file is stale (a crashed window), and it is replaced. Test 6 and test 7.

A stale file from a crash is never trusted for authentication. The next start writes a new token, so the old one stops working as soon as the new window is up.

## 6. The token

- Length: 32 bytes from the operating system's random source, written as 64 lower-case hex characters. A new token is made for every start and is never reused.
- Random source. Standard library has no documented random source for secrets. `std::collections::hash_map::RandomState` is seeded from the operating system but is not documented for this use, so it must not be used. Two options:
  - (a) a documented dependency, the `getrandom` crate (small, widely used; Unix uses `getrandom(2)` or `/dev/urandom`, Windows uses `BCryptGenRandom`). AGENTS.md asks for a note on each dependency choice; this would need a row in the decision log.
  - (b) no new dependency: a small module with one `extern "system"` call to `BCryptGenRandom` on Windows and a read of `/dev/urandom` on Unix. This adds the first `unsafe` block in the window crate, so it needs its own review and a test.
  Recommendation: (a). The owner decides; the decision is recorded before code is written.
- Comparison: a constant-time function `token_eq(a, b)`. It compares lengths first (the length is always 64 and is not secret), then folds the XOR of all bytes into one accumulator and reads it with `std::hint::black_box`. No `==` on tokens anywhere; a grep check in review. The token is never logged, never put in an error message, never put in a URL or query string.
- Transport: a field `"token"` in the JSON envelope of every request. Cleartext on loopback. A local administrator can read it; that is out of scope.

## 7. The token file

Unix (Linux CI, macOS):

- Create with `OpenOptions::new().write(true).create_new(true).mode(0o600)`. `create_new` refuses a file or a symbolic link that is already there, so a planted link is not followed.
- Write the token to a temporary name in the same directory, fsync it, and rename it over the target. The rename replaces a link at the target instead of following it.
- Check the mode after creation (`0o600` exactly); if it differs, delete the file and refuse.
- Refuse a token path whose parent directory is writable by others (mode with the group or other write bit, and no sticky bit).

Windows (the Windows equivalent of 0600 is an access control list that grants only the current user). The standard library cannot set an access control list, and `std::fs::Permissions` only controls the read-only attribute, which is not a permission. Approximation with the standard library:

1. Write the file in `%LOCALAPPDATA%\pulse\` by default. The folder inherits the profile's permissions (the user, SYSTEM, Administrators), not other users.
2. Run `%SystemRoot%\System32\icacls.exe` by its absolute path (not a `PATH` lookup), through `std::process::Command`: `icacls <file> /inheritance:r /grant:r <DOMAIN>\<USER>:F`. Removing inherited entries leaves only the listed principals.
3. Run `icacls <file>` again and parse its output. The only principal named must be the current user (SYSTEM and Administrators are removed by `/inheritance:r` and must not appear). If the output does not match, delete the file and refuse control (fail closed).
4. Create the file with `create_new` in the same way as on Unix, and use the temporary file and rename pattern.

Other rules, both platforms:

- The token path must not be inside a git working tree (any ancestor folder with a `.git` entry) and must not be inside the read root or the write root. A token file in a repository can be committed. The check refuses the start (test 3).
- The file is removed on clean exit only if its content is still this window's token, so a successor's file is not deleted (test 18).

## 8. Framing and limits

- One JSON object per line, UTF-8, ended by LF (CR LF is accepted). One request per line, one response per line, in the same order.
- Line limit: 64 KiB including the terminator. The reader reads through a bounded reader and refuses before it buffers more. A longer line gets `too_large` and the connection is closed.
- Depth: serde_json refuses nesting beyond its recursion limit (128); the 64 KiB line limit bounds the rest. Test 23.
- Unknown fields are refused (`deny_unknown_fields` on the envelope and the body). Test 24.
- Connections: at most 8 at once (the 9th gets `busy` and is closed); at most 200 requests per connection (the 201st gets `refused` and the connection is closed); a whole request line must arrive within 30 s of the previous answer (one deadline per line, not per read); write timeout 5 s.
- A request waits for the window at most 5 s; after that it gets `busy`.
- `busy` after a wait does not mean "not applied" (REVIEW-UI3 K3): the request stays queued and the window may still apply it on its next frame. A client that wants to retry a `command` after `busy` reads `state` first and retries only if the command's effect is not there. A `busy` for a ninth connection is different: that request was never read and is not applied.
- `state` is answered only once the views match the state (after a command that reloads them, such as a revision change, the worker must finish first). On a slow machine that can take longer than the 5 s, so a `state` after such a command can answer `busy` although nothing is wrong. `state` only reads, so a client repeats it while it answers `busy`, with a short pause, for a bounded time (`tools/control_client.py` repeats for at most 60 s). A `command` is never repeated blindly (see above).
- HTTP-looking input: a first line that is not a JSON object is `bad_request`, and the connection is closed. Test 21 and test 22.
- Failed authentication: `unauthorized` after a 1 s delay; the connection is closed after the third failure on it.

Envelope:

- `{"token": "<64 hex>", "op": "state"}`
- `{"token": "<64 hex>", "op": "command", "command": {"command": "select", "arg": "C-0013"}}` (the `pulse::command::Command` serde form: tag `command`, content `arg`)
- `{"token": "<64 hex>", "op": "screenshot", "path": "shots/a.png"}`
- `{"token": "<64 hex>", "op": "open", "target": {"record": "C-0013"}}` (also `{"relations": "C-0013"}` and `{"page": "help"}`)
- `{"token": "<64 hex>", "op": "show", "panel": "history"}`

Responses:

- `{"ok": true, "result": ...}`
- `{"ok": false, "error": KIND, "message": TEXT}`, with KIND one of `bad_request`, `unauthorized`, `too_large`, `refused`, `busy`, `not_available`.

Messages never contain the token, the state path, an absolute path, or the text of a record.

## 9. Rules for each operation

- `command`: any `Command` variant is accepted. `set_revision` with a value that starts with `-` is refused before git is called, so no option can reach `git rev-parse`. Selection of an unknown id is allowed (it shows "absent"); the core refuses ids with whitespace. `capture` writes only to the state file given at start; a request that contains a `path` field is `bad_request`.
- `screenshot`: the path must be relative, with normal components only (no `..`, no root, no drive prefix, no `:` which would name an alternate data stream on Windows, no reserved Windows device names such as CON, PRN, AUX, NUL, COM1 to COM9, LPT1 to LPT9). It must end in `.png` (case-insensitive). No component that already exists may be a symbolic link or a Windows reparse point (junctions included). The file is created with `create_new` (no overwrite). The PNG is written to a temporary name in the same folder and placed with a hard link, which fails if the name exists (unlike a rename, it cannot replace a file created after the checks); the temporary name is then removed. A file system without hard links (FAT, exFAT and some network shares) refuses the screenshot with "cannot place the file": choose a write root on NTFS, ext4, APFS or a similar file system (REVIEW-CLOSE1 CL1-7). The PNG is at most 8 MiB. The response has the relative path only.
- `state`: returns the UiState (which includes the repository path) and the visible rows. It does not return the token, the state file path, or any file path other than the repository path. With the new frame on it also returns `window` (below); with it off the answer has no such key.
- `open` and `show` work only with the new frame (`PULSE_NEW_FRAME=1`) over a repository. Both answer `{"applied": true}`.
  - `open`: `target` is an object with exactly one key. `record` opens the record's page, or brings its tab forward; `relations` opens the relations page for that record; `page` takes only `"help"` and shows the list of keys, as F1 does. Opening a record or the relations closes the list of keys. A record id is 1 to 64 printable ASCII characters without spaces.
  - `show`: `panel` is `"records"`, `"queue"`, `"history"` or `"details"`. It shows the panel and never hides one.
- `window`, in the answer to `state`:
  - `face`: always `"repository"` (the other view refuses `state`).
  - `narrow`: the window shows one place at a time.
  - `places`: `left`, `bottom` and `right`, each `{"panel": NAME, "open": BOOL}`; `open` means on screen now.
  - `tabs`: the open pages, each `{"record": ID}` or `{"page": "relations"}`; `active` is the one in front, or `null`.
  - `relations_of`: the record the relations page is pinned to, or `null` when it follows the selection.
  - `help`: the list of keys is shown.

Refusals of `open` and `show`:

| When | Kind | Message |
|---|---|---|
| `target` is not an object with exactly one known key, or names an unknown page | `bad_request` | unknown target |
| a record id is not text, is empty, is longer than 64 or holds another character | `bad_request` | not a record id |
| `panel` is not one of the four names | `bad_request` | unknown panel |
| the field is missing, or another listed field is there too | `bad_request` | the fields do not fit the op |
| a field that is not listed; `target` or `panel` on any other operation | `bad_request` | malformed request |
| the other view is shown | `not_available` | repository controls are inactive in solution view |
| the new frame is off | `not_available` | this needs the new frame |
| no repository is open | `refused` | no repository is open |

Known limits:

- A well-formed id that names no record is accepted, as `select` accepts it; its page says that the record cannot be shown.
- `open` adds a tab for each new id. Nothing in the channel closes a tab, and the tabs are saved in the state file.

## 10. Logging

Logged:

- the port the channel listens on, and the token file path (never its content);
- each connection's open and close, with the peer port and the counts of requests and failures;
- each request's operation name and outcome kind (`ok`, `unauthorized`, `bad_request`, `refused`, `busy`, `too_large`, `not_available`);
- each failed authentication, with the peer port;
- each start refusal, with its reason.

Never logged: the token (the value, its length, a prefix); envelope bodies; command arguments (a typed revision or filter text can name research records); state content and record text; screenshot bytes; the raw request lines.

Timing lines (always on, CI-LINUX-FLAKES): the window also writes these to the same destination. They hold an operation name, and for a command only its variant name (`command set_revision`), never an argument, token or record text. The threshold is 500 ms; `PULSE_SLOW_FRAME_MS=<ms>` changes it and `0` turns all these lines off, the close-request line included. The cost is two clock reads and two short locks per frame (one pair at the start of the frame, one at its end).

What is timed: only the window's `ui` call. Tessellation, painting and the buffer swap run after it and are not timed, so a frame that is slow there shows in no `slow frame` line. Such a stall shows only indirectly, as a request that `waited` or went `busy` with "the window never took it" while no `slow frame` line explains it. Gaps between frames are not logged.

- `slow frame N ms; control: <op> <t> ms before it, ...`: one call of the window's `ui` took at least the threshold; the ops listed are those the window took in that frame or in the 10 s before it (at most the last 16 are remembered, so a burst of more than 16 commands lists only the newest), or "no control command in or just before it".
- `request <op> waited N ms before the window took it; ...`: the window did not run a frame for that long after the request was queued. The line says whether the UI thread was inside one frame (and for how long) or between frames, and how long the last frame took.
- `request <op> busy after N ms; ...`: the answer did not come within `request_wait`. The line says either "the window never took it" (the UI thread did not reach it: a stalled frame or no frame) or "the window took it after N ms and had not answered (views still loading)" (a `state` held until the worker finishes, see section 8; a screenshot that is taken but not delivered says "the screenshot was not delivered" instead), plus the same UI-thread facts.
- `the window system asked the window to close (last frame took N ms)`: a close request reached the window (a click on the close button, `CloseMainWindow`, `taskkill` without `/f`). A window that closes with no such line was ended another way (a crash, or `Stop-Process`).

Destination: stderr when a console is attached. The GUI build has no console, so it writes to `control.log` beside the token file, and stops writing after 1 MiB. Test 14 checks that the token is absent from the log.

## 11. Thread model

The connection threads never touch the model or git. Each one parses its request and sends it with a reply channel to the UI thread. The UI applies it in the next frame and sends the answer back. A request not answered in 5 s gets `busy`. `state` reads a snapshot the UI publishes each frame, so it does not wait on git. This fits the non-blocking window of task C2.

## 12. Residual risks (accepted, and why)

- A same-user process can read the token and act as the user. It already can read the repositories and the state file, so the channel adds no new reach for it.
- The token is cleartext on loopback. A local administrator can read it. Out of scope.
- Port squatting before the window starts: a process of another user cannot bind a port that a live window holds. If it takes the port first, a client that connects to that port would send its token to the squatter. Agents must read the port from the token file the window wrote after binding, and check that the file is newer than their last run. This is not solved in C3; it is documented for the agent author.
- A stale token file stays after a crash until the next start. It is useless once the next start writes a new token, but a squatter could accept connections on the stale port until then.
- On Windows there is no permission step (decision 2 below, D35): the default folder `%LOCALAPPDATA%\pulse\control\` inherits an access list limited to the user, SYSTEM and administrators; a token file elsewhere gets a warning at start. (Iteration 3: this line said that the channel depends on `icacls`, which contradicted decision 2 and the code.)

## 13. Tests C3 must pass

Each line is: input, then the expected refusal or answer. Tests run in the window crate (`ui/tests/control.rs`), with a short timeout and a fixed token where the test needs one. Scratch repositories only.

Start and bind:

1. `--control 0.0.0.0:7000`, `--control 192.168.1.5`, `--control localhost` and `--control ::1` → start refused, exit code 2, no listener, no token file.
2. `--control 7000` without `--control-token-file` → start refused, exit code 2.
3. `--control 7000 --control-token-file <path inside a git working tree>` → start refused, nothing written.
4. `--control 0` → a listener on `127.0.0.1` with a port chosen by the system; the token file names that port; the listener's local address is `127.0.0.1`.
5. Port already held by a live socket, then start with `--control <that port>` → the window opens; the status bar says the port is in use; the token file is not written (its hash is unchanged); the other socket still accepts.
6. Live window A on port P with token file F; window B on port Q with the same token path F, while port P accepts connections → B refuses to replace F; A's token still answers `state`.
7. Token file F naming port P, where nothing listens on P any more → a new start replaces F; the old token gets `unauthorized`.

Authentication:

8. `{"op": "state"}` with no token → `unauthorized`; no state returned.
9. A token of 63 characters, of 65 characters, the correct token in upper case, and an empty string → `unauthorized` each.
10. `{"token": <correct>}` with no `op` → `bad_request`.
11. Three wrong tokens on one connection → the third gets `unauthorized` and the connection is closed; a fourth line on the same connection gets no answer.
12. Two starts → two tokens that differ; each is 64 lower-case hex characters.
13. `token_eq`: equal inputs → true; a one-bit change → false; different lengths → false. Review check: no `==` between tokens anywhere in `ui/src/control*`.
14. Failed and valid requests, with the token known to the test, → the captured log output does not contain the token or the filter text sent in a command.

Token file:

15. Unix: the file mode is `0600` after creation and after replacement.
16. Unix: a symbolic link planted at the token path → the link's target is not written; the link is replaced or the start is refused.
17. Windows: superseded by decision 2 and D35 (no `icacls` step). What is tested instead: a token file outside the default folder prints the warning (K5); the default folder's inherited access list is a property of Windows, not of PULSE.
18. Clean exit → the token file is removed; if the file's content has been replaced by another token before exit, it is kept.
19. Unix: the token path in a directory writable by others → start refused.

Framing and limits:

20. A line of 64 KiB plus one byte, with no LF → `too_large`; the connection is closed; the process's memory does not grow by the line length.
21. `GET / HTTP/1.1`, with its header lines → `bad_request`; the connection is closed; no command is applied.
22. `POST / HTTP/1.1` with `Host: 127.0.0.1:<port>`, `Origin: http://attacker.example` and a body that contains a valid envelope with the right token → `bad_request`; the state is unchanged.
23. A JSON array nested 100 000 levels deep → `bad_request`; no crash.
24. `{"token": <correct>, "op": "state", "extra": 1}` → `bad_request`.
25. A request ended by CR LF → answered; ended by bare LF → answered; no terminator followed by end of stream → `bad_request`.
26. A line of bytes that are not valid UTF-8 → `bad_request`; no panic.
27. Nine connections open at once → the ninth gets `busy` and is closed.
28. A connection that sends nothing for longer than the idle timeout (set to 200 ms in the test) → closed.
29. The 201st request on one connection → `refused`, and the connection is closed.

Operations:

30. `{"op": "command", "command": {"command": "select", "arg": "C-0013"}}` → `ok`; a following `state` shows `selected` as `C-0013`.
31. `{"command": "open_repo", "arg": "/etc"}` → `bad_request`; the state is unchanged.
32. `set_revision` with a commit spec of `--all` → `refused` ("unknown revision"); the revision is unchanged.
33. `set_revision` with a value starting with `-`, for example `-x` → `refused` before git is called.
34. `capture` with nothing selected → `refused` ("nothing is selected"); with a selection → `ok`, and the state file gains one snapshot; a `capture` request with a `path` field → `bad_request`.
35. `reset_layout` → `ok`; the status bar shows the layout reset message.
36. `state` → the result has the repository path and the visible rows; it has neither the token nor the state file path.

Screenshot:

37. No `--control-write-root` → `screenshot` gets `not_available`; no file is written.
38. Paths `../x.png`, `/abs/x.png`, `C:/x.png`, `a:b.png`, `sub/../../x.png` → `refused`; nothing is written outside the write root.
39. Paths `CON.png`, `shots/NUL.png`, `a.txt` → `refused`.
40. Path `shot.png` where that file already exists → `refused`; the existing file is unchanged.
41. A symbolic link (Unix) or junction (Windows) folder inside the write root that points outside it → `refused`; nothing is written outside.
42. Path `shots/a.png` → `ok`; the file starts with the PNG signature; it is at most 8 MiB; the response has the relative path only.

Reliability and shutdown:

43. A command sent while the UI thread is blocked for 6 s → `busy` after 5 s; the window answers the next frame normally after the block ends.
44. Window closed → the port refuses connections, and the token file is gone (test 18 applies).

The new frame (`open` and `show`, section 9):

45. New frame on: `open` a record, the relations and the help → `ok`; `state.window` shows the tab, the page in front and `help`. The client sends the unknown targets → `bad_request`.
46. New frame on: `show` each panel → `ok`, shown in `state.window.places`. The client sends extra, missing and misplaced fields → `bad_request`.
47. New frame off → `open` and `show` get `not_available`; `state` has no `window`. The client sends unknown panels → `bad_request`.
48. Each refusal of section 9 that a test window can reach → its kind and message; nothing moves.
49. `open` of a well-formed id that names no record → `ok`; `state.window.tabs` holds it.

The window runs (`tools/windows_window.ps1`, `tools/linux_window.sh`) do the walkthrough and the attack with the new frame off. Then they start a second window with `PULSE_NEW_FRAME=1`, a fresh state file and token folder, `open` the record `C-0013`, check that `state.window.active` names it and save `windows-frame-c0013.png` or `linux-frame-c0013.png`.

## Lead's decisions (2026-12-15, before C3 code)

1. Token randomness: the `getrandom` crate, in the window crate only. The core gains no dependency.
2. Windows: the token file goes by default into a per-user directory, `%LOCALAPPDATA%\pulse\control\`, whose inherited access list already limits it to the user, SYSTEM and administrators. No `icacls` call. On Unix the file is created with mode 0600 and its directory with 0700. An explicit `--control-token-file` elsewhere is the user's choice and is said so in `docs/CLI.md`.
3. `control.log` beside the token file is accepted. It records time, request kind, result and refusal reason, never the token or a request body.
4. Screenshots are part of C3, because they are how an agent sees the live window. A screenshot is refused unless `--control-write-root` is given, and it writes only inside that root, to a file name the window chooses.

## Protocol answers (lead, after the independent client was written)

1. The `state` result is an object with the keys `ui` (UiState), `queue` (QueueView), `inspector` (Inspector or null), `retro` (RetroView or null) and `revisions` (list of Revision), the same shapes as `pulse replay` prints. The `screenshot` result is `{"path": "<relative path under the write root>"}`.
2. Screenshots take the `path` of section 9: a relative path checked by every rule there. This replaces the phrase "a file name the window chooses" in decision 4: the window chooses nothing, it checks.
3. The token file holds the token as 64 lower-case hex characters and one LF, nothing else.
4. Test 23 uses 30 000 nesting levels, which fits under the 64 KiB line limit, and expects `bad_request` (serde_json's recursion limit). A deeper line is `too_large`, as the line limit says.

## Port file

Beside the token file the window writes `control.port`: the port number in decimal and one LF. A second window reads it to tell whether the first still listens (test 6) and replaces a stale token only when that port does not answer (test 7). Both files are removed on a clean exit; a failure to write either stops the channel from starting.

## Timing findings (2026-12-18, CI-LINUX-FLAKES)

Frame times, measured with the timing lines at a 100 ms threshold, in the real window driven by `tools/windows_window.ps1` (3 complete runs, glow, a machine shared with other agents) and by `tools/linux_window.sh` under Xvfb in Docker (3 runs, software OpenGL). Every run passed the walkthrough (16 of 16) and the attack (20 of 20).

- No call of `ui` took 100 ms or more in any of the six runs (the time outside `ui`, in tessellation, painting and presenting, is not measured; see section 10), including the first frames and walkthrough step 14 (`set_revision` to `9444f6d^`, the D37 call that reads git on the UI thread). Each run handled 263 or 264 control requests. The slowest pick-up of a request was 225 ms (Windows, idle window woken by `request_repaint`); on Xvfb none waited 100 ms.
- So the hypothesis "one frame takes over 5 s" has no support on these machines. The one `busy` that was explained before (CI-WIN-BUSY) was a `state` held while the worker reloaded the views, not a long frame; the new `busy` line tells the two cases apart, so the next CI failure will show which it is.
- Recommendation: do not move `SetRevision`'s read to the worker for this. Keep the client retry of a `busy` `state` (`call_state`, at most 60 s), which is correct because `state` only reads. If a CI log shows "the window never took it" together with a `slow frame` line over 5 s, reopen D37 with that line as the evidence. A `state` that answered at once with a `settled: false` flag, instead of waiting for the worker, would remove the wait altogether; that is a change to `ui/src/lib.rs` and the model, not made here.

Attack test 29 ("200 ok, then no answer"). The test opens one connection, sends 200 `state` requests and reads each answer, then sends a 201st and expects `refused` and a closed connection. The old report line counted the answers it had read, not the ones that were `ok`, so `200 ok` only meant 200 reads. "No answer" for the last read means the connection was closed or reset, or 10 s passed. The server code path for the 201st request never reaches the UI thread (`serve` answers `refused` itself), so a slow frame cannot cause it. The likely cause is the test before it: test 27 holds eight idle connections and the client closes them right before test 29 opens its connection. The window reaps those on its own threads; for a moment a new connection can still count as the ninth, gets `busy` and is closed (`accept_loop`, the `max_connections` check), and the 199 following requests read "no answer". The client now treats a `busy` answer to the first request of the test as that refusal and tries again on a new connection (up to 10 s), and the report line counts answers by kind (`200 ok; then refused`). This is a reading of the code, not a reproduction: three Windows and three Xvfb runs did not hit it.

Windows runs that ended early (LOCAL-WIN-RUNS). Three of the six full Windows runs started that day ended with the window gone within seconds, while other agents ran their own windows on the same machine. The log shows a normal `stopped` and no failure, and the script had sent no close. The first exited with code -1073741510 (STATUS_CONTROL_C_EXIT, a console control event); the other two with 0. For the last one the build already logged "the window system asked the window to close", so the close came from outside the window code (another process closing windows of the same program, or a console event), not from a window fault. Run scripts should close their own window by its process id only, as `windows_window.ps1` does.
