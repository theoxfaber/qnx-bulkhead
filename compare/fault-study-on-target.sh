#!/bin/sh
# Runs ON the QNX target as root. For each server variant and fault: start the
# server, have one client trigger the fault, then observe the server, the path
# and a second client. Prints one RESULT line per case plus the server's stderr.
#
# Every probe runs under an external 5 s watchdog. fault-probe also sets a 3 s
# alarm(), but a client REPLY-blocked on a resource manager (whose channel has
# _NTO_CHF_UNBLOCK) is only released when the server answers; a hung server
# never does, so such a probe is reported as "blocked > 5 s".
cd /tmp
FAULTS="panic index_oob none_unwrap div_zero int_overflow stack_overflow infinite_loop null_deref oom"
N=0

probe() { # sets PROBE_RES; leaves a still-blocked probe's pid in HUNG
    N=$((N + 1)); out=/tmp/probe.$N
    ./fault-probe "$@" > $out 2>&1 &
    pp=$!
    i=0
    while kill -0 $pp 2>/dev/null && [ $i -lt 5 ]; do sleep 1; i=$((i + 1)); done
    if kill -0 $pp 2>/dev/null; then
        PROBE_RES="blocked > 5 s"
        HUNG="$HUNG $pp"
    else
        PROBE_RES=$(cat $out)
    fi
}

run_case() { # variant binary path fault
    v=$1; bin=$2; dev=$3; f=$4; HUNG=""
    ./$bin $dev 2> /tmp/fs.log &
    pid=$!
    sleep 1
    probe write $dev $f; w=$PROBE_RES
    sleep 1
    if kill -0 $pid 2>/dev/null; then alive=alive; else alive=dead; fi
    probe stat $dev; p=${PROBE_RES#stat: }
    probe read $dev; r=$PROBE_RES
    echo "RESULT variant=$v fault=$f | client: $w | server: $alive | path: $p | second client: $r"
    kill -9 $pid 2>/dev/null
    wait $pid 2>/dev/null
    if [ -n "$HUNG" ]; then
        sleep 2
        for h in $HUNG; do
            if kill -0 $h 2>/dev/null; then echo "    note: probe $h still blocked after server kill"; kill -9 $h; fi
        done
        echo "    note: the blocked probes were released by killing the server"
    fi
    sleep 1
    sed 's/^/    stderr: /' /tmp/fs.log
}

if [ "${1:-}" = mitigations ]; then
    # The two tiny mitigations from FAULTS.md "What this means in practice".
    run_case rust                 fault_device     /dev/fault_rs   oom_try
    run_case rust-overflow-checks fault_device_ovf /dev/fault_rsov int_overflow
    exit 0
fi

for f in $FAULTS; do
    run_case c          c_fault            /dev/fault_c      $f
    run_case rust       fault_device       /dev/fault_rs     $f
    run_case rust-abort fault_device_abort /dev/fault_rsab   $f
done
