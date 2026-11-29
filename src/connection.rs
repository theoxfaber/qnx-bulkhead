//! Client-side QNX 8.0 connection and message-sending primitives.
//!
//! This module will hold safe RAII wrappers around:
//! - `ConnectAttach` / `ConnectDetach` (`Connection`)
//! - `MsgSend` (`Connection::send`)

use crate::channel::ChannelId;

/// Raw QNX connection identifier (`int coid`).
pub type ConnectionId = i32;

/// Owned handle to a client connection attached to a server channel.
///
/// Dropping `Connection` will call `ConnectDetach(coid)`.
#[derive(Debug)]
pub struct Connection {
    _coid: ConnectionId,
}

impl Connection {
    /// Attaches a side-channel connection to `(pid, chid)` via `ConnectAttach(0, pid, chid, _NTO_SIDE_CHANNEL, flags)`.
    pub fn attach(pid: i32, chid: ChannelId, flags: i32) -> Result<Self, i32> {
        let _ = (pid, chid, flags);
        // Intent: call ConnectAttach(0, pid, chid, _NTO_SIDE_CHANNEL, flags) and wrap coid in Connection.
        todo!()
    }

    /// Sends a synchronous message and awaits the server's reply via `MsgSend`.
    pub fn send(&self, send_buf: &[u8], reply_buf: &mut [u8]) -> Result<i64, i32> {
        let _ = (send_buf, reply_buf);
        // Intent: call MsgSend(coid, send_buf, reply_buf) and return the server's reply status or Err(errno).
        todo!()
    }

    /// Detaches the connection explicitly via `ConnectDetach(coid)`.
    pub fn detach(self) -> Result<(), i32> {
        // Intent: consume self and call ConnectDetach(coid), mapping errors to Err(errno).
        todo!()
    }
}
