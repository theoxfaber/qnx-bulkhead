//! Milestone M1 demo: Send/Receive/Reply between two threads, through the
//! safe API only (no `unsafe` in this file).
//!
//! The server thread owns a `Channel`; the main thread connects and runs four
//! rounds, each exercising one guarantee:
//!   1. ping → pong, status 42
//!   2. a 200-byte message into a 64-byte receive buffer, rest fetched with `read_at`
//!   3. server answers with an explicit error (`EPERM`)
//!   4. server drops the `ReplyToken` without answering → client gets `EIO`
//!
//! Run on the QNX target: `./ping_pong`

use qnx_bulkhead::channel::{Channel, Received};
use qnx_bulkhead::connection::Connection;
use qnx_bulkhead::Errno;
use std::sync::Arc;
use std::thread;

const ROUNDS: usize = 4;

fn server(channel: Arc<Channel>) -> qnx_bulkhead::Result<()> {
    let mut buf = [0u8; 64];
    for round in 1..=ROUNDS {
        let msg = match channel.receive(&mut buf)? {
            Received::Message(msg) => msg,
            Received::Pulse(p) => {
                println!("server: unexpected pulse {p:?}");
                continue;
            }
        };
        println!(
            "server: round {round}: {} of {} bytes from pid {}, rcvid 0x{:016x}",
            msg.data.len(),
            msg.total_len,
            msg.pid,
            msg.reply.as_raw()
        );
        match round {
            1 => msg.reply.reply(42, b"pong")?,
            2 => {
                let mut whole = vec![0u8; msg.total_len];
                let n = msg.reply.read_at(0, &mut whole)?;
                let sum: u64 = whole[..n].iter().map(|&b| u64::from(b)).sum();
                println!("server: read_at fetched {n} bytes, byte sum {sum}");
                msg.reply.reply(sum, b"")?
            }
            3 => msg.reply.error(Errno::new(libc::EPERM))?,
            _ => {
                println!("server: dropping ReplyToken without replying");
                drop(msg.reply);
            }
        }
    }
    Ok(())
}

fn main() -> qnx_bulkhead::Result<()> {
    let channel = Arc::new(Channel::new()?);
    println!("main: channel {} created", channel.id());
    let srv = {
        let channel = Arc::clone(&channel);
        thread::spawn(move || server(channel))
    };

    let conn = Connection::to_local(&channel)?;
    println!("main: connected, coid 0x{:x}", conn.id());
    let mut reply = [0u8; 16];

    let status = conn.send(b"ping", &mut reply)?;
    println!(
        "client: round 1: status {status}, reply {:?}",
        String::from_utf8_lossy(&reply[..4])
    );

    let big: Vec<u8> = (0..200u32).map(|i| (i % 251) as u8).collect();
    let expected: u64 = big.iter().map(|&b| u64::from(b)).sum();
    let status = conn.send(&big, &mut reply)?;
    println!(
        "client: round 2: server summed {status}, expected {expected}, match: {}",
        status == expected
    );

    match conn.send(b"please fail", &mut reply) {
        Err(e) => println!(
            "client: round 3: error as expected: {e:?} (EPERM = {})",
            libc::EPERM
        ),
        Ok(s) => println!("client: round 3: UNEXPECTED success {s}"),
    }

    match conn.send(b"forget me", &mut reply) {
        Err(e) => println!(
            "client: round 4: error as expected: {e:?} (EIO = {})",
            libc::EIO
        ),
        Ok(s) => println!("client: round 4: UNEXPECTED success {s}"),
    }

    srv.join().expect("server thread panicked")?;
    println!("main: all {ROUNDS} rounds done");
    Ok(())
}
