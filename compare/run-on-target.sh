#!/bin/bash
# From macOS: build c_echo (qcc), rustecho and client-check; run the comparison
# on the QEMU target. Output: compare/compare-output.txt
set -euo pipefail
cd "$(dirname "$0")/.."
docker exec qnx-build bash -lc 'source ~/qnx800/qnxsdp-env.sh >/dev/null; cd ~/qnx-bulkhead &&
  qcc -Vgcc_ntoaarch64le -Wall -Wextra -O2 -o phase0/out/c_echo compare/c_echo.c &&
  qcc -Vgcc_ntoaarch64le -Wall -Wextra -o phase0/out/client-check phase2/client-check.c &&
  cargo build -Zbuild-std=core,alloc,std,panic_abort --target aarch64-unknown-qnx --release --example rustecho 2>&1 | grep -E "^(warning|error)|Finished"'
phase0/qnx-ssh.sh --put phase0/out/c_echo phase0/out/client-check target/aarch64-unknown-qnx/release/examples/rustecho compare/compare-on-target.sh
phase0/qnx-ssh.sh 'sh /tmp/compare-on-target.sh' | tee compare/compare-output.txt
