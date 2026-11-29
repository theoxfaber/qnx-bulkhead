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
use crate::sys;
use std::ffi::c_long;
use std::mem::{size_of, ManuallyDrop};

/// Raw receive ID (`rcvid_t`): 64-bit on QNX 8.0.
pub type RawRcvid = sys::rcvid_t;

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
    /// The payload (`union sigval`, pointer-sized on 64-bit QNX).
    pub value: i64,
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
    /// Creates a private channel (`_NTO_CHF_PRIVATE`), so only connections
    /// made by this process can attach.
    pub fn new() -> Result<Self> {
        Self::with_flags(sys::_NTO_CHF_PRIVATE)
    }

    /// Creates a channel with raw `_NTO_CHF_*` flags.
    pub fn with_flags(flags: u32) -> Result<Self> {
        // SAFETY: plain kernel call, no pointers.
        let chid = Errno::check_value(unsafe { sys::ChannelCreate_r(flags) }.into())?;
        Ok(Channel { chid: chid as i32 })
    }

    /// The raw channel ID, for passing to clients.
    pub fn id(&self) -> i32 {
        self.chid
    }

    /// Blocks until a message or pulse arrives.
    ///
    /// Returns `EINVAL` without calling the kernel if `buf` is smaller than
    /// `struct _pulse` (24 bytes), because the kernel would drop the pulse.
    pub fn receive<'buf>(&self, buf: &'buf mut [u8]) -> Result<Received<'buf>> {
        if buf.len() < size_of::<sys::_pulse>() {
            return Err(Errno::new(sys::EINVAL));
        }
        // SAFETY: msg_info is plain integers, so all-zero is a valid value.
        let mut info: sys::msg_info = unsafe { std::mem::zeroed() };
        // SAFETY: buf is valid for writes of buf.len() bytes; info is a valid
        // out-pointer with the SDP 8.0 `struct _msg_info64` layout.
        let rcvid =
            unsafe { sys::MsgReceive_r(self.chid, buf.as_mut_ptr().cast(), buf.len(), &mut info) };
        let rcvid = Errno::check_value(rcvid)?;

        if rcvid == 0 {
            // SAFETY: the kernel wrote a struct _pulse at the start of buf,
            // which we checked is large enough; read_unaligned copes with
            // the byte buffer's alignment.
            let p: sys::_pulse = unsafe { std::ptr::read_unaligned(buf.as_ptr().cast()) };
            return Ok(Received::Pulse(Pulse {
                code: p.code,
                value: p.value,
            }));
        }

        let len = usize::try_from(info.msglen).unwrap_or(0).min(buf.len());
        Ok(Received::Message(Message {
            data: &buf[..len],
            total_len: usize::try_from(info.srcmsglen).unwrap_or(len),
            pid: info.pid,
            reply: ReplyToken { rcvid },
        }))
    }
}

impl Drop for Channel {
    fn drop(&mut self) {
        // SAFETY: we own chid. Errors cannot be reported from Drop.
        let _ = unsafe { sys::ChannelDestroy_r(self.chid) };
    }
}

impl ReplyToken {
    /// Unblocks the client: its `MsgSend` returns `status` and receives `data`.
    ///
    /// `status` must fit in a non-negative `long`; otherwise the client is
    /// answered with `EIO` (as if dropped) and `EINVAL` is returned.
    pub fn reply(self, status: u64, data: &[u8]) -> Result<()> {
        let Ok(status) = c_long::try_from(status) else {
            return Err(Errno::new(sys::EINVAL)); // self drops here: client gets EIO
        };
        let this = ManuallyDrop::new(self);
        // SAFETY: data is valid for reads of data.len() bytes.
        Errno::check_status(unsafe {
            sys::MsgReply_r(this.rcvid, status, data.as_ptr().cast(), data.len())
        })
    }

    /// Unblocks the client with an error: its `MsgSend` fails with `errno`.
    pub fn error(self, errno: Errno) -> Result<()> {
        let this = ManuallyDrop::new(self);
        // SAFETY: plain kernel call, no pointers.
        Errno::check_status(unsafe { sys::MsgError_r(this.rcvid, errno.raw()) })
    }

    /// Reads part of the client's message starting at `offset` (`MsgRead`),
    /// for messages larger than the receive buffer. Returns bytes copied.
    pub fn read_at(&self, offset: usize, buf: &mut [u8]) -> Result<usize> {
        // SAFETY: buf is valid for writes of buf.len() bytes.
        let n = unsafe { sys::MsgRead_r(self.rcvid, buf.as_mut_ptr().cast(), buf.len(), offset) };
        Errno::check_value(n as i64).map(|n| n as usize)
    }

    /// The raw receive ID.
    pub fn as_raw(&self) -> RawRcvid {
        self.rcvid
    }
}

impl Drop for ReplyToken {
    fn drop(&mut self) {
        // Never leave a client REPLY-blocked. Errors cannot be reported here.
        // SAFETY: plain kernel call, no pointers.
        let _ = unsafe { sys::MsgError_r(self.rcvid, sys::EIO) };
    }
}
