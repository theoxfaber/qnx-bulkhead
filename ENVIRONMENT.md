# QNX 8.0 development environment on an Apple Silicon Mac

How this project is built and tested on a MacBook Air M2. Every step below is
marked **verified** (we ran it and saw the output) or **not yet verified**.

> **Support status, stated plainly.** QNX's SDP 8.0 host docs say
> *"QNX SDP 8.0 doesn't support macOS"* and *"QNX SDP isn't supported on host
> systems that use ARM processors"*
> ([install_host](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.qnxsdp.quickstart/topic/install_host.html)).
> QNX's own blog, [How to Use macOS to Develop for QNX](https://qnx.software/en/blog/2026/how-to-use-macos-to-develop-for-qnx),
> documents a workaround: QNX Software Center for macOS downloads the SDP plus
> the **Linux** host tools, and those run inside an `linux/amd64` Docker
> container ([qnx/projects/docker-mac](https://gitlab.com/qnx/projects/docker-mac)).
> That is the path used here.

## Quick reference (all verified 2026-11-30)

```zsh
docker/create-container.sh                     # build image + start qnx-build
docker/run.sh phase0/qsc-setup.sh              # QSC + licence + SDP (interactive)
docker/run.sh phase0/install-packages.sh       # QEMU virt BSP, virtio, mkqnximage
docker/run.sh phase0/build-image.sh            # mkqnximage aarch64le
phase0/boot-qemu.sh                            # boot on macOS (TCG), waits for QNX
docker/run.sh phase0/build-hello.sh            # qcc hello world
phase0/qnx-ssh.sh --put phase0/out/hello-aarch64le && phase0/qnx-ssh.sh /tmp/hello-aarch64le
```

> Don't write `docker exec qnx-build bash ~/qnx-bulkhead/...`: the Mac's
> shell expands `~` to `/Users/<you>` before Docker sees it. `docker/run.sh`
> avoids that.

Observed output:

```
QNX qnxrust 8.0.0 2026/10/30-09:09:47EDT QEMU_virt aarch64le
hello from QNX: QNX 8.0.0 QEMU_virt (pid 659476)
```

## What we found along the way

| Step | What happened | Resolution |
| :--- | :--- | :--- |
| QSC download | myQNX only offered **QSC 2.0.4 for Linux** (`qnx-setup-2.0.4-*-linux.run`) | Run it *inside* the Linux container; its `qnxsoftwarecenter_clt` does everything headlessly, so no macOS GUI is needed |
| Docker | Host uses **Colima** (vz), `rosetta: true` but Rosetta wasn't installed, so amd64 ran under `qemu-x86_64` | `softwareupdate --install-rosetta`, `colima restart`, after which `rosetta` appears in binfmt_misc |
| QNX's docker-mac image | Ubuntu 20.04 (EOL) + ROS 2 + Python 3.11; several GB | `docker/Dockerfile`: Ubuntu 24.04, build tools + nightly Rust, 403 MB before Rust |
| `-syncLicenseKeys` | returned no keys although the licence was registered | `-addLicenseKey <key>` from myQNX "Registered Products", then `Activated` |
| `-installBaseline` | `Cannot find anything in local repository` | run `-mirror` first |
| `mkqnximage --arch=aarch64le` | `Host file 'startup-qemu-virt' not available` | install `com.qnx.qnx800.target.qemuvirt` (+ virtio drivers, newer mkqnximage) |
| QEMU machine | QEMU 11 removed `virt-4.2` (mkqnximage's ARMv8.0 default) | `-machine virt-7.2 -cpu cortex-a57` |
| `-accel hvf` | `Assertion failed: (isv), function hvf_handle_exception` (QNX does MMIO with instructions whose syndrome hvf can't decode) | use TCG; boots to `Startup complete` in ~5 s on an M2 |
| Networking | mkqnximage's runimage disables networking on macOS (Linux bridges only) | QEMU user networking, `hostfwd` 127.0.0.1:2222 → 22, key-only root login |

## Background

| Need | Why |
| :--- | :--- |
| ~30 GB free disk | SDP baseline is 3.6 GB; container, image and Rust builds on top |
| Colima or Docker Desktop **with Rosetta** | runs the x86_64 Linux QNX host tools at usable speed |
| `brew install qemu` (11.0.1 used) | boots the target natively on macOS |

### Licence (manual)

1. <https://www.qnx.com/getqnx>: log in or create a myQNX account, submit the
   QNX Everywhere form, and accept the non-commercial terms.
2. myQNX → Registered Products shows the SDP 8.0 non-commercial licence and its
   key. Never commit or publish that key.

### Target architecture: `aarch64le`

Same ISA as the M2 host, and representative of real QNX deployments. QEMU's
`hvf` accelerator can't run QNX (see table), so emulation is TCG either way;
TCG aarch64-on-aarch64 boots in seconds and is ample for IPC work.

## Rust toolchain (verified 2026-11-30)

- Upstream nightly (`rustc 1.102.0-nightly 2026-11-28`) in the container,
  target **`aarch64-unknown-qnx`** (`target_os = "qnx"`), Tier 3:
  `cargo build -Zbuild-std=core,alloc,std,panic_abort --target aarch64-unknown-qnx`.
- `.cargo/config.toml`: `linker = "qcc"`. rustc drives `qcc` correctly with
  no extra flags.
- **std builds and runs on the target on the first attempt** (47 s cold build
  under Rosetta). `phase1/hello-rs` prints `cfg target_os = qnx` and calls
  `libc::ChannelCreate` successfully.
- No RELRO issue was seen (no `syntax error ... unexpected` at load), so
  `-C relro_level=off` is **not** needed with this toolchain/SDP.
- libc 0.2.191's neutrino IPC declarations are available under
  `target_os = "qnx"` (not gated on `nto`), but 30 of them use `c_int` for
  `rcvid_t`, which is 64-bit in SDP 8.0 (see README).
- QSC also offers `com.ferrous.qnx800.host.linux.x86_64.rust` (Ferrous
  Systems); not needed so far.

### `_r` error conventions (measured, `phase1/abi-check.c`)

| Call | bad-argument result |
| :--- | :--- |
| `MsgReply_r`, `ConnectAttach_r` | `-ESRCH` (−3) |
| `MsgError_r`, `ChannelDestroy_r` | `+ESRCH` (3) |
| `ConnectDetach_r` | `+EINVAL` (22) |

`Errno::check_status` treats any non-zero `EOK`-style return as an error.

## Resource-manager bindings (verified 2026-11-30)

`bindgen/generate.sh` (bindgen-cli 0.73.2, Ubuntu clang 18.1.3, in qnx-build).

First attempt failed on the SDP headers:

```
sys/compiler_gnu.h:60:3: error: Endian not defined
sys/platform.h:428:3: error: not configured for target
stdint.h:49:9: error: unknown type name '_Intleast8t'   (… cascade)
```

Cause: clang 18 with `--target=aarch64-unknown-nto-qnx8.0.0` does not
predefine the macros QNX's gcc does. Fix: pass the values reported by
`qcc -Vgcc_ntoaarch64le -dM -E` (`__QNXNTO__=1 __QNX__=800 __LITTLEENDIAN__=1
__unix__ __unix __ELF__`). The resulting layouts were then checked against
`qcc` on the target (`phase1/resmgr-layout.c`); all sizes/offsets used match.
Generated for **aarch64le only**; x86_64 has not been generated or run.

**Since 2026-11-30 the bindings are generated at build time by `build.rs`**
(bindgen crate 0.73.2, same allowlists and `-D` flags, libclang 18 in
qnx-build) from the builder's own `$QNX_TARGET/usr/include`, and are no longer
committed: QNX's header notice forbids distributing "any work that includes all
or part of this software" without a licence. Building for QNX therefore needs
libclang as well as `qcc`. `bindgen/generate.sh` still writes a copy to
`target/bindgen/` for inspection.
