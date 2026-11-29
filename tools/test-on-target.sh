#!/bin/bash
# From macOS with the VM booted (phase0/boot-qemu.sh): build all cargo test
# binaries for aarch64-unknown-qnx in qnx-build, copy them to the QNX target
# and run them there. Output also goes to tests/on-target-output.txt.
# Exit status is non-zero if any test binary fails.
set -uo pipefail
cd "$(dirname "$0")/.."
OUT=tests/on-target-output.txt
docker/run.sh tools/build-tests.sh > /dev/null || { echo "build failed" >&2; exit 1; }
status=0
exec > >(tee "$OUT") 2>&1
echo "# cargo test on QNX 8.0 aarch64le ($(phase0/qnx-ssh.sh 'uname -r -m' 2>/dev/null)), $(date -u +%Y-%m-%dT%H:%MZ)"
expected=$(wc -l < target/qnx-test-bins.txt | tr -d ' ')
ran=0
# The list is read on fd 3: ssh would otherwise swallow the loop's stdin.
while read -r name path <&3; do
    ran=$((ran + 1))
    phase0/qnx-ssh.sh 'rm -rf /tmp/qbt && mkdir /tmp/qbt'
    phase0/qnx-ssh.sh --put "$path" >/dev/null
    bin=$(basename "$path")
    phase0/qnx-ssh.sh "mv /tmp/$bin /tmp/qbt/ && cd /tmp/qbt"
    echo; echo "## $name ($bin)"
    phase0/qnx-ssh.sh "cd /tmp/qbt && ./$bin --test-threads=1 2>&1" || status=1
done 3< target/qnx-test-bins.txt
if [ "$ran" != "$expected" ]; then
    echo "# ran $ran of $expected test binaries"; status=1
fi
echo; echo "# test binaries run: $ran of $expected"
echo "# overall: $([ $status = 0 ] && echo PASS || echo FAIL)"
exit $status
