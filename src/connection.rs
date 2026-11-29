//! Client side of QNX synchronous message passing.
//!
//! Wraps `ConnectAttach_r`, `ConnectDetach_r` and `MsgSend_r` (all from `libc`).
//!
//! Sending pulses is not offered yet: SDP 8.0 declares
//! `MsgSendPulse_r(int, int, int, long value)` but `libc` 0.2.191 declares
//! `value` as `c_int`, so it needs the same treatment as the receive-ID calls.

use crate::channel::Channel;
use crate::error::{Errno, Result};
use crate::sys;

/// An owned connection to a channel. Dropping it calls `ConnectDetach`.
#[derive(Debug)]
pub struct Connection {
    coid: i32,
}

impl Connection {
    /// Connects to channel `chid` owned by process `pid` (`0` = this process).
    ///
    /// Always allocates from the side-channel ID space (`_NTO_SIDE_CHANNEL`)
    /// so the connection can never collide with a POSIX file descriptor, and
    /// sets `_NTO_COF_CLOEXEC`.
    pub fn attach(pid: i32, chid: i32) -> Result<Self> {
        // SAFETY: plain kernel call, no pointers.
        let coid = unsafe {
            sys::ConnectAttach_r(
                0,
                pid,
                chid,
                sys::_NTO_SIDE_CHANNEL,
                sys::_NTO_COF_CLOEXEC as i32,
            )
        };
        let coid = Errno::check_value(coid.into())?;
        Ok(Connection { coid: coid as i32 })
    }

    /// Connects to a channel owned by this process.
    pub fn to_local(channel: &Channel) -> Result<Self> {
        Self::attach(0, channel.id())
    }

    /// Sends `msg`, blocks until the server replies, and returns the server's
    /// status. Up to `reply.len()` reply bytes are written into `reply`.
    ///
    /// If the server answers with `MsgError`, this returns that `Errno`.
    pub fn send(&self, msg: &[u8], reply: &mut [u8]) -> Result<u64> {
        // SAFETY: msg is valid for reads and reply for writes of their lengths.
        let status = unsafe {
            sys::MsgSend_r(
                self.coid,
                msg.as_ptr().cast(),
                msg.len(),
                reply.as_mut_ptr().cast(),
                reply.len(),
            )
        };
        Errno::check_value(status as i64).map(|s| s as u64)
    }

    /// The raw connection ID.
    pub fn id(&self) -> i32 {
        self.coid
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY: we own coid. Errors cannot be reported from Drop.
        let _ = unsafe { sys::ConnectDetach_r(self.coid) };
    }
}
