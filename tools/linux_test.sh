#!/bin/sh
# Runs PULSE tests on Linux in the official rust container, so cfg(unix) tests run before CI.
# From Git Bash on Windows (Docker Desktop), with a read-only copy of the tree at /src:
#   MSYS_NO_PATHCONV=1 docker run --rm -v "D:/Git/PULSE:/src:ro" -v "D:/Git/PULSE/tools/linux_test.sh:/t.sh:ro" \
#     -v pulse-cargo-cache:/cache -e CARGO_HOME=/cache/cargo rust:1-bookworm sh /t.sh -p pulse-ui --test control
# Arguments are passed to `cargo test`. The build cache lives in the docker volume pulse-cargo-cache.
set -e
apt-get update -qq >/dev/null && apt-get install -y -qq libxkbcommon-dev libwayland-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev >/dev/null
mkdir -p /w && cd /src && tar --exclude=./target --exclude=./.git/modules --exclude=./related -cf - . | (cd /w && tar -xf -)
cd /w && git config --global --add safe.directory '*' && git config --global user.email t@t && git config --global user.name t
CARGO_TARGET_DIR=/cache/target cargo test "$@"
