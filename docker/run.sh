#!/bin/bash
# Run a script from this repo inside the qnx-build container, from macOS:
#   docker/run.sh phase0/build-image.sh
#   docker/run.sh phase0/qsc.sh -destination ~/qnx800 -installPackage ...
# Paths are relative to the repo root. The SDP environment is sourced first.
# Interactive (-it) when run from a terminal, so qsc-setup.sh can prompt.
set -euo pipefail
[ $# -ge 1 ] || { echo "usage: $0 <repo-relative script> [args...]" >&2; exit 1; }
TTY=(-i); [ -t 0 ] && [ -t 1 ] && TTY=(-it)
exec docker exec "${TTY[@]}" qnx-build bash -c \
    'source "$HOME/qnx800/qnxsdp-env.sh" >/dev/null 2>&1 || true; cd "$HOME/qnx-bulkhead" && script=$1 && shift && exec bash "$script" "$@"' \
    _ "$@"
