#!/bin/bash
# From macOS: build rustecho + tests in qnx-build, copy to the QEMU target, run.
# Output is also saved to phase2/demo-output.txt.
set -euo pipefail
cd "$(dirname "$0")/.."
docker exec qnx-build bash -lc 'source ~/qnx800/qnxsdp-env.sh >/dev/null; cd ~/qnx-bulkhead &&
  B="-Zbuild-std=core,alloc,std,panic_abort --target aarch64-unknown-qnx --release" &&
  cargo build $B --examples 2>&1 | grep -E "^(warning|error)|Finished" &&
  qcc -Vgcc_ntoaarch64le -Wall -o phase0/out/client-check phase2/client-check.c &&
  cargo test $B --lib --no-run 2>&1 | grep -o "target/.*qnx_bulkhead-[0-9a-f]*" > phase0/out/testbin'
cp "$(cat phase0/out/testbin)" phase0/out/qnx_bulkhead-tests
phase0/qnx-ssh.sh --put phase0/out/qnx_bulkhead-tests target/aarch64-unknown-qnx/release/examples/rustecho phase2/demo-on-target.sh phase0/out/client-check
phase0/qnx-ssh.sh 'echo "===== unit tests"; /tmp/qnx_bulkhead-tests --test-threads=1 2>&1 | grep -E "^test |test result"; sh /tmp/demo-on-target.sh' | tee phase2/demo-output.txt
