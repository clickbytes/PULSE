#!/usr/bin/env python3
"""Linux PTY lab probe. Run with Python 3.10+ and redirect stdout to JSON.
No agent, window, VT emulator, IPC client, or Windows ConPTY is involved.
"""
import errno
import fcntl
import json
import os
import pty
import select
import signal
import struct
import subprocess
import sys
import termios
import time
import tty

SIZE = 1024 * 1024


def check(ok, message):
    if not ok:
        raise RuntimeError(message)


def resize(fd, cols, rows):
    fcntl.ioctl(fd, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))


def child(notice):
    # Both stdin and stdout are the PTY slave. A side channel signals backpressure
    # without letting the host accidentally consume any PTY bytes.
    check(os.get_terminal_size(0) == (120, 40), "initial size")
    os.set_blocking(1, False)
    sent = 0
    while sent < SIZE:
        try:
            sent += os.write(1, b"x" * min(4096, SIZE - sent))
        except BlockingIOError:
            break
    os.set_blocking(1, True)
    check(0 < sent < SIZE, "negative control inconclusive")
    os.write(notice, f"{sent}\n".encode())
    os.close(notice)
    while sent < SIZE:
        sent += os.write(1, b"x" * min(4096, SIZE - sent))
    os.write(1, b"READY")
    check(os.read(0, 1) == b"y", "unexpected input")
    check(not select.select([0], [], [], 0)[0], "extra queued input")
    check(os.get_terminal_size(0) == (80, 24), "resized dimensions")
    os.write(1, b"OK")


def run():
    master, slave = pty.openpty()
    tty.setraw(slave)
    resize(master, 120, 40)
    signal_r, signal_w = os.pipe()
    process = subprocess.Popen(
        [sys.executable, __file__, "--child", str(signal_w)],
        stdin=slave, stdout=slave, pass_fds=(signal_w,), close_fds=True,
    )
    os.close(slave)
    os.close(signal_w)
    deadline = time.monotonic() + 8

    def read(fd, maximum):
        check(select.select([fd], [], [], max(0, deadline - time.monotonic()))[0],
              "read deadline exceeded")
        data = os.read(fd, maximum)
        check(data, "unexpected EOF")
        return data

    def exact(n):
        buf = bytearray()
        while len(buf) < n:
            buf.extend(read(master, n - len(buf)))
        return buf

    try:
        # Negative control: no drain until the nonblocking child signals EAGAIN.
        paused_at = int(read(signal_r, 64))
        check(0 < paused_at < SIZE, "unexpected control value")
        # Host drains the full payload with zero simulated viewers.
        received = 0
        while received < SIZE:
            chunk = read(master, min(65536, SIZE - received))
            check(chunk == b"x" * len(chunk), "payload corruption")
            received += len(chunk)
        check(exact(5) == b"READY" and process.poll() is None, "lost child")
        # A simulated viewer returns with a smaller terminal and answers once.
        resize(master, 80, 24)
        check(os.write(master, b"y") == 1, "failed to send response")
        check(exact(2) == b"OK", "child failed verification")
        check(process.wait(timeout=2) == 0, "child failed")
        try:
            check(os.read(master, 1) == b"", "unexpected trailing output")
        except OSError as exc:
            if exc.errno != errno.EIO:
                raise
        return dict(result="pass", platform=sys.platform, python=sys.version.split()[0],
                    initial_columns_rows=[120, 40], resized_columns_rows=[80, 24],
                    paused_read_EAGAIN_after_bytes=paused_at,
                    verified_payload_bytes_without_viewers=received,
                    same_child=True, input_writes=1, child_exit=process.returncode,
                    limits="Raw Linux PTY only. No GUI/TUI, full VT, agent, Windows, or actual client reconnection. EAGAIN byte count varies.")
    finally:
        if process.poll() is None:
            process.kill()
            process.wait(timeout=2)
        os.close(signal_r)
        os.close(master)


if __name__ == "__main__":
    check(sys.platform == "linux", "requires Linux")
    if len(sys.argv) > 1 and sys.argv[1] == "--child":
        signal.alarm(12)
        child(int(sys.argv[2]))
    else:
        print(json.dumps(run(), indent=2))
