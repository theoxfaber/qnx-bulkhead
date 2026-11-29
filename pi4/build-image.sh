#!/bin/bash
# Inside qnx-build (docker/run.sh pi4/build-image.sh): build the BSP startup,
# stage our binaries, and make pi4/out/qemu-rpi4.ifs.
set -euo pipefail
cd "$(dirname "$0")/.."
REPO=$PWD
make -C pi4/bsp-src/src hinstall >/dev/null
make -C pi4/bsp-src/src/hardware/startup install >/dev/null
B="-Zbuild-std=core,alloc,std,panic_abort --target aarch64-unknown-qnx --release"
cargo build $B --examples 2>&1 | grep -E "^(warning|error)|Finished"
bash tools/build-tests.sh >/dev/null
qcc -Vgcc_ntoaarch64le -O2 -o phase0/out/c_fault compare/c_fault.c
qcc -Vgcc_ntoaarch64le -o phase0/out/fault-probe compare/fault-probe.c
qcc -Vgcc_ntoaarch64le -o phase0/out/client-check phase2/client-check.c
mkdir -p pi4/out/bin
T=target/aarch64-unknown-qnx/release/examples
cp $T/ping_pong $T/rcvid_width $T/rustecho $T/fault_device phase0/out/c_fault phase0/out/fault-probe phase0/out/client-check pi4/out/bin/
cp "$(awk '$1=="qnx_bulkhead"{print $2}' target/qnx-test-bins.txt)" pi4/out/bin/qnx_bulkhead-tests
cp "$(awk '$1=="on_target"{print $2}' target/qnx-test-bins.txt)" pi4/out/bin/on_target-tests
cd pi4
MKIFS_PATH="$REPO/pi4/bsp-src/install/aarch64le/boot/sys:$QNX_TARGET/aarch64le/boot/sys:$QNX_TARGET/aarch64le/sbin:$QNX_TARGET/aarch64le/usr/sbin:$QNX_TARGET/aarch64le/bin:$QNX_TARGET/aarch64le/usr/bin:$QNX_TARGET/aarch64le/lib:$QNX_TARGET/aarch64le/usr/lib:$QNX_TARGET/aarch64le/lib/dll" \
  mkifs -v qemu-rpi4.build out/qemu-rpi4.ifs 2>&1 | tail -3
ls -la out/qemu-rpi4.ifs
