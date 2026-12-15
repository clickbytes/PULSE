#!/bin/sh
# Runs the real PULSE window on Linux under a virtual X server (Xvfb, software OpenGL) and drives
# it through the control channel with the independent client: walkthrough, attack, one screenshot.
# From Git Bash on Windows (Docker Desktop):
#   MSYS_NO_PATHCONV=1 docker run --rm -v "D:/Git/PULSE:/src:ro" -v "D:/Out:/out" \
#     -v pulse-cargo-cache:/cache -e CARGO_HOME=/cache/cargo rust:1-bookworm sh /src/tools/linux_window.sh
# The screenshot and the client output are written to /out.
set -e
apt-get update -qq >/dev/null
apt-get install -y -qq xvfb libgl1-mesa-dri libegl1 libxkbcommon-x11-0 libxkbcommon-dev libwayland-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxcursor1 libxrandr2 libxi6 python3 >/dev/null
mkdir -p /w && cd /src && tar --exclude=./target --exclude=./.git/modules --exclude=./related -cf - . | (cd /w && tar -xf -)
cd /w && git config --global --add safe.directory '*'
CARGO_TARGET_DIR=/cache/target cargo build -q -p pulse-ui --release
git clone -q fixtures/real/half-life-3.bundle /tmp/half-life-3 2>/dev/null; git -C /tmp/half-life-3 checkout -q main
mkdir -p /tmp/ctl /out/shots && chmod 700 /tmp/ctl
Xvfb :99 -screen 0 1440x900x24 >/dev/null 2>&1 &
XVFB=$!
sleep 1
DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1 /cache/target/release/pulse-ui /tmp/half-life-3 --size 1440x900 \
  --control 0 --control-token-file /tmp/ctl/token --control-write-root /out/shots --state /tmp/state.json \
  2>/out/window-stderr.txt &
WIN=$!
for i in $(seq 1 60); do [ -s /tmp/ctl/control.port ] && break; sleep 0.5; done
PORT=$(cat /tmp/ctl/control.port)
echo "window pid $WIN port $PORT"
C="python3 -I tools/control_client.py --port $PORT --token-file /tmp/ctl/token"
$C walkthrough --write-root /out/shots >/out/walkthrough.txt 2>&1 || true
$C attack >/out/attack.txt 2>&1 || true
$C command '{"command":"select","arg":"C-0013"}' >/dev/null 2>&1 || true
sleep 1
$C screenshot linux-c0013.png >/out/screenshot.txt 2>&1 || true
echo "walkthrough: $(grep -c PASS /out/walkthrough.txt) PASS, $(grep -c FAIL /out/walkthrough.txt) FAIL"
echo "attack: $(grep -c PASS /out/attack.txt) PASS, $(grep -c FAIL /out/attack.txt) FAIL"
kill $WIN $XVFB 2>/dev/null || true
