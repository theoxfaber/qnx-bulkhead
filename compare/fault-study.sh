#!/bin/bash
# From macOS with the VM booted: build the C and Rust fault devices (Rust twice:
# default unwinding and panic = "abort"), run the study on the QNX target,
# save compare/fault-study-output.txt and regenerate compare/FAULTS.md's table.
set -euo pipefail
cd "$(dirname "$0")/.."
docker/run.sh /dev/stdin <<'IN'
set -e
qcc -Vgcc_ntoaarch64le -Wall -Wextra -O2 -o phase0/out/c_fault compare/c_fault.c
qcc -Vgcc_ntoaarch64le -Wall -Wextra -o phase0/out/fault-probe compare/fault-probe.c
B="-Zbuild-std=core,alloc,std,panic_abort --target aarch64-unknown-qnx --release --example fault_device"
cargo build $B 2>&1 | grep -E "^(warning|error)|Finished"
cargo build $B --config 'profile.release.panic="abort"' --target-dir target/panic-abort 2>&1 | grep -E "^(warning|error)|Finished"
cp target/panic-abort/aarch64-unknown-qnx/release/examples/fault_device phase0/out/fault_device_abort
IN
phase0/qnx-ssh.sh --put phase0/out/c_fault phase0/out/fault-probe phase0/out/fault_device_abort \
    target/aarch64-unknown-qnx/release/examples/fault_device compare/fault-study-on-target.sh
{
  echo "# fault study on $(phase0/qnx-ssh.sh 'uname -a' </dev/null), $(date -u +%Y-%m-%dT%H:%MZ)"
  phase0/qnx-ssh.sh 'sh /tmp/fault-study-on-target.sh' </dev/null
} | tee compare/fault-study-output.txt
python3 -I compare/fault_table.py compare/fault-study-output.txt compare/FAULTS.md
