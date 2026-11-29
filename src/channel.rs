//! Server side of QNX synchronous message passing.
//!
//! ```text
//!   client                         server
//!   MsgSend ──── SEND-blocked ───► MsgReceive  → Received::Message { reply, .. }
//!           ◄─── REPLY-blocked ─── token.reply(status, bytes)   (exactly once)
//! ```
//!
//! Wraps `ChannelCreate_r`, `ChannelDestroy_r`, `MsgReceive_r`, `MsgRead_r`,
//! `MsgReply_r` and `MsgError_r`.

use crate::error::{Errno, Result};

/// Raw receive ID as returned by `MsgReceive`.
///
/// **Provisional:** QNX 8.0 documents this as `rcvid_t`; `libc` 0.2.191
/// declares it as `c_int`. The real width is confirmed against
/// `<sys/neutrino.h>` in milestone M1 before any FFI is written.
pub type RawRcvid = i64;

/// An owned QNX channel. Dropping it calls `ChannelDestroy`.
///
/// `receive` takes `&self`, so several threads may block on one channel at
/// once (the usual QNX thread-pool pattern).
#[derive(Debug)]
pub struct Channel {
    chid: i32,
}

/// Something that arrived on a channel.
#[derive(Debug)]
pub enum Received<'buf> {
    /// A message from a client that is now REPLY-blocked waiting for us.
    Message(Message<'buf>),
    /// A pulse: a small, non-blocking notification. Pulses are never replied to.
    Pulse(Pulse),
}

/// A client message, borrowed from the caller's receive buffer.
#[derive(Debug)]
pub struct Message<'buf> {
    /// The bytes that fit in the receive buffer.
    pub data: &'buf [u8],
    /// Total length the client sent. If larger than `data.len()`, use
    /// [`ReplyToken::read_at`] to fetch the rest from the client.
    pub total_len: usize,
    /// Process ID of the sender.
    pub pid: i32,
    /// The obligation to answer this client.
    pub reply: ReplyToken,
}

/// A received pulse (`struct _pulse`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pulse {
    /// Pulse code. Negative codes are reserved for the kernel
    /// (e.g. `_PULSE_CODE_DISCONNECT`); user codes are `0..=127`.
    pub code: i8,
    /// The 32-bit integer payload.
    pub value: i32,
}

/// The right, and obligation, to unblock one REPLY-blocked client.
///
/// Consumed by [`reply`](Self::reply) or [`error`](Self::error). If it is
/// dropped without either, it sends `MsgError(EIO)` so the client never hangs.
#[must_use = "the client stays blocked until it is replied to; dropping this replies EIO"]
#[derive(Debug)]
pub struct ReplyToken {
    rcvid: RawRcvid,
}

impl Channel {
    /// Creates a private channel (`ChannelCreate(_NTO_CHF_PRIVATE)`), so only
    /// connections made by this process can attach.
    pub fn new() -> Result<Self> {
        todo!("ChannelCreate_r")
    }

    /// Creates a channel with raw `_NTO_CHF_*` flags.
    pub fn with_flags(flags: u32) -> Result<Self> {
        let _ = flags;
        todo!("ChannelCreate_r")
    }

    /// The raw channel ID, for passing to clients.
    pub fn id(&self) -> i32 {
        self.chid
    }

    /// Blocks until a message or pulse arrives.
    ///
    /// Returns `EINVAL` without calling the kernel if `buf` is smaller than
    /// `struct _pulse`, because the kernel would silently drop the pulse.
    pub fn receive<'buf>(&self, buf: &'buf mut [u8]) -> Result<Received<'buf>> {
        let _ = buf;
        todo!("MsgReceive_r")
    }
}

impl Drop for Channel {
    fn drop(&mut self) {
        // ChannelDestroy_r(self.chid); errors are ignored in Drop.
    }
}

impl ReplyToken {
    /// Unblocks the client: its `MsgSend` returns `status` and receives `data`.
    pub fn reply(self, status: u32, data: &[u8]) -> Result<()> {
        let _ = (status, data);
        todo!("MsgReply_r, then mem::forget(self)")
    }

    /// Unblocks the client with an error: its `MsgSend` fails with `errno`.
    pub fn error(self, errno: Errno) -> Result<()> {
        let _ = errno;
        todo!("MsgError_r, then mem::forget(self)")
    }

    /// Reads part of the client's message starting at `offset` (`MsgRead`),
    /// for messages larger than the receive buffer.
    pub fn read_at(&self, offset: usize, buf: &mut [u8]) -> Result<usize> {
        let _ = (offset, buf);
        todo!("MsgRead_r")
    }

    /// The raw receive ID.
    pub fn as_raw(&self) -> RawRcvid {
        self.rcvid
    }
}

impl Drop for ReplyToken {
    fn drop(&mut self) {
        // MsgError_r(self.rcvid, EIO): never leave a client blocked.
    }
}
