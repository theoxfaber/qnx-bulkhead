# QNX 8.0 on aarch64 from an Apple Silicon Mac, with upstream Rust

A start-to-finish path from a MacBook (M-series) to Rust code running on
QNX 8.0 aarch64le, with tests that execute on the target. Every step was run
on a MacBook Air M2 (macOS 27.0) between 2026-11-29 and 2026-11-30; the problems
hit along the way are in [ENVIRONMENT.md](../ENVIRONMENT.md), and exact
versions in [VERSIONS.md](../VERSIONS.md).

> **Support status.** QNX's SDP 8.0 docs say *"QNX SDP 8.0 doesn't support
> macOS"* and *"QNX SDP isn't supported on host systems that use ARM
> processors."* This guide works within that: the SDP's **Linux x86_64** host
> tools run in a Docker container (Rosetta), and only QEMU runs natively on
> the Mac. It is a working route, not a QNX-supported one.

## The shape of it

```
macOS (arm64)
├── Docker/Colima + Rosetta ── qnx-build container (linux/amd64)
│     QNX Software Center CLI, SDP 8.0 (qcc, mkqnximage, headers),
│     Rust nightly-2026-11-29 for aarch64-unknown-qnx, bindgen
└── qemu-system-aarch64 (TCG) ── QNX 8.0 aarch64le, ssh on 127.0.0.1:2222
```

Why **aarch64le**: it matches the Mac's ISA and QNX's ARM-based automotive and
industrial hardware. QEMU's `hvf` accelerator does **not** boot this image
(`Assertion failed: (isv)`), so QEMU runs in TCG software emulation. Even so,
QNX boots to `Startup complete` in about 5 s.

Why **upstream Rust**: Rust's own target `aarch64-unknown-qnx`
(`target_os = "qnx"`) builds `std` from source with `-Zbuild-std`, links with
QNX's `qcc`, and works with crates.io `libc` 0.2.191 unmodified. No QNX-specific
Rust package is needed.

## 1. Prerequisites (once)

- About 30 GB free disk.
- `brew install qemu colima docker` (or Docker Desktop), and Rosetta:
  `softwareupdate --install-rosetta`. With Colima, use `vmType: vz` and
  `rosetta: true`, then `colima restart`. Check with
  `colima ssh -- ls /proc/sys/fs/binfmt_misc/`: it must list `rosetta`.
  Without Rosetta, x86_64 tools fall back to `qemu-x86_64` emulation and
  everything is several times slower.
- A free **QNX Everywhere** licence at <https://www.qnx.com/getqnx> (myQNX
  account). Its key is under myQNX → Registered Products. Keep it private.

## 2. Build container and SDP (once)

```sh
git clone <this repo> qnx-bulkhead && cd qnx-bulkhead
docker/create-container.sh                 # measured: 6 min 47 s from scratch
docker/run.sh phase0/qsc-setup.sh          # EULA, myQNX login, SDP 8.0 -> ~/qnx800 (3.6 GB)
docker/run.sh phase0/install-packages.sh   # QEMU virt BSP, virtio drivers, mkqnximage 0.6
```

- myQNX only offered QNX Software Center **for Linux**; its command-line client
  (`qnxsoftwarecenter_clt`) does everything headlessly inside the container.
- If `-syncLicenseKeys` finds nothing although myQNX lists your licence, add
  it directly: `docker/run.sh phase0/qsc.sh -addLicenseKey <key>`.
- The base SDP has no aarch64 QEMU board support (`startup-qemu-virt`);
  `install-packages.sh` adds it.

## 3. Target image and boot

```sh
docker/run.sh phase0/build-image.sh        # mkqnximage --type=qemu --arch=aarch64le
phase0/boot-qemu.sh                        # boots under TCG, waits for "Startup complete"
phase0/qnx-ssh.sh uname -a                 # QNX qnxrust 8.0.0 ... QEMU_virt aarch64le
```

- QEMU 11 dropped the `virt-4.2` machine that `mkqnximage` uses for ARMv8.0;
  `boot-qemu.sh` uses `-machine virt-7.2 -cpu cortex-a57`.
- `mkqnximage`'s own runner disables networking on macOS (it only knows Linux
  bridges). `boot-qemu.sh` uses QEMU user networking with SSH forwarded to
  `127.0.0.1:2222`, key-only root login with a key generated in `phase0/out/`.

## 4. Rust on the target

```sh
docker/run.sh phase0/build-hello.sh        # C first: proves qcc end to end
tools/test-on-target.sh                    # every cargo test binary, run on QNX
```

- `rust-toolchain.toml` pins `nightly-2026-11-29`; `.cargo/config.toml` sets
  `linker = "qcc"`. The first `-Zbuild-std` build of `std` took 47 s in the
  container.
- `tools/test-on-target.sh` builds the test binaries in the container
  (`cargo test --no-run`), copies each to the target and runs it there, and
  fails unless every binary ran and passed. The container can't reach the
  VM's SSH port (it's bound to the Mac's localhost), so the Mac side does
  the copying instead of a cargo `runner`.
- No RELRO-related load failure was seen with this toolchain.

## 5. Things that will bite you

| Symptom | Cause | Fix |
| :--- | :--- | :--- |
| `docker exec qnx-build bash ~/...: No such file` | the Mac's shell expands `~` before Docker | use `docker/run.sh <script>` |
| `Endian not defined` from bindgen | clang lacks QNX gcc's predefines | pass `-D__QNXNTO__=1 -D__QNX__=800 -D__LITTLEENDIAN__=1 -D__unix__ -D__unix -D__ELF__` (`bindgen/generate.sh`) |
| your resource manager's own process gets `ENOENT` on its path | QNX skips a server resolving its own path | `Builder::allow_self_resolution(true)` (`_RESMGR_FLAG_SELF`), and don't open it from the dispatch thread |
| a client with a timeout still hangs on a looping server | resmgr channels use `_NTO_CHF_UNBLOCK`; the server must acknowledge | watchdog the server; see [compare/FAULTS.md](../compare/FAULTS.md) |
| `MsgError_r` "succeeds" on a bad rcvid | some `_r` calls return `+errno`, others `-errno` | treat any non-zero `EOK`-style return as an error (`Errno::check_status`) |
| an `ssh` inside `while read` ends the loop early | `ssh` reads the loop's stdin | read the list on another fd (`tools/test-on-target.sh`) |
