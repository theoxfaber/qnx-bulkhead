#!/bin/bash
# Install the extra SDP 8.0 packages the aarch64le QEMU image needs (Phase 0).
# Run from macOS:  docker/run.sh phase0/install-packages.sh   (asks for myQNX login)
set -euo pipefail
exec bash "$(dirname "$0")/qsc.sh" -destination "$HOME/qnx800" -installPackage \
    com.qnx.qnx800.target.qemuvirt,com.qnx.qnx800.target.driver.virtio,com.qnx.qnx800.target.net.devsvirtio,com.qnx.qnx800.host.mkqnximage
