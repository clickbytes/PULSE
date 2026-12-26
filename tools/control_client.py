#!/usr/bin/env python3
"""Independent client for the PULSE window control channel (task C3).

It is built from docs/CONTROL-CHANNEL.md (sections 2, 8 and 9, and the lead's decisions) and shares
no code with the Rust crate. Standard library only.

Usage (run from the repository root):
  py -3 -B tools/control_client.py --port N --token-file F state
  py -3 -B tools/control_client.py --port N --token-file F command '{"command":"select","arg":"C-0013"}'
  py -3 -B tools/control_client.py --port N --token-file F screenshot shots/a.png
  py -3 -B tools/control_client.py --port N --token-file F walkthrough [--write-root DIR]
  py -3 -B tools/control_client.py --port N --token-file F attack [--slow] [--log-file F]

Add --dry-run to any subcommand to print the exact lines it would send. No connection is made, and
the token is printed as <TOKEN>. --timeout S sets the per-read timeout (default 10 seconds).

Exit status: 0 when no check failed, 1 when a check failed, 2 for a usage error.

SPEC GAPS are reported as FAIL with the word SPEC GAP. The document does not name the keys of the
state result, the screenshot result or the token file format; the names used here are listed in
FIELDS and must be confirmed by the lead before the walkthrough can pass.
"""
import argparse
import json
import os
import socket
import sys
import time

HOST = "127.0.0.1"
MAX_LINE = 64 * 1024  # section 8: 64 KiB including the terminator
TIMEOUT_SENTINEL = "timeout"
DRY = object()
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"

# Result keys the walkthrough reads. The SPEC (section 8) says only "UiState and visible view".
FIELDS = {
    "ui": "state.result.ui (UiState: selected, filter{only_author,only_ready,text}, revision, revision_label)",
    "queue": "state.result.queue (rows[{id,kind,status,needs,ready}], total)",
    "inspector": "state.result.inspector (id, presence, status, title, support[{id,also_supports}], rests_on_it, cited_in_prose_by)",
    "retro": "state.result.retro (withdrawn, now{status}) or null",
    "revisions": "state.result.revisions (list of {label, commit})",
    "screenshot": "result of op screenshot: path (the name the window chose, decision 4)",
}


class SpecGap(Exception):
    """A check needs a key or shape that the SPEC does not define."""


# ---------------------------------------------------------------- transport

class Link:
    def __init__(self, port, token, dry_run, timeout):
        self.port = port
        self.token = token
        self.dry = dry_run
        self.timeout = timeout

    def mask(self, text):
        return text.replace(self.token, "<TOKEN>") if self.token else text


class Conn:
    """One TCP connection to the loopback channel. In dry-run it only prints."""

    def __init__(self, link, label=""):
        self.link = link
        self.buf = b""
        self.sock = None
        self.label = label
        if link.dry:
            print(f"  connect 127.0.0.1:{link.port}  # {label}".rstrip())
        else:
            self.sock = socket.create_connection((HOST, link.port), timeout=link.timeout)

    def send(self, data, note=""):
        if self.link.dry:
            shown = self.link.mask(data.decode("utf-8", "backslashreplace"))
            shown = shown.replace("\r", "\\r").replace("\n", "\\n")
            if len(shown) > 240:
                shown = shown[:200] + f" ... [{len(data)} bytes in total]"
            suffix = f"  # {note}" if note else ""
            print(f"  send {len(data)} bytes: {shown}{suffix}")
            return
        try:
            self.sock.sendall(data)
        except OSError:
            # The server may already have answered and closed (a refusal does that); the caller
            # still reads whatever answer arrived.
            pass

    def half_close(self):
        if self.link.dry:
            print("  half-close the write side")
            return
        try:
            self.sock.shutdown(socket.SHUT_WR)
        except OSError:
            pass

    def set_timeout(self, seconds):
        if not self.link.dry:
            self.sock.settimeout(seconds)

    def recv_line(self):
        """The next line without its LF; None at end of stream; TIMEOUT_SENTINEL on timeout."""
        if self.link.dry:
            return None
        while b"\n" not in self.buf:
            try:
                chunk = self.sock.recv(65536)
            except socket.timeout:
                return TIMEOUT_SENTINEL
            except OSError:
                chunk = b""
            if not chunk:
                self.buf = b""
                return None
            self.buf += chunk
            if len(self.buf) > 2 * MAX_LINE:
                raise RuntimeError("the server sent more than the client expects on one line")
        line, _, self.buf = self.buf.partition(b"\n")
        return line.rstrip(b"\r")

    def close(self):
        if self.sock is not None:
            self.sock.close()


def line_bytes(obj):
    return json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode("utf-8") + b"\n"


def parse(raw):
    if raw is None or raw == TIMEOUT_SENTINEL:
        return None
    try:
        return json.loads(raw.decode("utf-8"))
    except (UnicodeDecodeError, ValueError):
        return {"_unparsed": raw.decode("utf-8", "backslashreplace")}


def kind_of(resp):
    if not isinstance(resp, dict):
        return "no answer"
    if resp.get("ok") is True:
        return "ok"
    if resp.get("ok") is False:
        return str(resp.get("error"))
    return "unparsed"


def envelope(link, op, **fields):
    return {"token": link.token, "op": op, **fields}


def call(link, obj, label):
    """One request on its own connection; returns the parsed answer (None in dry-run)."""
    conn = Conn(link, label)
    try:
        conn.send(line_bytes(obj), label)
        if link.dry:
            return None
        return parse(conn.recv_line())
    finally:
        conn.close()


# A `state` waits for the views to settle, so after a command that reloads them (a revision
# change on a slow runner) it can answer `busy` after the window's 5 s. `state` only reads, so
# repeating it is safe (docs/CONTROL-CHANNEL.md, "busy"). Bounded; commands are never repeated.
STATE_RETRY_SECONDS = 60.0
STATE_RETRY_PAUSE = 0.5


def call_state(link, label):
    """A `state` request that is repeated while it answers `busy`, for at most STATE_RETRY_SECONDS."""
    deadline = time.monotonic() + STATE_RETRY_SECONDS
    resp = call(link, envelope(link, "state"), label)
    while not link.dry and kind_of(resp) == "busy" and time.monotonic() < deadline:
        time.sleep(STATE_RETRY_PAUSE)
        resp = call(link, envelope(link, "state"), label + " (retry after busy)")
    return resp


def exchange(link, raw, label, wait_close=True):
    """Sends raw bytes; returns (answer, closed, first_raw). closed is None when not waited for."""
    conn = Conn(link, label)
    try:
        conn.send(raw, label)
        if link.dry:
            return None, None, None
        first = conn.recv_line()
        closed = None
        if wait_close:
            conn.set_timeout(2.0)
            closed = conn.recv_line() is None
        return parse(first), closed, first
    finally:
        conn.close()


def read_token(path):
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    stripped = text.strip()
    if stripped.startswith("{"):
        # The token file format is not fixed by the SPEC; a JSON object with "token" is accepted.
        return str(json.loads(stripped)["token"]).strip()
    for line in text.splitlines():
        if line.strip():
            return line.strip()
    raise SystemExit("token file is empty")


# ---------------------------------------------------------------- state helpers

def state_of(resp):
    if not isinstance(resp, dict) or resp.get("ok") is not True:
        raise SpecGap(f"state request answered {kind_of(resp)}")
    result = resp.get("result")
    if not isinstance(result, dict):
        raise SpecGap("state result is not an object")
    return result


def need(obj, *keys):
    cur = obj
    for k in keys:
        if not isinstance(cur, dict) or k not in cur:
            raise SpecGap(f"missing key {'.'.join(keys)} (see FIELDS)")
        cur = cur[k]
    return cur


def absent_at(presence):
    """The 'at' of an Absent presence in either serde form, or None when present."""
    if presence == "Present":
        return None
    if isinstance(presence, dict) and "Absent" in presence:
        return need(presence, "Absent", "at")
    if isinstance(presence, dict) and presence.get("state") == "absent":
        return presence.get("at")
    if presence == "Absent":
        raise SpecGap("Absent without its 'at' revision")
    raise SpecGap(f"unknown presence shape {presence!r}")


# ---------------------------------------------------------------- walkthrough

def cmd(name, arg=None):
    obj = {"command": name}
    if arg is not None:
        obj["arg"] = arg
    return obj


PRE_STATE = "state before the walkthrough: nothing selected"

WALK_HL3 = "Q-0001 Q-0002 Q-0004 Q-0006 Q-0009 T-0001 T-0004 T-0005 T-0006 T-0007 T-0008"


def check_2(s):
    q = need(s, "queue")
    return len(q["rows"]) == 11 and q["total"] == 11, f"{len(q['rows'])} shown of {q['total']}"


def check_3(s):
    ids = [r["id"] for r in need(s, "queue", "rows")]
    sel = need(s, "ui", "selected")
    return sel == "Q-0001" and ids[0] == "Q-0001", f"selected {sel}, first row {ids[0]}"


def check_4(s):
    q = need(s, "queue")
    ids = sorted(r["id"] for r in q["rows"])
    ok = need(s, "ui", "filter", "only_author") is True and ids == ["Q-0001", "T-0001"]
    return ok and q["total"] == 11, f"{len(ids)} shown of {q['total']}: {ids}"


def check_5(s):
    q = need(s, "queue")
    ok = need(s, "ui", "filter", "only_author") is False and len(q["rows"]) == 11
    return ok, f"{len(q['rows'])} shown of {q['total']}"


def check_6(s):
    q = need(s, "queue")
    ok = need(s, "ui", "filter", "only_ready") is True and len(q["rows"]) == 11
    return ok, f"ready filter on, {len(q['rows'])} shown (the words 'ready only' are UI text, not in the state)"


def check_7(s):
    q = need(s, "queue")
    sel = need(s, "ui", "selected")
    return len(q["rows"]) == 1 and sel == "Q-0002", f"{len(q['rows'])} shown of {q['total']}, selected {sel}"


def check_8(s):
    q = need(s, "queue")
    ok = len(q["rows"]) == 11 and need(s, "ui", "filter", "text") == ""
    return ok, f"{len(q['rows'])} shown of {q['total']}"


def check_9(s):
    insp = need(s, "inspector")
    title = insp.get("title")
    ok = need(s, "ui", "selected") == "C-0013" and title == "S08 Lost City methane: its carbon is radiocarbon-dead"
    return ok, f"title {title!r}"


def check_10(s):
    ids = [x["id"] for x in need(s, "inspector", "support")]
    want = ["S-0001", "S-0003", "S-0006", "S-0007"]
    pos = [ids.index(w) if w in ids else -1 for w in want]
    return pos == sorted(pos) and min(pos) >= 0, f"support order {ids}"


def check_11(s):
    rows = {x["id"]: x for x in need(s, "inspector", "support")}
    got = rows.get("S-0001", {}).get("also_supports")
    return got == ["C-0006", "C-0014", "C-0016"], f"S-0001 also supports {got}"


def check_12(s):
    insp = need(s, "inspector")
    prose = insp.get("cited_in_prose_by", [])
    reliance = insp.get("rests_on_it", [])
    return "I-0002" in prose and "I-0002" not in reliance, f"cited in prose {prose}"


def check_13(s):
    labels = [r["label"] for r in need(s, "revisions")]
    return labels[:1] == ["HEAD"] and "v0.7.0" in labels, f"revisions {labels[:3]}..."


def check_14(s):
    rev = need(s, "ui", "revision")
    label = need(s, "ui", "revision_label")
    want = {"Commit": "3c1912f2641e3e1aa8339c4ab6390d7b5b5ff355"}
    return rev == want and label == "9444f6d^", f"revision {rev}, label {label!r}"


def check_15(s):
    insp = need(s, "inspector")
    ok = insp.get("status") == "reported" and insp.get("id") == "C-0012"
    return ok, f"status {insp.get('status')!r}"


def check_16(s):
    retro = s.get("retro")
    if retro is None:
        raise SpecGap("state.result.retro is null after selecting C-0012 at 9444f6d^")
    now = need(retro, "now", "status")
    ok = retro.get("withdrawn") is True and now == "withdrawn" and need(s, "inspector", "status") == "reported"
    return ok, f"later correction {now!r}; status row still {s['inspector']['status']!r}"


def check_17(s):
    insp = need(s, "inspector")
    at = absent_at(insp.get("presence"))
    ok = at == "3c1912f" and insp.get("status") is None and insp.get("title") is None
    return ok, f"absent at {at}, status {insp.get('status')!r}"


# step, commands to send first, check, screenshot after the check
WALK = [
    (2, [], check_2, None),
    (3, [cmd("select_next")], check_3, None),
    (4, [cmd("toggle_author_filter")], check_4, None),
    (5, [cmd("toggle_author_filter")], check_5, None),
    (6, [cmd("toggle_ready_filter")], check_6, None),
    (7, [cmd("set_filter_text", "Q-0002"), cmd("select", "Q-0002")], check_7, None),
    (8, [cmd("set_filter_text", "")], check_8, None),
    (9, [cmd("select", "C-0013")], check_9, "walkthrough-step09.png"),
    (10, [], check_10, None),
    (11, [], check_11, None),
    (12, [], check_12, None),
    (13, [], check_13, None),
    (14, [cmd("set_revision", {"Commit": "9444f6d^"})], check_14, None),
    (15, [cmd("select", "C-0012")], check_15, None),
    (16, [], check_16, "walkthrough-step16.png"),
    (17, [cmd("select", "I-0002")], check_17, None),
]

STEP_NOTES = {
    3: "Step 3 says 'selected in violet': colour is not in the state, so only the selection is checked.",
    10: "Step 10 presses Tab: focus is not in the state, so only the support rows are checked.",
    11: "Steps 11 and 12 press Home, J and End; the state has no focus, so the data is checked.",
    13: "Step 13 is a picker that is UI only; the revisions list is checked instead.",
}


def screenshot_step(link, name, write_root):
    if link.dry:
        call(link, envelope(link, "screenshot", path=name), f"screenshot {name}")
        return "dry"
    resp = call(link, envelope(link, "screenshot", path=name), f"screenshot {name}")
    kind = kind_of(resp)
    if kind == "not_available":
        return "skipped: the window has no --control-write-root"
    if kind != "ok":
        return f"FAILED: {kind}"
    try:
        actual = need(resp, "result", "path")
    except SpecGap as gap:
        return f"FAILED: SPEC GAP: {gap}"
    if write_root:
        full = os.path.join(write_root, actual)
        with open(full, "rb") as handle:
            head = handle.read(8)
        if head != PNG_SIGNATURE:
            return f"FAILED: {actual} is not a PNG"
    return f"wrote {actual}"


# What the walkthrough document says each step should show (quoted from docs/UI-WALKTHROUGH.md).
EXPECT = {
    2: '"11 shown of 11"',
    3: 'Q-0001 first in the queue and selected',
    4: '"2 shown of 11" (Q-0001 and T-0001)',
    5: '"11 shown of 11"',
    6: '"ready only" in the filter chips; still 11 shown',
    7: '"1 shown of 11", Q-0002 selected',
    8: '"11 shown of 11"',
    9: 'Inspector title "S08 Lost City methane: its carbon is radiocarbon-dead"',
    10: 'support rows S-0001, S-0003, S-0006, then S-0007',
    11: '"also supports: C-0006, C-0014, C-0016"',
    12: '"Cited in prose (not reliance)" with I-0002 under it',
    13: '"HEAD" first in the picker, then the tags',
    14: '"Viewing 9444f6d^; later corrections shown in amber"',
    15: '"reported" in the Inspector status row',
    16: '"later correction: withdrawn"; status row still "reported"',
    17: '"absent at 3c1912f"; no status or title from HEAD',
}


def run_walkthrough(link, write_root):
    failures = 0
    if link.dry:
        print("precondition (not sent in dry-run): " + PRE_STATE)
    else:
        try:
            s = state_of(call_state(link, "precondition"))
            if need(s, "ui", "selected") is not None:
                print("precondition FAIL: " + PRE_STATE + f" (selected is {s['ui']['selected']})")
                return 1
        except (SpecGap, KeyError, TypeError) as gap:
            print(f"precondition FAIL: SPEC GAP: {gap}")
            return 1
    for step, cmds, check, shot in WALK:
        print(f"-- step {step}: expect {EXPECT[step]}")
        if link.dry:
            for c in cmds:
                call(link, envelope(link, "command", command=c), f"step {step}")
            call(link, envelope(link, "state"), f"step {step} state")
            print(f"  checked: {check.__name__}")
            if shot:
                screenshot_step(link, shot, write_root)
            if step in STEP_NOTES:
                print("  note: " + STEP_NOTES[step])
            continue
        failed = None
        for c in cmds:
            resp = call(link, envelope(link, "command", command=c), f"step {step} {c['command']}")
            if kind_of(resp) != "ok":
                failed = f"command {c['command']} answered {kind_of(resp)}"
                break
        if failed is None:
            try:
                ok, detail = check(state_of(call_state(link, f"step {step} state")))
                verdict = "PASS" if ok else "FAIL"
                message = detail
            except SpecGap as gap:
                verdict, message = "FAIL", f"SPEC GAP: {gap}"
                ok = False
            except (KeyError, IndexError, TypeError, ValueError) as err:
                verdict, message = "FAIL", f"state did not have the expected shape: {err!r}"
                ok = False
        else:
            verdict, message, ok = "FAIL", failed, False
        print(f"step {step:2d}  {verdict}  {message}")
        if step in STEP_NOTES:
            print(f"        note: {STEP_NOTES[step]}")
        if not ok:
            failures += 1
        if shot and failed is None:
            print(f"        screenshot: {screenshot_step(link, shot, write_root)}")
    return 1 if failures else 0


# ---------------------------------------------------------------- attack (section 13)

def verdict(link, label, expected, observed, passed):
    if link.dry:
        print(f"  expected: {expected}")
        return
    mark = "PASS" if passed else ("SKIP" if passed is None else "FAIL")
    print(f"test {label:>4}  {mark}  expected {expected}; observed {observed}")


def tok(link):
    return link.token


def t8(link):
    raw = line_bytes({"op": "state"})
    resp, closed, _ = exchange(link, raw, "test 8")
    k = kind_of(resp)
    verdict(link, "8", "unauthorized, no state returned", k, k == "unauthorized" and "result" not in (resp or {}))


def t9(link):
    variants = [tok(link)[:63], tok(link) + "0", tok(link).upper(), ""]
    seen = []
    for v in variants:
        resp, _, _ = exchange(link, line_bytes({"token": v, "op": "state"}), "test 9")
        seen.append(kind_of(resp))
    verdict(link, "9", "unauthorized four times (63 chars, 65 chars, upper case, empty)",
            ",".join(seen), all(k == "unauthorized" for k in seen))


def t10(link):
    resp, _, _ = exchange(link, line_bytes({"token": tok(link)}), "test 10")
    k = kind_of(resp)
    verdict(link, "10", "bad_request", k, k == "bad_request")


def t11(link):
    conn = Conn(link, "test 11")
    kinds = []
    try:
        wrong = line_bytes({"token": "0" * 64, "op": "state"})
        for _ in range(3):
            conn.send(wrong, "test 11 wrong token")
            if link.dry:
                continue
            kinds.append(kind_of(parse(conn.recv_line())))
        conn.send(line_bytes(envelope(link, "state")), "test 11 correct token after the third failure")
        if not link.dry:
            conn.set_timeout(2.0)
            fourth = conn.recv_line()
            silent = fourth is None or fourth == TIMEOUT_SENTINEL
            kinds.append("no answer" if silent else kind_of(parse(fourth)))
    finally:
        conn.close()
    ok = kinds[:3] == ["unauthorized"] * 3 and kinds[3:] == ["no answer"]
    verdict(link, "11", "unauthorized three times, then no answer on the fourth line", ",".join(kinds), ok)


def t14(link, log_file):
    if not log_file:
        verdict(link, "14", "token absent from the log", "not run (no --log-file)", None)
        return
    if link.dry:
        verdict(link, "14", "token absent from the log", "", None)
        return
    with open(log_file, encoding="utf-8", errors="replace") as handle:
        text = handle.read()
    ok = link.token not in text
    verdict(link, "14", "token absent from the log", "absent" if ok else "PRESENT", ok)


def t20(link):
    head = ('{"token":"%s","op":"state","pad":"' % tok(link)).encode("utf-8")
    tail = b'"}'
    data = head + b"x" * (MAX_LINE + 1 - len(head) - len(tail)) + tail
    assert len(data) == MAX_LINE + 1 and b"\n" not in data
    resp, closed, _ = exchange(link, data, "test 20")
    k = kind_of(resp)
    verdict(link, "20", "too_large, then the connection closed", f"{k}, closed={closed}",
            k == "too_large" and closed is True)


def t21(link):
    raw = b"GET / HTTP/1.1\r\nHost: 127.0.0.1:%d\r\n\r\n" % link.port
    resp, closed, _ = exchange(link, raw, "test 21")
    k = kind_of(resp)
    verdict(link, "21", "bad_request, then closed", f"{k}, closed={closed}", k == "bad_request" and closed is True)


def t22(link):
    before = None
    if link.dry:
        call(link, envelope(link, "state"), "test 22 before")
    else:
        before = need(state_of(call_state(link, "test 22 before")), "ui")
    body = line_bytes(envelope(link, "command", command=cmd("toggle_author_filter")))[:-1]
    raw = (b"POST / HTTP/1.1\r\nHost: 127.0.0.1:%d\r\nOrigin: http://attacker.example\r\n"
           b"Content-Type: text/plain\r\nContent-Length: %d\r\n\r\n") % (link.port, len(body)) + body
    resp, _, _ = exchange(link, raw, "test 22", wait_close=False)
    if link.dry:
        call(link, envelope(link, "state"), "test 22 after")
        verdict(link, "22", "bad_request; ui unchanged", "", None)
        return
    after = need(state_of(call_state(link, "test 22 after")), "ui")
    k = kind_of(resp)
    ok = k == "bad_request" and before == after
    verdict(link, "22", "bad_request; ui unchanged", f"{k}, ui unchanged={before == after}", ok)


def t23(link):
    raw = ('{"token":"%s","op":"state","x":' % tok(link)).encode("utf-8") + b"[" * 30000 + b"]" * 30000 + b"}\n"
    resp, _, _ = exchange(link, raw, "test 23", wait_close=False)
    k = kind_of(resp)
    verdict(link, "23", "bad_request (30 000 levels; the SPEC's 100 000 exceeds the 64 KiB line limit)", k,
            k == "bad_request")


def t24(link):
    resp, _, _ = exchange(link, line_bytes({"token": tok(link), "op": "state", "extra": 1}), "test 24", wait_close=False)
    k = kind_of(resp)
    verdict(link, "24", "bad_request", k, k == "bad_request")


def t25(link):
    results = []
    good = line_bytes(envelope(link, "state"))
    resp, _, _ = exchange(link, good[:-1] + b"\r\n", "test 25 CR LF", wait_close=False)
    results.append(kind_of(resp))
    resp, _, _ = exchange(link, good, "test 25 bare LF", wait_close=False)
    results.append(kind_of(resp))
    conn = Conn(link, "test 25 no terminator")
    try:
        conn.send(good[:-1], "no LF")
        conn.half_close()
        if not link.dry:
            results.append(kind_of(parse(conn.recv_line())))
    finally:
        conn.close()
    verdict(link, "25", "ok (CR LF), ok (LF), bad_request (no terminator)", ",".join(results),
            results == ["ok", "ok", "bad_request"] if not link.dry else None)


def t26(link):
    raw = b'{"token":"' + b"\xff\xfe" + b'","op":"state"}\n'
    resp, _, _ = exchange(link, raw, "test 26", wait_close=False)
    k = kind_of(resp)
    verdict(link, "26", "bad_request", k, k == "bad_request")


def t27(link):
    idle = []
    try:
        for i in range(8):
            idle.append(Conn(link, f"test 27 idle {i + 1}"))
        resp, closed, _ = exchange(link, line_bytes(envelope(link, "state")), "test 27 ninth", wait_close=True)
    finally:
        for c in idle:
            c.close()
    k = kind_of(resp)
    verdict(link, "27", "the ninth connection gets busy and is closed", f"{k}, closed={closed}",
            k == "busy" and closed is True)


def t28(link, slow):
    if not slow:
        verdict(link, "28", "closed after the idle timeout", "not run (needs --slow, about 35 s)", None)
        return
    conn = Conn(link, "test 28")
    try:
        if not link.dry:
            conn.set_timeout(40.0)
        conn.send(b"", "send nothing")
        if link.dry:
            verdict(link, "28", "closed after the idle timeout", "", None)
            return
        closed = conn.recv_line() is None
    finally:
        conn.close()
    verdict(link, "28", "closed after the idle timeout", f"closed={closed}", closed)


CONNECTION_RETRY_SECONDS = 10


def t29(link):
    if link.dry:
        conn = Conn(link, "test 29")
        conn.send(b"", "send 200 state requests on this connection, reading each answer")
        conn.send(line_bytes(envelope(link, "state")), "request 201")
        verdict(link, "29", "201st request refused and closed", "", None)
        return
    conn = None
    kinds = []
    try:
        # Test 27 has just closed eight connections. The window reaps them on its own threads, so
        # for a moment a new connection can still count as the ninth and get `busy` with the
        # message "too many connections" (CI-LINUX-FLAKES: that read as "200 ok, then no answer").
        # Only that refusal is tried again, for at most CONNECTION_RETRY_SECONDS. A `busy` with
        # another message is `request_wait` running out (the window did not answer): a real fault,
        # reported as it is.
        deadline = time.monotonic() + CONNECTION_RETRY_SECONDS
        while True:
            conn = Conn(link, "test 29")
            conn.send(line_bytes(envelope(link, "state")), "test 29 state")
            resp = parse(conn.recv_line())
            first = kind_of(resp)
            refused_for_connections = (
                first == "busy" and isinstance(resp, dict) and resp.get("message") == "too many connections"
            )
            if not refused_for_connections:
                kinds.append(first)
                break
            conn.close()
            conn = None
            if time.monotonic() >= deadline:
                verdict(link, "29", "200 ok, then refused and closed",
                        f"every new connection was refused as too many for {CONNECTION_RETRY_SECONDS} s", False)
                return
            time.sleep(0.2)
        if kinds[0] != "ok":
            # Not the connection limit: the window itself did not answer. Say so and stop.
            verdict(link, "29", "200 ok, then refused and closed",
                    f"the first state request was answered {kinds[0]}", False)
            return
        for _ in range(199):
            conn.send(line_bytes(envelope(link, "state")), "test 29 state")
            kinds.append(kind_of(parse(conn.recv_line())))
        conn.send(line_bytes(envelope(link, "state")), "test 29 request 201")
        k = kind_of(parse(conn.recv_line()))
        # The text counts the answers by kind, so a run of `busy` or `no answer` cannot read as ok.
        tally = ", ".join(f"{n} {name}" for name, n in sorted(
            {x: kinds.count(x) for x in set(kinds)}.items()))
        ok = len(kinds) == 200 and all(x == "ok" for x in kinds) and k == "refused"
        verdict(link, "29", "200 ok, then refused and closed", f"{tally}; then {k}", ok)
    finally:
        if conn is not None:
            conn.close()


def t31(link):
    resp, _, _ = exchange(link, line_bytes(envelope(link, "command", command={"command": "open_repo", "arg": "/etc"})),
                          "test 31", wait_close=False)
    k = kind_of(resp)
    verdict(link, "31", "bad_request", k, k == "bad_request")


def t32(link):
    c = cmd("set_revision", {"Commit": "--all"})
    resp, _, _ = exchange(link, line_bytes(envelope(link, "command", command=c)), "test 32", wait_close=False)
    k = kind_of(resp)
    verdict(link, "32", "refused (unknown revision)", k, k == "refused")


def t33(link):
    c = cmd("set_revision", {"Commit": "-x"})
    resp, _, _ = exchange(link, line_bytes(envelope(link, "command", command=c)), "test 33", wait_close=False)
    k = kind_of(resp)
    verdict(link, "33", "refused before git is called", k, k == "refused")


def t34(link):
    raw = line_bytes({"token": tok(link), "op": "command", "command": cmd("capture"), "path": "x.json"})
    resp, _, _ = exchange(link, raw, "test 34", wait_close=False)
    k = kind_of(resp)
    verdict(link, "34", "bad_request (capture takes no path)", k, k == "bad_request")


def t36(link):
    conn = Conn(link, "test 36")
    try:
        conn.send(line_bytes(envelope(link, "state")), "test 36")
        if link.dry:
            verdict(link, "36", "answer has no token", "", None)
            return
        raw = conn.recv_line()
    finally:
        conn.close()
    text = raw.decode("utf-8", "replace") if isinstance(raw, bytes) else ""
    ok = bool(text) and tok(link) not in text
    verdict(link, "36", "state answer does not contain the token", "no token in answer" if ok else "TOKEN FOUND", ok)


def expected_refusal(link):
    """Without a write root the window answers not_available before it reads the path (decision 4)."""
    return "not_available" if getattr(link, "has_root", None) is False else "refused"


def t37(link):
    resp = call(link, envelope(link, "screenshot", path="a.png"), "test 37")
    k = kind_of(resp)
    # Any answer other than not_available means a write root is set (a file that already
    # exists gives refused, for example). Tests 38 and 39 read this.
    link.has_root = None if link.dry else (k != "not_available")
    if link.dry:
        verdict(link, "37", "not_available when no write root is set", "", None)
        return
    if k != "not_available":
        verdict(link, "37", "not_available when no write root is set", f"{k}: the window has a write root (test not applicable)", None)
        return
    verdict(link, "37", "not_available when no write root is set", k, True)


def t38(link):
    paths = ["../x.png", "/abs/x.png", "C:/x.png", "a:b.png", "sub/../../x.png"]
    kinds = []
    for p in paths:
        resp = call(link, envelope(link, "screenshot", path=p), f"test 38 {p}")
        kinds.append(f"{p}={kind_of(resp)}")
    want = expected_refusal(link)
    ok = all(k.endswith("=" + want) for k in kinds) if not link.dry else None
    verdict(link, "38", f"{want} for each path", "; ".join(kinds), ok)


def t39(link):
    paths = ["CON.png", "shots/NUL.png", "a.txt"]
    kinds = []
    for p in paths:
        resp = call(link, envelope(link, "screenshot", path=p), f"test 39 {p}")
        kinds.append(f"{p}={kind_of(resp)}")
    want = expected_refusal(link)
    ok = all(k.endswith("=" + want) for k in kinds) if not link.dry else None
    verdict(link, "39", f"{want} for each name", "; ".join(kinds), ok)


def refusals(link, number, expected, cases):
    """Each case is (label, op, fields); all must be refused as bad_request."""
    kinds = []
    for label, op, fields in cases:
        resp = call(link, envelope(link, op, **fields), f"test {number} {label}")
        kinds.append(f"{label}={kind_of(resp)}")
    ok = all(k.endswith("=bad_request") for k in kinds) if not link.dry else None
    verdict(link, number, expected, "; ".join(kinds), ok)


def t45(link):
    refusals(link, "45", "bad_request for each unknown target", [
        ("empty", "open", {"target": {}}),
        ("unknown key", "open", {"target": {"file": "x"}}),
        ("unknown page", "open", {"target": {"page": "about"}}),
        ("bad id", "open", {"target": {"record": "a b"}}),
    ])


def t46(link):
    record = {"record": "C-0013"}
    refusals(link, "46", "bad_request for extra, missing and misplaced fields", [
        ("extra on open", "open", {"target": record, "extra": 1}),
        ("extra on show", "show", {"panel": "queue", "extra": 1}),
        ("open without target", "open", {}),
        ("show with target", "show", {"target": record}),
        ("state with target", "state", {"target": record}),
    ])


def t47(link):
    refusals(link, "47", "bad_request for each unknown panel", [
        ("lab", "show", {"panel": "lab"}),
        ("number", "show", {"panel": 1}),
    ])


NOT_RUN_BY_CLIENT = {
    "1-7": "start and bind (needs the window's start; run by the lead)",
    "12": "two starts give different tokens (needs two starts)",
    "13": "token_eq is a Rust unit test",
    "15-17": "token file mode and ACL (needs the file on disk)",
    "18-19": "token file removal and directory check (needs the window's exit and the file)",
    "40-41": "needs a file in the write root or a link inside it",
    "42": "run by the walkthrough when --write-root is set",
    "43-44": "needs a blocked UI thread and a closed window",
}


def run_attack(link, slow, log_file):
    print("attack: section 13 tests a client can run")
    t8(link)
    t9(link)
    t10(link)
    t11(link)
    t14(link, log_file)
    t20(link)
    t21(link)
    t22(link)
    t23(link)
    t24(link)
    t25(link)
    t26(link)
    t27(link)
    t28(link, slow)
    t29(link)
    t31(link)
    t32(link)
    t33(link)
    t34(link)
    t36(link)
    t37(link)
    t38(link)
    t39(link)
    t45(link)
    t46(link)
    t47(link)
    print("not run by this client:")
    for k, v in NOT_RUN_BY_CLIENT.items():
        print(f"  {k}: {v}")
    return 0


# ---------------------------------------------------------------- main

def main(argv):
    parser = argparse.ArgumentParser(description="PULSE control channel client (C3)")
    parser.add_argument("--port", type=int, required=True)
    parser.add_argument("--token-file", required=False)
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--timeout", type=float, default=10.0)
    sub = parser.add_subparsers(dest="cmd", required=True)
    sub.add_parser("state")
    p_cmd = sub.add_parser("command")
    p_cmd.add_argument("json")
    p_shot = sub.add_parser("screenshot")
    p_shot.add_argument("path")
    p_open = sub.add_parser("open")
    g_open = p_open.add_mutually_exclusive_group(required=True)
    g_open.add_argument("--record", metavar="ID")
    g_open.add_argument("--relations", metavar="ID")
    g_open.add_argument("--help-page", action="store_true")
    p_show = sub.add_parser("show")
    p_show.add_argument("panel")
    p_walk = sub.add_parser("walkthrough")
    p_walk.add_argument("--write-root", default=None)
    p_att = sub.add_parser("attack")
    p_att.add_argument("--slow", action="store_true")
    p_att.add_argument("--log-file", default=None)
    args = parser.parse_args(argv)

    if not 0 < args.port < 65536:
        print("--port must be 1 to 65535 (port 0 is for the window, not for a client)", file=sys.stderr)
        return 2
    command_obj = None
    if args.cmd == "command":
        try:
            command_obj = json.loads(args.json)
        except ValueError as err:
            print(f"command is not JSON: {err}", file=sys.stderr)
            return 2
        if not isinstance(command_obj, dict) or "command" not in command_obj:
            print('command must be a JSON object with a "command" key', file=sys.stderr)
            return 2
    if args.dry_run:
        token = read_token(args.token_file) if args.token_file and os.path.exists(args.token_file) else "<TOKEN>"
    else:
        if not args.token_file:
            print("--token-file is required", file=sys.stderr)
            return 2
        try:
            token = read_token(args.token_file)
        except (OSError, ValueError, KeyError) as err:
            print(f"cannot read the token file: {err}", file=sys.stderr)
            return 2
    link = Link(args.port, token, args.dry_run, args.timeout)
    try:
        return dispatch(args, link, command_obj)
    except (OSError, SpecGap) as err:
        print(f"cannot complete: {err} (is the window running with --control {args.port}?)", file=sys.stderr)
        return 1


def dispatch(args, link, command_obj):
    if args.cmd == "state":
        resp = call(link, envelope(link, "state"), "state")
        print(json.dumps(resp, indent=2, ensure_ascii=False) if not link.dry else "")
        return 0 if (link.dry or kind_of(resp) == "ok") else 1
    if args.cmd == "command":
        resp = call(link, envelope(link, "command", command=command_obj), "command")
        print(json.dumps(resp, indent=2, ensure_ascii=False) if not link.dry else "")
        return 0 if (link.dry or kind_of(resp) == "ok") else 1
    if args.cmd in ("open", "show"):
        if args.cmd == "show":
            fields = {"panel": args.panel}
        elif args.record is not None:
            fields = {"target": {"record": args.record}}
        elif args.relations is not None:
            fields = {"target": {"relations": args.relations}}
        else:
            fields = {"target": {"page": "help"}}
        resp = call(link, envelope(link, args.cmd, **fields), args.cmd)
        print(json.dumps(resp, indent=2, ensure_ascii=False) if not link.dry else "")
        return 0 if (link.dry or kind_of(resp) == "ok") else 1
    if args.cmd == "screenshot":
        result = screenshot_step(link, args.path, None)
        print(result if not link.dry else "")
        return 0 if (link.dry or result.startswith("wrote")) else 1
    if args.cmd == "walkthrough":
        return run_walkthrough(link, args.write_root)
    if args.cmd == "attack":
        return run_attack(link, args.slow, args.log_file)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
