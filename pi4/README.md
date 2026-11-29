# Stretch goal: QEMU's Raspberry Pi 4 board model

The crate's tests and demos, run on **QEMU's Raspberry Pi 4 board model**
(`qemu-system-aarch64 -M raspi4b`, emulated Cortex-A72) with QNX 8.0 booted
by the startup program from QNX's open-source Pi 4 BSP,
[qnx/bsp_raspberrypi-bcm2711-rpi4](https://github.com/qnx/bsp_raspberrypi-bcm2711-rpi4),
instead of QEMU's generic `virt` board. This is an emulated board model; it has
not been run on Raspberry Pi hardware.

## Result (2026-11-30, [raspi4b-output.txt](raspi4b-output.txt))

Booted to the end of the demo script in about 10 s on stock QEMU 11.0.1 (no
patched QEMU needed). On the serial console:

- unit tests `5 passed`, integration tests `17 passed`;
- `ping_pong` and `rcvid_width` give the same 64-bit receive IDs as on `virt`;
- `rustecho`: the panicking write gets `errno 5 (Input/output error)` and the
  server keeps running;
- fault study, panic case: C server dead (`errno 3`), Rust server alive
  (`errno 5`, second client served).

QNX's `uname -a` reports the machine as `RaspberryPi4B`, the name the BSP's
startup reads from the board model.

## Run it

```sh
docker/run.sh pi4/build-image.sh   # builds BSP startup, our binaries, pi4/out/qemu-rpi4.ifs
pi4/boot-and-run.sh                # boots -M raspi4b, captures both UARTs -> pi4/raspi4b-output.txt
```

`build-image.sh` expects the BSP cloned at `pi4/bsp-src` (git-ignored):
`git clone https://github.com/qnx/bsp_raspberrypi-bcm2711-rpi4 pi4/bsp-src`.

## How it differs from the `virt` setup

- **No network.** Upstream QEMU's `raspi4b` has no PCIe or GENET Ethernet, so
  there's no SSH. The test binaries are built into the boot image
  ([qemu-rpi4.build](qemu-rpi4.build)) and [run-demos.sh](run-demos.sh) runs
  them at boot, printing between `=== QB-PI4 BEGIN` / `END` markers.
- **Two UARTs.** BSP startup's default debug port is the mini-UART (QEMU's
  serial 1, `uart1` in the output). The QNX console is the PL011 UART0 at
  `0xfe201000` via the SDP's `devc-serpl011` (QEMU's serial 0, `uart0`). The
  BSP's own image uses the mini-UART driver, which the git BSP ships only as
  source. An earlier public setup (eclipse-score/toolchains_qnx) also used
  the PL011.
- **Trimmed image.** Watchdog (`-W`/`wdtkick`), PCI, USB, SD, SPI, I2C and
  networking are removed. QEMU itself warns that it disabled the DTB's
  `brcm,bcm2711-pcie`, `-rng200` and `-thermal` nodes.
- **Device tree:** `bcm2711-rpi-4-b.dtb` from the Raspberry Pi firmware repo,
  downloaded by `boot-and-run.sh`, not committed.

## Problems hit (in order)

1. `startup.h: No such file or directory`: the BSP's headers have to be
   installed first (`make -C src hinstall`, then build startup).
2. `Host file 'cat' not available`: QNX 8.0 ships `cat`, `ls`, `sleep` and
   others as `toybox` links, as the BSP's build file does.
3. `ldd:FATAL: Could not load library libsecpol.so.1` (and `libfsnotify.so.1`):
   the trimmed image lacked libraries. Fixed by adding the full transitive
   `NEEDED` set (`libsecpol.so.1`, `libfsnotify.so.1`, `libz.so.2`).

## Licences

- **BSP:** Apache-2.0 ([copy](LICENSE-APACHE-2.0-bsp_raspberrypi-bcm2711-rpi4));
  its `source.xml` says "QDL and Apache II". [qemu-rpi4.build](qemu-rpi4.build)
  is derived from the BSP's `images/rpi4.build` and says so, with its changes,
  in its header. The BSP README classes it as "Experimental Software… intended
  for evaluation or proof-of-concept purposes" under the QNX Development
  License Agreement; an emulated proof of concept fits that description.
- **QNX SDP binaries** in the image (kernel, libc, ksh, toybox, devc-serpl011,
  …) come from our QNX Everywhere non-commercial licence. Neither they nor the
  image are committed. The full text of the QNX Development License Agreement
  could not be read here (its download page shows only the title), so whether
  a hackathon with cash prizes counts as non-commercial use **was not
  verified from the licence text**. Confirm with QNX or the hackathon rules.
- **Device tree:** Linux device-tree source (GPL-2.0), as built and shipped
  by the Raspberry Pi firmware repo. Downloaded at run time, not
  redistributed.
