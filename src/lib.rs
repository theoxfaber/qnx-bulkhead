//! Safe, idiomatic Rust bindings for QNX OS 8.0 native IPC and the
//! resource-manager framework.
//!
//! # Layers
//!
//! | Module | Wraps | Who uses it |
//! | :--- | :--- | :--- |
//! | [`channel`] | `ChannelCreate`, `MsgReceive`, `MsgReply`, `MsgError` | servers |
//! | [`connection`] | `ConnectAttach`, `MsgSend` | clients |
//! | [`resmgr`] | `dispatch_*`, `resmgr_attach`, `iofunc_*` | device / filesystem servers |
//! | [`error`] | `errno` values | everyone |
//!
//! The raw kernel calls come from the [`libc`] crate, except the four that
//! carry a receive ID (`MsgReceive_r`, `MsgReply_r`, `MsgError_r`,
//! `MsgRead_r`): QNX 8.0 made `rcvid_t` 64-bit and `libc` still declares it
//! as `c_int` (rust-lang/libc#5552, fix in #5571), so those are declared
//! privately with the header-correct types until the fix is released.
//!
//! # Safety model
//!
//! * Every kernel object is owned by exactly one Rust value and released in
//!   `Drop` (`Channel` → `ChannelDestroy`, `Connection` → `ConnectDetach`,
//!   `ResourceManager` → `resmgr_detach` + `dispatch_destroy`).
//! * A received message yields a [`channel::ReplyToken`]: it is consumed by
//!   `reply`/`error`, so a client can be answered at most once. If the token
//!   is dropped unanswered, it replies `EIO`, so a client can never be left
//!   REPLY-blocked forever by a forgotten branch or a panic.
//! * Resource-manager callbacks never unwind into C: panics are caught at the
//!   `extern "C"` boundary and reported to the client as `EIO`.
//!
//! # Status
//!
//! Verified on **QNX 8.0 aarch64le under QEMU** only:
//! [`channel`] and [`connection`] (`examples/ping_pong.rs`) and [`resmgr`]
//! (`examples/rustecho.rs`). The resource-manager bindings are generated for
//! aarch64le only; elsewhere, including QNX x86_64 (untested),
//! `resmgr::Builder::attach` returns `ENOSYS`. On non-QNX hosts every kernel
//! call fails with `ENOSYS`, so the crate builds for docs and unit tests but
//! never pretends to work.
//!
//! [`libc`]: https://docs.rs/libc

#![warn(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod channel;
pub mod connection;
pub mod error;
pub mod resmgr;
mod sys;

pub use error::{Errno, Result};
