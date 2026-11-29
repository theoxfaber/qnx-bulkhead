# qnx-ipc

Safe, idiomatic Rust for **QNX OS 8.0** native message passing and resource
managers.

QNX is a microkernel: drivers, filesystems and services are ordinary
processes that talk through synchronous `MsgSend` / `MsgReceive` / `MsgReply`.
Writing one of those services in Rust today means hand-written `unsafe` FFI,
C callback tables, and manual lifetime tracking of pointers the C library keeps.
This crate makes that safe:

```rust
use qnx_ipc::resmgr::{Builder, Device};

struct Echo(Vec<u8>);

impl Device for Echo {
    fn read(&mut self, offset: u64, buf: &mut [u8]) -> qnx_ipc::Result<usize> { /* ... */ }
    fn write(&mut self, offset: u64, data: &[u8]) -> qnx_ipc::Result<usize> { /* ... */ }
}

Builder::new("/dev/rustecho").permissions(0o666).attach(Echo(vec![]))?.run()?;
```

After that, `echo hi > /dev/rustecho` and `cat /dev/rustecho` from any process
on the system are served by Rust code.

## Status

> Message passing works on QNX 8.0 (aarch64le, QEMU). The resource-manager
> layer is still a design (`todo!()` bodies). This section is updated only
> with results we have actually observed.

| Milestone | Scope | State |
| :--- | :--- | :--- |
| **M0** Environment | SDP 8.0 on macOS via Docker, aarch64le QEMU target boots, C hello world runs | **done** |
| **M1** Message passing | `Channel`, `Connection`, `ReplyToken`, receiving pulses; `examples/ping_pong` runs on target | **done** (pulse *sending* deferred, see below) |
| **M2** Resource manager | `Builder`/`Device`/`ResourceManager`; `examples/rustecho` serves `/dev/rustecho` | designed |
| **M3** Polish | on-target test suite, benchmarks vs. C, docs, demo video | — |

### M1 on the target (real output, `phase1/run-on-target.sh`)

```
main: channel 1 created
main: connected, coid 0x40000001
server: round 1: 4 of 4 bytes from pid 1089556, rcvid 0x4000000100000001
client: round 1: status 42, reply "pong"
server: round 2: 64 of 200 bytes from pid 1089556, rcvid 0x4001000100000001
server: read_at fetched 200 bytes, byte sum 19900
client: round 2: server summed 19900, expected 19900, match: true
server: round 3: 11 of 11 bytes from pid 1089556, rcvid 0x4002000100000001
client: round 3: error as expected: Errno(1) (EPERM = 1)
server: round 4: 9 of 9 bytes from pid 1089556, rcvid 0x4003000100000001
server: dropping ReplyToken without replying
client: round 4: error as expected: Errno(5) (EIO = 5)
main: all 4 rounds done
```

### QNX 8.0 receive IDs are 64-bit; `libc` truncates them

`<sys/neutrino.h>` in SDP 8.0 has `typedef _Int64t rcvid_t;`, but `libc`
0.2.191 declares receive IDs as `c_int` in 30 functions. `examples/rcvid_width.rs`
on the target:

```
rcvid via SDP 8.0 header type (i64):   4611686022722355201  0x4000000100000001
rcvid via libc 0.2.191 type (c_int):                     1  0x0000000000000001
fits in i32: false
upper 32 bits lost by libc's declaration: 0x40000001
```

In `ping_pong`, successive messages differ only in the upper 32 bits
(`0x4000…`, `0x4001…`, `0x4002…`), so the truncated IDs are all `1`. Tracked
upstream as rust-lang/libc#5552 (fix: #5571). Until it ships, this crate
declares the four receive-ID calls it uses with header-correct types in a
private `sys` module.

## What makes it safe

- **Ownership of kernel objects.** `Channel`, `Connection` and
  `ResourceManager` release their kernel resources in `Drop`.
- **Reply exactly once.** Receiving a message yields a `ReplyToken` that
  `reply()` / `error()` consume. A token dropped unanswered replies `EIO`, so
  a bug or panic in the server can't leave a client blocked forever.
- **Pinned C state.** The `iofunc_attr_t` and function tables the C library
  holds pointers to live in one pinned heap block owned by `ResourceManager`,
  so they can't move or be freed while registered.
- **No unwinding into C.** Callback trampolines catch panics and return `EIO`.
- **Errors as values.** All kernel calls use the `_r` variants; failures are
  `Errno`, never a hidden global.

## Layout

```
src/
  error.rs       Errno, Result (both _r error-sign conventions)
  channel.rs     server side: Channel, Received, Message, Pulse, ReplyToken
  connection.rs  client side: Connection (send)
  sys.rs         private FFI: libc + header-correct rcvid_t shim
  resmgr.rs      Builder, Device trait, ResourceManager (design)
examples/
  ping_pong.rs   M1: Send/Receive/Reply, read_at, MsgError, drop-replies-EIO
  rcvid_width.rs evidence for libc#5552 on the target
  rustecho.rs    M2: /dev/rustecho resource manager (design)
phase0/          environment: container, QSC, QEMU image, boot, C hello
phase1/          Rust hello, rcvid probe, ABI check, run-on-target.sh
```

## Building

Development host checks (macOS/Linux): `cargo test`, `cargo doc`.

For the QNX target (inside the `qnx-build` container, SDP env sourced):

```sh
cargo +nightly build -Zbuild-std=core,alloc,std,panic_abort \
    --target aarch64-unknown-qnx --release --examples
```

`.cargo/config.toml` sets `qcc` as the linker. Full setup:
[ENVIRONMENT.md](ENVIRONMENT.md).

## Further reading

- [ENVIRONMENT.md](ENVIRONMENT.md): QNX 8.0 on an Apple Silicon Mac
- [API-REFERENCE.md](API-REFERENCE.md): the QNX C APIs wrapped, with doc links
- [PRIOR-ART.md](PRIOR-ART.md): what already exists, and the gap this fills

## License

[MIT](LICENSE)
