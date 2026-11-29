#!/bin/bash
# From macOS: boot pi4/out/qemu-rpi4.ifs on QEMU's Raspberry Pi 4 board model
# (-M raspi4b) and capture both UARTs. There is no network in this board
# model; the demos run from the image and print between QB-PI4 markers.
#   serial 0 -> pi4/out/uart0.log  (PL011 UART0, 0xfe201000: the QNX console)
#   serial 1 -> pi4/out/uart1.log  (mini-UART: startup's default debug port)
# The device tree (bcm2711-rpi-4-b.dtb, GPL-2.0 Linux DT source, built and
# shipped by the Raspberry Pi firmware repo) is downloaded, never committed.
set -euo pipefail
cd "$(dirname "$0")/out"
DTB=bcm2711-rpi-4-b.dtb
[ -f "$DTB" ] || curl -sSfL -o "$DTB" "https://raw.githubusercontent.com/raspberrypi/firmware/master/boot/$DTB"
rm -f uart0.log uart1.log qemu.pid
qemu-system-aarch64 -M raspi4b -kernel qemu-rpi4.ifs -dtb "$DTB" \
    -serial file:uart0.log -serial file:uart1.log \
    -display none -monitor none -pidfile qemu.pid -daemonize
start=$(date +%s); limit=${PI4_TIMEOUT:-600}
until grep -q "=== QB-PI4 END" uart0.log uart1.log 2>/dev/null; do
    if [ $(( $(date +%s) - start )) -ge "$limit" ]; then echo "TIMEOUT after ${limit}s"; break; fi
    sleep 5
done
echo "elapsed: $(( $(date +%s) - start ))s"
kill "$(cat qemu.pid)" 2>/dev/null || true
{
  echo "# QEMU's Raspberry Pi 4 board model (qemu-system-aarch64 -M raspi4b), $(qemu-system-aarch64 --version | head -1)"
  echo "# image: pi4/out/qemu-rpi4.ifs; boot to END marker: $(( $(date +%s) - start ))s"
  for f in uart0.log uart1.log; do echo "===== $f"; tr -d '\r' < "$f" | tr -d '\021'; done
} | tee ../raspi4b-output.txt
