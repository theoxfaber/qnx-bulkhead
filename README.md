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

> **API design stage.** The public API compiles and is documented; function
> bodies are `todo!()`. Nothing has been built for, or run on, QNX yet. This
> section is updated only with results we have actually observed.

| Milestone | Scope | State |
| :--- | :--- | :--- |
| **M0** Environment | SDP 8.0 on macOS via Docker, aarch64le QEMU target boots, C hello world runs | not started (licence pending) |
| **M1** Message passing | `Channel`, `Connection`, `ReplyToken`, pulses; `examples/ping_pong` runs on target | designed |
| **M2** Resource manager | `Builder`/`Device`/`ResourceManager`; `examples/rustecho` serves `/dev/rustecho` | designed |
| **M3** Polish | on-target test suite, benchmarks vs. C, docs, demo video | — |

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
  error.rs       Errno, Result
  channel.rs     server side: Channel, Received, Message, Pulse, ReplyToken
  connection.rs  client side: Connection (send, send_pulse)
  resmgr.rs      Builder, Device trait, ResourceManager
examples/
  ping_pong.rs   M1: two threads, Send/Receive/Reply
  rustecho.rs    M2: /dev/rustecho resource manager
phase0/          toolchain proof (C hello world)
```

## Building

Development host checks (macOS/Linux): `cargo test`, `cargo doc`.

For the QNX target: see [ENVIRONMENT.md](ENVIRONMENT.md). Target triple is
`aarch64-unknown-qnx` (QNX 8.0, upstream name).

## Further reading

- [ENVIRONMENT.md](ENVIRONMENT.md): QNX 8.0 on an Apple Silicon Mac
- [API-REFERENCE.md](API-REFERENCE.md): the QNX C APIs wrapped, with doc links
- [PRIOR-ART.md](PRIOR-ART.md): what already exists, and the gap this fills

## License

[MIT](LICENSE)
