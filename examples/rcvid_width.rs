//! Evidence for rust-lang/libc#5552: on QNX 8.0 receive IDs are 64-bit.
//!
//! `<sys/neutrino.h>` (SDP 8.0): `typedef _Int64t rcvid_t;`. libc 0.2.191
//! declares `MsgReceive_r` as returning `c_int`. This sends two messages to a
//! channel. The first is received with a header-correct declaration, the
//! second with libc's, and both receive IDs are printed.
//!
//! Run on the QNX target: `./rcvid_width`

#[cfg(not(target_os = "qnx"))]
fn main() {
    eprintln!("rcvid_width only runs on QNX 8.0");
}

#[cfg(target_os = "qnx")]
fn main() {
    qnx::main();
}

#[cfg(target_os = "qnx")]
mod qnx {
    use std::ffi::{c_int, c_long, c_void};
    use std::thread;

    extern "C" {
        // Header-correct, as in this crate's private `sys` module.
        #[link_name = "MsgReceive_r"]
        fn msg_receive_r_i64(chid: c_int, msg: *mut c_void, bytes: usize, info: *mut c_void)
            -> i64;
        #[link_name = "MsgReply_r"]
        fn msg_reply_r_i64(rcvid: i64, status: c_long, msg: *const c_void, bytes: usize) -> c_int;
    }

    pub fn main() {
        // SAFETY: raw FFI calls with valid arguments; buffers outlive every call.
        unsafe {
            let chid = libc::ChannelCreate_r(libc::_NTO_CHF_PRIVATE);
            assert!(chid >= 0, "ChannelCreate_r: {chid}");

            let server = thread::spawn(move || {
                let mut buf = [0u8; 64];
                let full = msg_receive_r_i64(
                    chid,
                    buf.as_mut_ptr().cast(),
                    buf.len(),
                    std::ptr::null_mut(),
                );
                println!("rcvid via SDP 8.0 header type (i64):  {full:>20}  0x{full:016x}");
                assert_eq!(msg_reply_r_i64(full, 0, std::ptr::null(), 0), 0);

                let trunc = libc::MsgReceive_r(
                    chid,
                    buf.as_mut_ptr().cast(),
                    buf.len(),
                    std::ptr::null_mut(),
                );
                println!(
                    "rcvid via libc 0.2.191 type (c_int):  {trunc:>20}  0x{:016x}",
                    trunc as u32
                );
                // Reply with the header-correct call so the client is released either way.
                assert_eq!(msg_reply_r_i64(trunc.into(), 0, std::ptr::null(), 0), 0);
                (full, trunc)
            });

            let coid = libc::ConnectAttach_r(0, 0, chid, libc::_NTO_SIDE_CHANNEL, 0);
            assert!(coid >= 0, "ConnectAttach_r: {coid}");
            for _ in 0..2 {
                let r = libc::MsgSend_r(coid, b"x".as_ptr().cast(), 1, std::ptr::null_mut(), 0);
                assert_eq!(r, 0, "MsgSend_r");
            }
            let (full, trunc) = server.join().unwrap();
            println!("fits in i32: {}", i32::try_from(full).is_ok());
            println!(
                "upper 32 bits lost by libc's declaration: 0x{:08x}",
                (full as u64) >> 32
            );
            println!("low 32 bits equal: {}", (full as u32) as i32 == trunc);
            libc::ConnectDetach_r(coid);
            libc::ChannelDestroy_r(chid);
        }
    }
}
