#!/bin/bash
# From macOS with the VM booted: measure the two tiny mitigations on the target
# (fallible allocation; overflow-checks in release). -> compare/mitigations-output.txt
set -euo pipefail
cd "$(dirname "$0")/.."
docker/run.sh /dev/stdin <<'IN'
set -e
qcc -Vgcc_ntoaarch64le -Wall -Wextra -o phase0/out/fault-probe compare/fault-probe.c
B="-Zbuild-std=core,alloc,std,panic_abort --target aarch64-unknown-qnx --release --example fault_device"
cargo build $B 2>&1 | grep -E "^(warning|error)|Finished"
cargo build $B --config 'profile.release.overflow-checks=true' --target-dir target/overflow-checks 2>&1 | grep -E "^(warning|error)|Finished"
cp target/overflow-checks/aarch64-unknown-qnx/release/examples/fault_device phase0/out/fault_device_ovf
IN
phase0/qnx-ssh.sh --put phase0/out/fault-probe phase0/out/fault_device_ovf \
    target/aarch64-unknown-qnx/release/examples/fault_device compare/fault-study-on-target.sh
{
  echo "# fault-study mitigations on $(phase0/qnx-ssh.sh 'uname -a' </dev/null), $(date -u +%Y-%m-%dT%H:%MZ)"
  phase0/qnx-ssh.sh 'sh /tmp/fault-study-on-target.sh mitigations' </dev/null
} | tee compare/mitigations-output.txt
