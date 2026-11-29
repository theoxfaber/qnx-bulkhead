# qnx-ipc

Safe, idiomatic Rust wrappers for **QNX OS 8.0** native synchronous message-passing IPC and the POSIX resource-manager framework.

> **Status:** Research & scaffold only. No FFI bindings or `unsafe` implementations are written yet; nothing has been compiled against QNX SDP 8.0.

## Project Goal

Provide a memory-safe, RAII-managed Rust API over QNX 8.0's microkernel IPC primitives (`ChannelCreate`, `ConnectAttach`, `MsgSend`, `MsgReceive`, `MsgReply`, `MsgError`, `ChannelDestroy`, `ConnectDetach`) and resource-manager dispatch layer (`dispatch_create`, `resmgr_attach`, `dispatch_context_alloc`, `dispatch_block`, `dispatch_handler`, `iofunc_func_init`, `iofunc_attr_init_sized`, and `read`/`write` handlers).

## Crate Layout

- `src/channel.rs` — Server-side channel lifecycle (`ChannelCreate` / `ChannelDestroy`), `MsgReceive`, `MsgReply`, and `MsgError`.
- `src/connection.rs` — Client-side connection lifecycle (`ConnectAttach` / `ConnectDetach`) and `MsgSend`.
- `src/resmgr.rs` — Dispatch loop (`dispatch_create`, `dispatch_context_alloc`, `dispatch_block`, `dispatch_handler`) and pathname attachment (`resmgr_attach`).
- `src/iofunc.rs` — POSIX-layer attribute and handler table initialization (`iofunc_attr_init_sized`, `iofunc_func_init`) plus `read`/`write` handler traits.
- `examples/minimal_resmgr.rs` — Skeleton of a single-threaded resource manager serving `/dev/mynull`.

## Documentation

- [API-REFERENCE.md](API-REFERENCE.md) — Verbatim QNX 8.0 C signatures, headers, parameters, return values, and error codes.
- [ENVIRONMENT.md](ENVIRONMENT.md) — Step-by-step QNX Everywhere + SDP 8.0 + QEMU setup for macOS on Apple Silicon (M2).
- [PRIOR-ART.md](PRIOR-ART.md) — Survey of `qnx-crate-atlas`, `openqnx/oss`, `qnxscreen`, and QNX AI-porting workflows.

## Build & Run (Placeholder)

> **Note:** Requires QNX SDP 8.0 and the QNX Rust toolchain (`rustc 1.85.1` from QNX Software Center). On macOS Apple Silicon, run inside the `qnx-build` Linux container (`ENVIRONMENT.md`).

```bash
# Inside the QNX SDP 8.0 environment:
# source ~/qnx800/qnxsdp-env.sh
#
# Primary target for Apple Silicon QEMU (HVF):
# cargo build --target aarch64-unknown-nto-qnx800 --example minimal_resmgr
#
# Secondary target (x86_64):
# cargo build --target x86_64-pc-nto-qnx800 --example minimal_resmgr
```

## License

Licensed under the [MIT License](LICENSE).
