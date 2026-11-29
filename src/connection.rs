//! Client side of QNX synchronous message passing.
//!
//! Wraps `ConnectAttach_r`, `ConnectDetach_r`, `MsgSend_r` and `MsgSendPulse_r`.

use crate::channel::Channel;
use crate::error::Result;

/// An owned connection to a channel. Dropping it calls `ConnectDetach`.
#[derive(Debug)]
pub struct Connection {
    coid: i32,
}

impl Connection {
    /// Connects to channel `chid` owned by process `pid`.
    ///
    /// Always allocates from the side-channel ID space (`_NTO_SIDE_CHANNEL`)
    /// so the connection can never collide with a POSIX file descriptor, and
    /// sets `_NTO_COF_CLOEXEC`.
    pub fn attach(pid: i32, chid: i32) -> Result<Self> {
        let _ = (pid, chid);
        todo!("ConnectAttach_r(0, pid, chid, _NTO_SIDE_CHANNEL, _NTO_COF_CLOEXEC)")
    }

    /// Connects to a channel owned by this process.
    pub fn to_local(channel: &Channel) -> Result<Self> {
        Self::attach(0, channel.id())
    }

    /// Sends `msg`, blocks until the server replies, and returns the server's
    /// status. Reply bytes are written into `reply`.
    ///
    /// If the server answers with `MsgError`, this returns that `Errno`.
    pub fn send(&self, msg: &[u8], reply: &mut [u8]) -> Result<u32> {
        let _ = (msg, reply);
        todo!("MsgSend_r")
    }

    /// Sends a non-blocking pulse with a user code (`0..=127`).
    pub fn send_pulse(&self, priority: i32, code: i8, value: i32) -> Result<()> {
        let _ = (priority, code, value);
        todo!("MsgSendPulse_r")
    }

    /// The raw connection ID.
    pub fn id(&self) -> i32 {
        self.coid
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        // ConnectDetach_r(self.coid); errors are ignored in Drop.
    }
}
