#!/bin/bash
# Boot the aarch64le QNX 8.0 image (built by mkqnximage in the qnx-build
# container) natively on macOS with QEMU.
#
#   phase0/boot-qemu.sh [tcg|hvf]     # default: tcg
#
# Mirrors mkqnximage's qemu/runimage for --arch=aarch64le, except:
#   * machine virt-7.2: QEMU 11 removed virt-4.2, which runimage uses for ARMv8.0
#   * user-mode networking with ssh forwarded to localhost:2222 (runimage
#     disables networking on macOS because it only knows Linux bridges)
#   * serial console is written to out/vm/serial.log; QEMU runs in background
set -euo pipefail
ACCEL="${1:-tcg}"
VM="$(cd "$(dirname "$0")" && pwd)/out/vm"
cd "$VM"

case "$ACCEL" in
    tcg) machine_args=(-machine virt-7.2 -cpu cortex-a57 -accel tcg) ;;
    hvf) machine_args=(-machine virt-7.2 -cpu host -accel hvf) ;;
    *) echo "usage: $0 [tcg|hvf]" >&2; exit 1 ;;
esac

[ -f output/qemu.pid ] && kill "$(cat output/qemu.pid)" 2>/dev/null && sleep 1
rm -f serial.log

qemu-system-aarch64 \
    "${machine_args[@]}" -smp 2 -m 1G \
    -drive file=output/disk-qemu.vmdk,if=none,id=drv0 -device virtio-blk-device,drive=drv0 \
    -netdev user,id=net0,hostfwd=tcp:127.0.0.1:2222-:22 -device virtio-net-device,netdev=net0 \
    -object rng-random,filename=/dev/urandom,id=rng0 -device virtio-rng-device,rng=rng0 \
    -kernel output/ifs.bin \
    -display none -serial file:serial.log -monitor none \
    -pidfile output/qemu.pid -daemonize

echo "QEMU started ($ACCEL), pid $(cat output/qemu.pid). Console: $VM/serial.log"
for _ in $(seq 1 120); do
    grep -q "Startup complete" serial.log 2>/dev/null && break
    sleep 1
done
grep -q "Startup complete" serial.log && tail -1 serial.log || { echo "QNX did not finish booting in 120 s; see serial.log" >&2; exit 1; }
echo "ssh: ssh -i $(dirname "$VM")/qnxvm_key -p 2222 -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null root@127.0.0.1"
