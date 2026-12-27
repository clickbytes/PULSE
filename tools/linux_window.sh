#!/bin/sh
# Runs the real PULSE window on Linux under a virtual X server (Xvfb, software OpenGL) and drives
# it through the control channel with the independent client: walkthrough, attack, one screenshot.
# Then a second window with the new frame (PULSE_NEW_FRAME=1): open a record page, check `state`,
# one screenshot.
# It exits non-zero when the walkthrough or the attack has a FAIL, when no screenshot was written,
# or when a step of the second window fails.
#
# From Git Bash on Windows (Docker Desktop):
#   MSYS_NO_PATHCONV=1 docker run --rm -v "D:/Git/PULSE:/src:ro" -v "D:/Out:/out" \
#     -v pulse-cargo-cache:/cache -e CARGO_HOME=/cache/cargo rust:1-bookworm sh /src/tools/linux_window.sh
# On a CI runner (the libraries are installed by the workflow; see the window-linux job):
#   OUT=$PWD/window-out TARGET_DIR=$PWD/target sh tools/linux_window.sh
#
# Environment (container values are the defaults):
#   SRC         the checkout (default: the working directory in CI, /src in the container)
#   OUT         where the screenshot, the window's stderr and the client output go (default /out)
#   TARGET_DIR  cargo's target folder (default /cache/target)
# A checkout that is read-only is copied to /tmp/pulse-src first. As root the script installs the
# system packages itself; as another user it expects them to be installed already.
set -e
if [ -z "$SRC" ]; then
  if [ -d /src/tools ]; then SRC=/src; else SRC=$(pwd); fi
fi
OUT=${OUT:-/out}
TARGET_DIR=${TARGET_DIR:-/cache/target}
if [ "$(id -u)" = 0 ] && command -v apt-get >/dev/null 2>&1; then
  apt-get update -qq >/dev/null
  apt-get install -y -qq xvfb libgl1-mesa-dri libegl1 libxkbcommon-x11-0 libxkbcommon-dev libwayland-dev \
    libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxcursor1 libxrandr2 libxi6 python3 git >/dev/null
fi
if [ -w "$SRC" ]; then
  W=$SRC
else
  W=/tmp/pulse-src
  mkdir -p "$W" && cd "$SRC" && tar --exclude=./target --exclude=./.git/modules --exclude=./related -cf - . | (cd "$W" && tar -xf -)
fi
cd "$W"
git config --global --add safe.directory '*'
CARGO_TARGET_DIR=$TARGET_DIR cargo build -q -p pulse-ui --release
T=$(mktemp -d)
git clone -q fixtures/real/half-life-3.bundle "$T/half-life-3" 2>/dev/null; git -C "$T/half-life-3" checkout -q main
mkdir -p "$T/ctl" "$OUT/shots" && chmod 700 "$T/ctl"
rm -f "$OUT/shots/linux-c0013.png"
Xvfb :99 -screen 0 1440x900x24 >/dev/null 2>&1 &
XVFB=$!
WIN=
trap 'kill $WIN $XVFB 2>/dev/null || true; rm -rf "$T"' EXIT
sleep 1
# start_window TOKEN_DIR STATE_FILE STDERR_FILE [NAME=VALUE ...]: the window gets the extra
# variables, this shell does not. Sets WIN and the client command C.
start_window() {
  CTL=$1 STATE=$2 ERR=$3
  shift 3
  DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1 env "$@" "$TARGET_DIR/release/pulse-ui" "$T/half-life-3" --size 1440x900 \
    --control 0 --control-token-file "$CTL/token" --control-write-root "$OUT/shots" --state "$STATE" \
    2>"$ERR" &
  WIN=$!
  for i in $(seq 1 60); do [ -s "$CTL/control.port" ] && break; sleep 0.5; done
  if [ ! -s "$CTL/control.port" ]; then echo "the window did not open its control port; see $ERR"; exit 1; fi
  PORT=$(cat "$CTL/control.port")
  echo "window pid $WIN port $PORT"
  C="python3 -I tools/control_client.py --port $PORT --token-file $CTL/token"
}
# Closes the window this script started, by its process id, and waits for its end.
stop_window() {
  [ -n "$WIN" ] || return 0
  kill "$WIN" 2>/dev/null || true
  wait "$WIN" 2>/dev/null || true
  WIN=
}
frame_fail() { echo "frame step $1: $2"; echo "window run: FAILED"; exit 1; }
start_window "$T/ctl" "$T/state.json" "$OUT/window-stderr.txt"
STATUS=0
$C walkthrough --write-root "$OUT/shots" >"$OUT/walkthrough.txt" 2>&1 || { echo "walkthrough: client exit non-zero"; STATUS=1; }
$C attack >"$OUT/attack.txt" 2>&1 || { echo "attack: client exit non-zero"; STATUS=1; }
$C command '{"command":"select","arg":"C-0013"}' >/dev/null 2>&1 || true
sleep 1
$C screenshot linux-c0013.png >"$OUT/screenshot.txt" 2>&1 || true
# `grep -c` prints 0 and exits 1 when nothing matches, so the count is read with `|| true`.
count() { grep -c "$1" "$2" || true; }
WF=$(count FAIL "$OUT/walkthrough.txt"); AF=$(count FAIL "$OUT/attack.txt")
echo "walkthrough: $(count PASS "$OUT/walkthrough.txt") PASS, $WF FAIL"
echo "attack: $(count PASS "$OUT/attack.txt") PASS, $AF FAIL"
[ "$WF" = 0 ] || STATUS=1
[ "$AF" = 0 ] || STATUS=1
if [ ! -s "$OUT/shots/linux-c0013.png" ]; then echo "no screenshot was written to $OUT/shots/linux-c0013.png"; STATUS=1; fi
# The second run: the new frame, in a window of its own with a fresh state and token folder.
stop_window
rm -f "$OUT/shots/linux-frame-c0013.png"
mkdir -p "$T/ctl-frame" && chmod 700 "$T/ctl-frame"
start_window "$T/ctl-frame" "$T/state-frame.json" "$OUT/frame-window-stderr.txt" PULSE_NEW_FRAME=1
$C open --record C-0013 >"$OUT/frame-open.txt" 2>&1 || frame_fail open "client exit non-zero; see $OUT/frame-open.txt"
[ "$(count FAIL "$OUT/frame-open.txt")" = 0 ] || frame_fail open "FAIL; see $OUT/frame-open.txt"
# `state` only reads, so it is repeated while it answers `busy` (docs/CONTROL-CHANNEL.md).
CODE=1
for i in $(seq 1 12); do
  CODE=0
  $C state >"$OUT/frame-state.txt" 2>&1 || CODE=$?
  [ "$CODE" != 0 ] && grep -q '"error": "busy"' "$OUT/frame-state.txt" || break
  sleep 1
done
[ "$CODE" = 0 ] || frame_fail state "client exit non-zero; see $OUT/frame-state.txt"
# No FAIL count here: the answer holds record text of the lab.
python3 -I -c 'import json, sys
active = json.load(open(sys.argv[1], encoding="utf-8"))["result"]["window"]["active"]
sys.exit(0 if active == {"record": sys.argv[2]} else 1)' "$OUT/frame-state.txt" C-0013 \
  || frame_fail state "window.active is missing or is not C-0013; see $OUT/frame-state.txt"
sleep 1
$C screenshot linux-frame-c0013.png >"$OUT/frame-screenshot.txt" 2>&1 \
  || frame_fail screenshot "client exit non-zero; see $OUT/frame-screenshot.txt"
[ "$(count FAIL "$OUT/frame-screenshot.txt")" = 0 ] || frame_fail screenshot "FAIL; see $OUT/frame-screenshot.txt"
[ -s "$OUT/shots/linux-frame-c0013.png" ] || frame_fail screenshot "no picture was written to $OUT/shots/linux-frame-c0013.png"
echo "new frame: record page C-0013 opened, picture $OUT/shots/linux-frame-c0013.png"
stop_window
[ "$STATUS" = 0 ] && echo "window run: OK" || echo "window run: FAILED"
exit $STATUS
