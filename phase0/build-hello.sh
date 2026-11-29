#!/bin/bash
# Phase 0: cross-compile hello.c for the QNX target.
# Run INSIDE the qnx-build Docker container (see ENVIRONMENT.md), e.g.:
#   docker exec -it qnx-build bash -lc "$HOME/Documents/qnx-ipc-rs/phase0/build-hello.sh"
set -euo pipefail

ARCH="${1:-aarch64le}"   # aarch64le (default) or x86_64
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$HERE/out"

# shellcheck disable=SC1091
source "$HOME/qnx800/qnxsdp-env.sh"
mkdir -p "$OUT"

qcc -Vgcc_nto"$ARCH" -Wall -Wextra -O2 -o "$OUT/hello-$ARCH" "$HERE/hello.c"
file "$OUT/hello-$ARCH"
echo "built: $OUT/hello-$ARCH"
