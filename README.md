# qnx-bulkhead

Safe Rust for **QNX OS 8.0 on ARM (aarch64le)**: native message passing and
resource managers, built with **upstream Rust** and tested **on the QNX
target**, with a measured answer to one question: *when the device code behind
a QNX service has a bug, does the service survive?*

QNX is a microkernel: drivers, filesystems and services are ordinary
processes that talk through synchronous `MsgSend` / `MsgReceive` / `MsgReply`.
Written directly against the C API, such a service needs `unsafe` FFI, C
callback tables, and manual tracking of pointers the C library keeps. This
crate wraps that in safe Rust, built and verified on **QNX 8.0 aarch64le**
with upstream Rust. It is not the only such project: see
[PRIOR-ART.md](PRIOR-ART.md#4-existing-rust-work-on-qnx-native-ipc), which
credits [jakethehoffer/qnx-ipc](https://github.com/jakethehoffer/qnx-ipc)
(broader message-passing coverage, x86_64) and states the differences.

```rust
use qnx_bulkhead::resmgr::{Builder, Device};

struct Echo(Vec<u8>);

impl Device for Echo {
    fn read(&mut self, offset: u64, buf: &mut [u8]) -> qnx_bulkhead::Result<usize> { /* ... */ }
    fn write(&mut self, offset: u64, data: &[u8]) -> qnx_bulkhead::Result<usize> { /* ... */ }
}

Builder::new("/dev/rustecho").permissions(0o666).attach(Echo(vec![]))?.run()?;
```

After that, `echo hi > /dev/rustecho` and `cat /dev/rustecho` from any process
on the system are served by Rust code.

## Status

Verified on **QNX OS 8.0, aarch64le, under QEMU** only. The
resource-manager bindings are generated for aarch64le only; on any other
target (including QNX x86_64, untested) `resmgr::Builder::attach` returns
`ENOSYS`.

- **Fault study** ([compare/FAULTS.md](compare/FAULTS.md)): nine one-line
  device bugs in identical C and Rust resource managers, measured on the
  target, run twice with identical results. Rust contains **4 of 9** (panic,
  out-of-bounds, `unwrap` on `None`, divide by zero): that client gets `EIO`,
  and the service keeps serving everyone else. The same four in C kill the
  server or silently return wrong values. Rust does **not** contain stack
  overflow, an infinite loop, `unsafe` NULL dereference, integer overflow in
  release builds, or out-of-memory (where the C `malloc` check does better).
  Built with `panic = "abort"`, it contains none of them.
- **On-target tests:** `tools/test-on-target.sh` runs every `cargo test`
  binary on the QNX target: 22 pass ([output](tests/on-target-output.txt)).
- **Upstream Rust on QNX 8.0 aarch64:** `aarch64-unknown-qnx`, pinned
  nightly, `-Zbuild-std`, crates.io `libc` 0.2.191, from an Apple Silicon Mac
  ([docs/apple-silicon-guide.md](docs/apple-silicon-guide.md)).
- **QEMU's Raspberry Pi 4 board model:** the same tests and demos also pass on
  `-M raspi4b` (emulated Cortex-A72), booted with QNX's open-source Pi 4 BSP
  startup ([pi4/README.md](pi4/README.md)). Emulated board only, no hardware.
- **For judges:** [PROOF.md](PROOF.md) maps each claim to the code and the
  verbatim on-target output line; `python3 tools/check-proof.py` re-checks
  all 65 quotes.
- **Prior work:** [jakethehoffer/qnx-ipc](https://github.com/jakethehoffer/qnx-ipc)
  covers more of message passing (x86_64); see
  [PRIOR-ART.md](PRIOR-ART.md#4-existing-rust-work-on-qnx-native-ipc).

| Milestone | State |
| :--- | :--- |
| M0 environment: SDP 8.0 on macOS via Docker, aarch64le QEMU target, C hello world | done |
| M1 message passing: `Channel`, `Connection`, `ReplyToken`, receiving pulses | done |
| M2 resource manager: `Builder` / `Device` / `ResourceManager`, `/dev/rustecho` | done (aarch64le) |
| M3 evidence: PROOF.md, C comparison, clean-clone reproduction | done |
| M4 fault study + on-target `cargo test` + Apple Silicon guide | done |

### Message passing on the target (`phase1/run-output.txt`, L14–26)

```
main: channel 1 created
main: connected, coid 0x40000001
server: round 1: 4 of 4 bytes from pid 16117780, rcvid 0x4000000100000001
client: round 1: status 42, reply "pong"
server: round 2: 64 of 200 bytes from pid 16117780, rcvid 0x4001000100000001
server: read_at fetched 200 bytes, byte sum 19900
client: round 2: server summed 19900, expected 19900, match: true
server: round 3: 11 of 11 bytes from pid 16117780, rcvid 0x4002000100000001
client: round 3: error as expected: Errno(1) (EPERM = 1)
server: round 4: 9 of 9 bytes from pid 16117780, rcvid 0x4003000100000001
server: dropping ReplyToken without replying
client: round 4: error as expected: Errno(5) (EIO = 5)
main: all 4 rounds done
```

### QNX 8.0 receive IDs are 64-bit; `libc` truncates them (L29–32)

`<sys/neutrino.h>` in SDP 8.0 has `typedef _Int64t rcvid_t;`, but `libc`
0.2.191 declares receive IDs as `c_int` in 30 functions:

```
rcvid via SDP 8.0 header type (i64):   4611686022722355201  0x4000000100000001
rcvid via libc 0.2.191 type (c_int):                     1  0x0000000000000001
fits in i32: false
upper 32 bits lost by libc's declaration: 0x40000001
```

In the transcript above, successive messages differ only in the upper 32 bits
(`0x4000…`, `0x4001…`, …), so libc's truncated IDs would all be `1`. Tracked
upstream as [rust-lang/libc#5552](https://github.com/rust-lang/libc/issues/5552)
(fix: [#5571](https://github.com/rust-lang/libc/pull/5571)). Until that ships,
this crate declares the four receive-ID calls it uses with header-correct types
in a private `sys` module.

### Resource manager on the target (`phase2/demo-output.txt`)

`rustecho` runs as root and serves `/dev/rustecho` (mode 0644). Each command
is an ordinary shell command whose `open`/`read`/`write` became a QNX message
to the Rust process. Verbatim except that `[exit N]` lines are dropped.
`client-check` (`phase2/client-check.c`) prints exactly what `write()`
returns; `--raw` sends hand-built `_IO_WRITE64`, `_IO_READ64` and a forged
`_IO_WRITE` straight to the fd.

```
$ ls -l /dev/rustecho
crw-r--r--  1 root root 0,   1 2026-11-29 22:22 /dev/rustecho
$ echo "hello from rust" > /dev/rustecho
$ cat /dev/rustecho
hello from rust
$ echo "appended line" >> /dev/rustecho
$ cat /dev/rustecho
hello from rust
appended line
$ ls -l /dev/rustecho
crw-r--r--  1 root root 0,   1 2026-11-29 22:22 /dev/rustecho
$ on -u qnxuser cat /dev/rustecho
hello from rust
appended line
$ on -u qnxuser sh -c "echo intruder > /dev/rustecho"
sh: cannot create /dev/rustecho: Permission denied
$ echo "panic please" > /dev/rustecho
$ ./client-check "panic now"
stat: st_size=30 mode=20644
write("panic now"): -1, errno 5 (Input/output error)
stat: st_size=30
$ kill -0 16236565 && echo "server pid 16236565 still running"
server pid 16236565 still running
$ cat /dev/rustecho
hello from rust
appended line
$ echo "still alive after panic" > /dev/rustecho && cat /dev/rustecho
still alive after panic
$ ./client-check "size check"
stat: st_size=24 mode=20644
write("size check"): 10 bytes
stat: st_size=10
$ ./client-check --raw
_IO_WRITE64 nbytes=9: MsgSend -> 9
_IO_READ64  nbytes=64: MsgSend -> 9, data "via write"
_IO_WRITE claiming 100, carrying 5: MsgSend -> -1, errno 77 (Bad message)
$ ls -l /dev/rustecho
ls: /dev/rustecho: No such file or directory
```

Server stderr (L90–98). There are two panics, one per panicking client (the
shell `echo`, then `client-check`). Each is caught at the `extern "C"`
boundary, and the following requests are served normally:

```
thread 'main' (1) panicked at examples/rustecho.rs:36:13:
deliberate panic in Device::write (demo)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

thread 'main' (1) panicked at examples/rustecho.rs:36:13:
deliberate panic in Device::write (demo)
rustecho: read  offset   0 -> 30 bytes
rustecho: read  offset  30 -> 0 bytes
rustecho: write offset   0 <- 24 bytes (size now 24)
```

## Build and run

Everything below was run, in this order, from a clean clone on a MacBook Air
M2 (2026-11-30). Exact versions: [VERSIONS.md](VERSIONS.md). Details and
every problem hit along the way: [ENVIRONMENT.md](ENVIRONMENT.md).

**What you need**

- **QNX SDP 8.0** with a free [QNX Everywhere](https://www.qnx.com/getqnx)
  non-commercial licence (myQNX account).
- macOS on Apple Silicon with Docker (Colima or Docker Desktop) **with Rosetta**,
  and `brew install qemu`. The SDP host tools are x86_64 Linux and run in
  the `qnx-build` container.
- Target: **QNX 8.0 aarch64le in QEMU** (`-machine virt-7.2 -cpu cortex-a57`,
  TCG), image built by QNX's `mkqnximage`.
- Toolchain: Rust `nightly-2026-11-29` (pinned in `rust-toolchain.toml`),
  target `aarch64-unknown-qnx` (Tier 3, `-Zbuild-std`), linked by QNX `qcc`
  (gcc 12.2.0) via `.cargo/config.toml`.

**One-time setup** (about 30 GB free disk; the QNX steps prompt for your
myQNX login and the QNX EULA)

```sh
git clone https://github.com/theoxfaber/qnx-bulkhead qnx-bulkhead && cd qnx-bulkhead
docker/create-container.sh                 # build + start the qnx-build container
docker/run.sh phase0/qsc-setup.sh          # QNX Software Center, licence, SDP 8.0 -> ~/qnx800
docker/run.sh phase0/install-packages.sh   # QEMU virt BSP, virtio drivers, mkqnximage 0.6
docker/run.sh phase0/build-image.sh        # aarch64le QNX image (mkqnximage)
```

`create-container.sh` and `build-image.sh` were re-run from the clean clone.
`qsc-setup.sh` and `install-packages.sh` did their work in Phase 0 (same
scripts, older `docker exec` invocation); re-running them re-downloads from
QNX with your login, so only the `docker/run.sh` → `qsc.sh` path was
re-tested (`qsc.sh -listLicenseKeys`).

If the licence sync finds no keys, add yours from myQNX → Registered Products:
`docker/run.sh phase0/qsc.sh -addLicenseKey <key>` (never commit the key).

**Every session**

```sh
phase0/boot-qemu.sh                        # boot QNX 8.0 in QEMU; waits for "Startup complete"
docker/run.sh phase0/build-hello.sh && phase0/qnx-ssh.sh --put phase0/out/hello-aarch64le \
  && phase0/qnx-ssh.sh /tmp/hello-aarch64le                    # C toolchain check
tools/test-on-target.sh                    # every cargo test binary, on QNX -> tests/on-target-output.txt
compare/fault-study.sh                     # 9 faults x 3 builds (~5 min) -> compare/FAULTS.md
phase1/run-on-target.sh                    # unit tests, ping_pong, rcvid_width -> phase1/run-output.txt
phase2/run-on-target.sh                    # the rustecho demo -> phase2/demo-output.txt
compare/run-on-target.sh                   # C vs Rust -> compare/compare-output.txt
python3 tools/check-proof.py               # PROOF.md quotes still match the outputs
```

Host-only checks (no QNX needed): `cargo test`, `cargo clippy --all-targets`,
`cargo doc`. On non-QNX hosts every kernel call returns `ENOSYS`.

To use the crate in your own QNX project, build inside `qnx-build` with:

```sh
cargo build -Zbuild-std=core,alloc,std,panic_abort --target aarch64-unknown-qnx --release
```

## Known issues

- **`MsgSendPulse_r` value width.** SDP 8.0 declares
  `MsgSendPulse_r(int coid, int priority, int code, long value)`, but `libc`
  0.2.191 declares `value` as `c_int`. Neither rust-lang/libc#5571 (receive
  IDs) nor #5783 (ionotify and pulse events) changes this declaration. This
  crate therefore does not offer pulse *sending* yet; receiving pulses is
  unaffected.
- **aarch64le only for resource managers.** See Status.
- **Single-threaded dispatch.** `ResourceManager::run` serves one request at a
  time; a thread-pool variant is not implemented. A device that loops forever
  hangs the service and its clients (measured in compare/FAULTS.md).
- **Panic containment needs unwinding.** With `panic = "abort"` a device panic
  kills the service. Stack overflow, `unsafe` faults and out-of-memory are
  never contained.
- **Only `read`/`write` are customisable.** Other I/O messages (`stat`,
  `lseek`, `devctl`, …) use the `iofunc_*_default` handlers.

## What makes it safe

- **Ownership of kernel objects.** `Channel`, `Connection` and
  `ResourceManager` release their kernel resources in `Drop`.
- **Reply exactly once.** Receiving a message yields a `ReplyToken` that
  `reply()` / `error()` consume. A token dropped unanswered replies `EIO`, so
  a bug or panic in the server can't leave a client blocked forever.
- **Stable C state.** The `iofunc_attr_t` and function tables the C library
  holds pointers to live in one heap block owned by `ResourceManager`. It
  never moves and is freed only after `resmgr_detach`.
- **No unwinding into C.** Callback trampolines catch panics and return `EIO`.
- **Errors as values.** All kernel calls use the `_r` variants; failures are
  `Errno`, never a hidden global.

## Layout

```
src/
  error.rs          Errno, Result (both _r error-sign conventions)
  channel.rs        server side: Channel, Received, Message, Pulse, ReplyToken
  connection.rs     client side: Connection (send)
  sys.rs            private FFI: libc + header-correct rcvid_t shim
  resmgr/           Builder, Device trait, ResourceManager
    imp_qnx.rs      trampolines + dispatch loop (QNX aarch64le)
    (ffi)           generated at build time by build.rs from your SDP headers
examples/           ping_pong, rcvid_width (libc#5552 evidence), rustecho, fault_device
tests/on_target.rs  integration tests that run on the QNX target
docker/             lean build container, create-container.sh, run.sh
build.rs            generates the resmgr FFI from $QNX_TARGET headers (not shipped)
bindgen/            wrapper.h (used by build.rs) + generate.sh (inspect the bindings)
phase0/             environment: QSC/SDP setup, QEMU image, boot, ssh, C hello
phase1/             Rust hello, rcvid probe, ABI/layout checks, run-on-target.sh
phase2/             rustecho demo, client-check.c, run-on-target.sh
compare/            C echo + fault devices, fault study (FAULTS.md), comparison write-up
docs/               apple-silicon-guide.md
tools/              test-on-target.sh, build-tests.sh, check-proof.py
PROOF.md            claim -> code -> verbatim output
VERSIONS.md         every tool/package version used
```

## References

**QNX SDP 8.0 C library reference**, for every API this crate calls (all links checked):

- Message passing: [ChannelCreate](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/c/channelcreate.html) ·
  [ChannelDestroy](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/c/channeldestroy.html) ·
  [ConnectAttach](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/c/connectattach.html) ·
  [ConnectDetach](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/c/connectdetach.html) ·
  [MsgSend](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/m/msgsend.html) ·
  [MsgReceive](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/m/msgreceive.html) ·
  [MsgReply](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/m/msgreply.html) ·
  [MsgError](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/m/msgerror.html) ·
  [MsgRead](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/m/msgread.html) ·
  [MsgSendPulse](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/m/msgsendpulse.html) (known issue)
- Dispatch: [dispatch_create](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/d/dispatch_create.html) ·
  [dispatch_destroy](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/d/dispatch_destroy.html) ·
  [dispatch_context_alloc](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/d/dispatch_context_alloc.html) ·
  [dispatch_context_free](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/d/dispatch_context_free.html) ·
  [dispatch_block](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/d/dispatch_block.html) ·
  [dispatch_handler](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/d/dispatch_handler.html)
- Resource managers: [resmgr_attach](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/r/resmgr_attach.html) ·
  [resmgr_detach](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/r/resmgr_detach.html) ·
  [resmgr_msgget](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/r/resmgr_msgget.html) ·
  [resmgr_io_funcs_t](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/r/resmgr_io_funcs_t.html) ·
  [resmgr_connect_funcs_t](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/r/resmgr_connect_funcs_t.html) ·
  [iofunc_func_init](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/i/iofunc_func_init.html) ·
  [iofunc_attr_init_sized](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/i/iofunc_attr_init.html) ·
  [iofunc_read_verify](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/i/iofunc_read_verify.html) ·
  [iofunc_write_verify](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/i/iofunc_write_verify.html) ·
  [iofunc_ocb_t](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/i/iofunc_ocb_t.html) ·
  [iofunc_attr_t](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.lib_ref/topic/i/iofunc_attr_t.html)
- Guide examples the handlers follow: [Single-threaded device resource manager](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.resmgr/topic/skeleton_SIMPLE_ST_EG.html) ·
  [Sample _IO_READ handler](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.resmgr/topic/read_write_Sample_IO_READ.html) ·
  [Sample _IO_WRITE handler](https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.resmgr/topic/read_write_Sample_IO_WRITE.html)

**Upstream Rust:**

- [rust-lang/libc#5552](https://github.com/rust-lang/libc/issues/5552), "Receive IDs in QNX 8 are 64-bit integers" (issue)
- [rust-lang/libc#5571](https://github.com/rust-lang/libc/pull/5571), "qnx: Receive IDs are 64-bit integers in QNX 8" (fix PR, open); this crate's `src/sys.rs` shim is to be deleted once it ships
- [rust-lang/libc#5783](https://github.com/rust-lang/libc/pull/5783), "qnx: add ionotify() and pulse event bindings" (does not change `MsgSendPulse_r`)

**Environment:** [QNX blog: How to Use macOS to Develop for QNX](https://qnx.software/en/blog/2026/how-to-use-macos-to-develop-for-qnx) ·
[qnx/projects/docker-mac](https://gitlab.com/qnx/projects/docker-mac). More background: [PRIOR-ART.md](PRIOR-ART.md),
[API-REFERENCE.md](API-REFERENCE.md).

## License

[MIT](LICENSE)
