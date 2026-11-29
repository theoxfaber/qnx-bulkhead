//! Milestone M1 demo: raw Send/Receive/Reply between two threads.
//!
//! A server thread owns a `Channel`; the main thread connects to it and sends
//! "ping". The server replies "pong" with status 42.
//!
//! Run on the QNX target: `./ping_pong`

use qnx_ipc::channel::{Channel, Received};
use qnx_ipc::connection::Connection;
use std::sync::Arc;
use std::thread;

fn main() -> qnx_ipc::Result<()> {
    let channel = Arc::new(Channel::new()?);

    let server = {
        let channel = Arc::clone(&channel);
        thread::spawn(move || -> qnx_ipc::Result<()> {
            let mut buf = [0u8; 256];
            match channel.receive(&mut buf)? {
                Received::Message(msg) => {
                    println!(
                        "server: got {:?} from pid {}",
                        String::from_utf8_lossy(msg.data),
                        msg.pid
                    );
                    msg.reply.reply(42, b"pong")
                }
                Received::Pulse(p) => {
                    println!("server: unexpected pulse {p:?}");
                    Ok(())
                }
            }
        })
    };

    let conn = Connection::to_local(&channel)?;
    let mut reply = [0u8; 16];
    let status = conn.send(b"ping", &mut reply)?;
    println!(
        "client: status {status}, reply {:?}",
        String::from_utf8_lossy(&reply[..4])
    );

    server.join().expect("server thread panicked")
}
