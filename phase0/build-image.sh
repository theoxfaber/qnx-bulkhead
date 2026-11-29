#!/bin/bash
# Build the aarch64le QNX 8.0 QEMU image. Run INSIDE qnx-build:
#   docker exec qnx-build bash ~/qnx-ipc-rs/phase0/build-image.sh
# Needs SDP packages: com.qnx.qnx800 (baseline), com.qnx.qnx800.target.qemuvirt,
# com.qnx.qnx800.target.driver.virtio, com.qnx.qnx800.target.net.devsvirtio,
# com.qnx.qnx800.host.mkqnximage (0.6.0).
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
source "$HOME/qnx800/qnxsdp-env.sh" >/dev/null
[ -f "$HERE/out/qnxvm_key.pub" ] || ssh-keygen -q -t ed25519 -N '' -C qnx-vm -f "$HERE/out/qnxvm_key"
mkdir -p "$HERE/out/vm" && cd "$HERE/out/vm"
mkqnximage --clean --type=qemu --arch=aarch64le --hostname=qnxrust \
    --ssh-ident="$HERE/out/qnxvm_key.pub" --noprompt
ls -la output/ifs.bin output/disk-qemu
