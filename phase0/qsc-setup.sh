#!/bin/bash
# Phase 0: install QNX Software Center (Linux) + SDP 8.0 headlessly, INSIDE the
# qnx-build container. Run it yourself from Terminal (it is interactive):
#   docker exec -it qnx-build bash ~/qnx-ipc-rs/phase0/qsc-setup.sh
# Your password is read with `read -s`; it is never written to the log.
set -uo pipefail
LOG="$HOME/qnx-qsc/qsc-setup.log"
QSC="$HOME/qnx-qsc/qnxsoftwarecenter"
CLT="$QSC/qnxsoftwarecenter_clt"
: > "$LOG"

# 1. Install QSC itself. Shows QNX's EULA: read it, type y to accept.
if [ ! -x "$CLT" ]; then
    sh "$HOME"/qnx-qsc/installer/qnx-setup-*-linux.run --nox11 -- -t "$HOME/qnx-qsc" -d \
        || { echo "QSC install failed" | tee -a "$LOG"; exit 1; }
fi

# 2. myQNX credentials (used only for this run).
read -r -p "myQNX username (email): " QUSER
read -r -s -p "myQNX password: " QPASS; echo

run() {
    echo "+ qnxsoftwarecenter_clt $*" | tee -a "$LOG"
    "$CLT" -myqnx.user "$QUSER" -myqnx.password "$QPASS" "$@" 2>&1 | tee -a "$LOG"
    echo "[exit ${PIPESTATUS[0]}]" | tee -a "$LOG"
}

run -version
run -testConnections
run -syncLicenseKeys
run -listLicenseKeys
if [ -z "$(ls -A "$HOME/.qnx/license" 2>/dev/null)" ]; then
    echo "STOP: no licence keys on this myQNX account yet." | tee -a "$LOG"
    echo "Check myQNX > License Manager: QNX Everywhere must show as deployed to you." | tee -a "$LOG"
    exit 2
fi
run -activateAll
run -mirror                     # download package catalogue (required before install)
run -listQuery qemu
run -listQuery rust
run -installBaseline com.qnx.qnx800 -destination "$HOME/qnx800"
run -listInstalledRoots
echo "Done. Log: ~/qnx-qsc/qsc-setup.log (on the Mac)"
