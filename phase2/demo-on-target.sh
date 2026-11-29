#!/bin/sh
# Runs ON the QNX target as root (copied to /tmp by phase2/run-on-target.sh).
cd /tmp
step() { echo; echo "\$ $*"; sh -c "$*" 2>&1; echo "[exit $?]"; }

./rustecho 2> /tmp/rustecho.log &
SRV=$!
sleep 1
step 'ls -l /dev/rustecho'
step 'echo "hello from rust" > /dev/rustecho'
step 'cat /dev/rustecho'
step 'echo "appended line" >> /dev/rustecho'
step 'cat /dev/rustecho'
step 'ls -l /dev/rustecho'
step 'on -u qnxuser cat /dev/rustecho'
step 'on -u qnxuser sh -c "echo intruder > /dev/rustecho"'
step 'echo "panic please" > /dev/rustecho'
step './client-check "panic now"'
step 'kill -0 '$SRV' && echo "server pid '$SRV' still running"'
step 'cat /dev/rustecho'
step 'echo "still alive after panic" > /dev/rustecho && cat /dev/rustecho'
step './client-check "size check"'
step './client-check --raw'
kill $SRV; sleep 1
step 'ls -l /dev/rustecho'
echo; echo "===== server stderr (/tmp/rustecho.log)"; cat /tmp/rustecho.log
