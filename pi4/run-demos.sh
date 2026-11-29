#!/bin/ksh
# Runs at boot inside the image for QEMU's Raspberry Pi 4 board model and
# prints everything to the serial console between BEGIN/END markers.
cd /tmp
echo "=== QB-PI4 BEGIN"
uname -a
pidin info | head -3
echo "=== unit tests";        /proc/boot/qnx_bulkhead-tests --test-threads=1 2>&1 | grep -E "^test |test result"
echo "=== integration tests"; /proc/boot/on_target-tests --test-threads=1 2>&1 | grep -E "^test |test result"
echo "=== ping_pong";         /proc/boot/ping_pong
echo "=== rcvid_width";       /proc/boot/rcvid_width
echo "=== rustecho"
/proc/boot/rustecho 2> /tmp/rustecho.log &
P=$!; sleep 1
echo "hello from QEMU's Raspberry Pi 4 board model" > /dev/rustecho
cat /dev/rustecho
DEV=/dev/rustecho /proc/boot/client-check "panic now"
kill -0 $P && echo "rustecho pid $P still running"
cat /dev/rustecho
kill $P
echo "=== fault study (panic)"
for v in "c_fault /dev/fault_c" "fault_device /dev/fault_rs"; do
    set -- $v
    /proc/boot/$1 $2 2>/dev/null & S=$!; sleep 1
    echo "$1: $(/proc/boot/fault-probe write $2 panic)"
    sleep 1
    if kill -0 $S 2>/dev/null; then echo "$1: server alive"; else echo "$1: server dead"; fi
    echo "$1: second client: $(/proc/boot/fault-probe read $2)"
    kill -9 $S 2>/dev/null
done
echo "=== QB-PI4 END"
