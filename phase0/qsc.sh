#!/bin/bash
# Run any qnxsoftwarecenter_clt command with your myQNX login, inside qnx-build:
#   docker exec -it qnx-build bash ~/qnx-ipc-rs/phase0/qsc.sh <clt args...>
# The password is read hidden and never logged. Output is appended to
# ~/qnx-qsc/qsc.log so it can be reviewed afterwards.
set -uo pipefail
CLT="$HOME/qnx-qsc/qnxsoftwarecenter/qnxsoftwarecenter_clt"
LOG="$HOME/qnx-qsc/qsc.log"
read -r -p "myQNX username (email): " QUSER
read -r -s -p "myQNX password: " QPASS; echo
echo "+ qnxsoftwarecenter_clt $* ($(date -u +%FT%TZ))" | tee -a "$LOG"
"$CLT" -myqnx.user "$QUSER" -myqnx.password "$QPASS" "$@" 2>&1 | tee -a "$LOG"
echo "[exit ${PIPESTATUS[0]}]" | tee -a "$LOG"
