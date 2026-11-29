//! Evidence probe: QNX 8.0 `rcvid_t` is 64-bit (`sys/neutrino.h`: `typedef _Int64t rcvid_t`),
//! libc 0.2.191 declares it `c_int`. Round 1 uses header-correct declarations,
//! round 2 uses libc's declarations, on the same channel.
use std::ffi::{c_int, c_long, c_void};
use std::thread;

// Header-correct declarations (sys/neutrino.h, SDP 8.0).
extern "C" {
    #[link_name = "MsgReceive_r"]
    fn msg_receive_r_i64(chid: c_int, msg: *mut c_void, bytes: usize, info: *mut c_void) -> i64;
    #[link_name = "MsgReply_r"]
    fn msg_reply_r_i64(rcvid: i64, status: c_long, msg: *const c_void, bytes: usize) -> c_int;
}

fn main() {
    let chid = unsafe { libc::ChannelCreate(0) };
    assert!(chid >= 0, "ChannelCreate failed");
    println!("chid = {chid}");

    let server = thread::spawn(move || {
        let mut buf = [0u8; 64];
        // Round 1: correct 64-bit types.
        let r = unsafe { msg_receive_r_i64(chid, buf.as_mut_ptr().cast(), buf.len(), std::ptr::null_mut()) };
        println!("[round 1, i64 decl ] MsgReceive_r -> {r} (0x{r:016x}), fits in i32: {}", i32::try_from(r).is_ok());
        let rep = unsafe { msg_reply_r_i64(r, 1, b"ok".as_ptr().cast(), 2) };
        println!("[round 1, i64 decl ] MsgReply_r   -> {rep}");

        // Round 2: libc 0.2.191 declarations (c_int).
        let r = unsafe { libc::MsgReceive_r(chid, buf.as_mut_ptr().cast(), buf.len(), std::ptr::null_mut()) };
        println!("[round 2, libc decl] MsgReceive_r -> {r} (0x{:08x})", r as u32);
        let rep = unsafe { libc::MsgReply_r(r, 2, b"ok".as_ptr().cast(), 2) };
        println!("[round 2, libc decl] MsgReply_r   -> {rep}{}", if rep < 0 { format!(" (errno {})", -rep) } else { String::new() });
    });

    let coid = unsafe { libc::ConnectAttach(0, 0, chid, libc::_NTO_SIDE_CHANNEL, 0) };
    assert!(coid >= 0, "ConnectAttach failed");
    for round in 1..=2 {
        let mut reply = [0u8; 8];
        // MsgSend_r: c_long return, no rcvid involved, libc's declaration is fine.
        let s = unsafe { libc::MsgSend_r(coid, b"ping".as_ptr().cast(), 4, reply.as_mut_ptr().cast(), reply.len()) };
        println!("[client] round {round}: MsgSend_r -> {s}");
        if s < 0 && round == 2 { break; }
    }
    // If round 2's reply fails, the client stays REPLY-blocked: the shell wrapper kills us.
    let _ = server.join();
}
