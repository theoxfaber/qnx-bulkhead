//! Safe, idiomatic Rust bindings for QNX OS 8.0 native IPC and the
//! resource-manager framework.
//!
//! # Layers
//!
//! | Module | Wraps | Who uses it |
//! | :--- | :--- | :--- |
//! | [`channel`] | `ChannelCreate`, `MsgReceive`, `MsgReply`, `MsgError` | servers |
//! | [`connection`] | `ConnectAttach`, `MsgSend`, `MsgSendPulse` | clients |
//! | [`resmgr`] | `dispatch_*`, `resmgr_attach`, `iofunc_*` | device / filesystem servers |
//! | [`error`] | `errno` values | everyone |
//!
//! The raw kernel calls (`MsgSend` and friends) come from the [`libc`] crate,
//! which already declares them for `target_os = "qnx"`. The resource-manager
//! layer has no upstream Rust bindings, so this crate carries its own,
//! generated with `bindgen` from the QNX SDP 8.0 headers.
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
//! **API design only.** Function bodies are `todo!()`. Nothing here has been
//! compiled for or run on QNX yet; see `README.md` for the roadmap.
//!
//! [`libc`]: https://docs.rs/libc

#![warn(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod channel;
pub mod connection;
pub mod error;
pub mod resmgr;

pub use error::{Errno, Result};
