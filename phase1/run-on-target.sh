#!/bin/bash
# Reproduce Phase 1 from macOS: cross-build in qnx-build, copy to the running
# QEMU target (phase0/boot-qemu.sh), run unit tests + examples there.
set -euo pipefail
cd "$(dirname "$0")/.."
docker exec qnx-build bash -lc 'source ~/qnx800/qnxsdp-env.sh >/dev/null; cd ~/qnx-ipc-rs &&
  B="-Zbuild-std=core,alloc,std,panic_abort --target aarch64-unknown-qnx --release" &&
  cargo build $B --examples && cargo test $B --lib --no-run 2>&1 | grep -o "target/.*qnx_ipc-[0-9a-f]*" > phase0/out/testbin'
T=target/aarch64-unknown-qnx/release
cp "$(cat phase0/out/testbin)" phase0/out/qnx_ipc-tests
phase0/qnx-ssh.sh --put phase0/out/qnx_ipc-tests $T/examples/ping_pong $T/examples/rcvid_width
phase0/qnx-ssh.sh 'cd /tmp; for c in "./qnx_ipc-tests --test-threads=1" ./ping_pong ./rcvid_width; do
  echo "===== \$ $c"; $c & P=$!; i=0
  while kill -0 $P 2>/dev/null && [ $i -lt 20 ]; do sleep 1; i=$((i+1)); done
  if kill -0 $P 2>/dev/null; then echo "[HUNG after 20s, killed]"; kill -9 $P; fi
  wait $P; echo "[exit $?]"; done' | tee phase1/run-output.txt
