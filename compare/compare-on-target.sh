#!/bin/sh
# Runs ON the QNX target as root. Same client steps against the C and the Rust
# echo resource managers; only the server binary and path differ.
cd /tmp
step() { echo "\$ $*"; sh -c "$*" 2>&1; echo "[exit $?]"; }

for pair in "c_echo /dev/c_echo" "rustecho /dev/rustecho"; do
    set -- $pair; SRV=$1; DEV=$2; export DEV
    echo; echo "################ $SRV ($DEV)"
    ./$SRV 2> /tmp/$SRV.log &
    PID=$!; sleep 1
    step "echo hello > $DEV && echo appended >> $DEV && cat $DEV"
    step "on -u qnxuser sh -c 'echo intruder > $DEV'"
    step "./client-check --raw"
    step "./client-check 'panic now'"
    sleep 1
    step "kill -0 $PID && echo 'server $PID still running' || echo 'server $PID is gone'"
    step "cat $DEV"
    step "ls -l $DEV"
    kill $PID 2>/dev/null; sleep 1
    echo "---- $SRV stderr"; cat /tmp/$SRV.log
done
