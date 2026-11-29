//! The only place this crate touches FFI.
//!
//! Everything comes from the `libc` crate except the receive-ID (`rcvid_t`)
//! calls below. QNX 8.0's `<sys/neutrino.h>` declares
//! `typedef _Int64t rcvid_t;` (`__RCVID_T_SIZE 8`), but `libc` 0.2.191 declares
//! receive IDs as `c_int`. On the target a real receive ID looks like
//! `0x4000000100000001` and libc's declaration truncates it to `1`
//! (`examples/rcvid_width.rs` demonstrates this).
//!
//! Upstream: rust-lang/libc issue #5552, fix PR #5571. **Delete this shim
//! and call `libc` directly once #5571 is released.**
//!
//! On non-QNX hosts every call fails with `ENOSYS`, so the crate still builds
//! (docs, unit tests) but never pretends to work.

#![allow(non_camel_case_types, non_snake_case)]

use std::ffi::{c_int, c_long, c_void};

/// `rcvid_t` from `<sys/neutrino.h>` (SDP 8.0).
pub type rcvid_t = i64;

/// `struct _pulse` from `<sys/neutrino.h>`. 24 bytes, `code`@4, `value`@8,
/// `scoid`@16, measured on the target with `phase1/abi-check.c`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct _pulse {
    pub type_: u16,
    pub subtype: u16,
    pub code: i8,
    pub zero: [u8; 3],
    /// `union sigval { int sival_int; void *sival_ptr; }`
    pub value: i64,
    pub scoid: i32,
}

#[cfg(target_os = "qnx")]
mod imp {
    use super::*;

    pub use libc::_msg_info64 as msg_info;
    pub use libc::{
        ChannelCreate_r, ChannelDestroy_r, ConnectAttach_r, ConnectDetach_r, MsgSend_r,
        _NTO_CHF_PRIVATE, _NTO_COF_CLOEXEC, _NTO_SIDE_CHANNEL,
    };
    pub use libc::{EINVAL, EIO};

    // Header-correct declarations (SDP 8.0 sys/neutrino.h lines 776, 782, 786, 808).
    extern "C" {
        pub fn MsgReceive_r(
            chid: c_int,
            msg: *mut c_void,
            bytes: usize,
            info: *mut msg_info,
        ) -> rcvid_t;
        pub fn MsgReply_r(
            rcvid: rcvid_t,
            status: c_long,
            msg: *const c_void,
            bytes: usize,
        ) -> c_int;
        pub fn MsgError_r(rcvid: rcvid_t, err: c_int) -> c_int;
        pub fn MsgRead_r(rcvid: rcvid_t, msg: *mut c_void, bytes: usize, offset: usize) -> isize;
    }
}

#[cfg(not(target_os = "qnx"))]
mod imp {
    use super::*;
    use std::ffi::c_uint;

    // QNX errno values (measured on target), used only to build error values.
    pub const EINVAL: c_int = 22;
    pub const EIO: c_int = 5;
    pub const ENOSYS: c_int = 89;
    pub const _NTO_CHF_PRIVATE: u32 = 0x1000;
    pub const _NTO_COF_CLOEXEC: u32 = 1;
    pub const _NTO_SIDE_CHANNEL: u32 = 0x4000_0000;

    #[repr(C)]
    #[derive(Default)]
    pub struct msg_info {
        pub pid: i32,
        pub msglen: isize,
        pub srcmsglen: isize,
    }

    const NOSYS: c_int = -ENOSYS;
    pub unsafe fn ChannelCreate_r(_: c_uint) -> c_int {
        NOSYS
    }
    pub unsafe fn ChannelDestroy_r(_: c_int) -> c_int {
        NOSYS
    }
    pub unsafe fn ConnectAttach_r(_: u32, _: i32, _: c_int, _: c_uint, _: c_int) -> c_int {
        NOSYS
    }
    pub unsafe fn ConnectDetach_r(_: c_int) -> c_int {
        NOSYS
    }
    pub unsafe fn MsgSend_r(
        _: c_int,
        _: *const c_void,
        _: usize,
        _: *mut c_void,
        _: usize,
    ) -> c_long {
        NOSYS as c_long
    }
    pub unsafe fn MsgReceive_r(_: c_int, _: *mut c_void, _: usize, _: *mut msg_info) -> rcvid_t {
        NOSYS as rcvid_t
    }
    pub unsafe fn MsgReply_r(_: rcvid_t, _: c_long, _: *const c_void, _: usize) -> c_int {
        NOSYS
    }
    pub unsafe fn MsgError_r(_: rcvid_t, _: c_int) -> c_int {
        NOSYS
    }
    pub unsafe fn MsgRead_r(_: rcvid_t, _: *mut c_void, _: usize, _: usize) -> isize {
        NOSYS as isize
    }
}

pub use imp::*;

#[cfg(all(test, target_os = "qnx"))]
mod layout {
    // Values measured with phase1/abi-check.c on QNX 8.0 aarch64le.
    #[test]
    fn struct_sizes_match_sdp_8_0_headers() {
        assert_eq!(std::mem::size_of::<super::_pulse>(), 24);
        assert_eq!(std::mem::offset_of!(super::_pulse, code), 4);
        assert_eq!(std::mem::offset_of!(super::_pulse, value), 8);
        assert_eq!(std::mem::size_of::<super::msg_info>(), 64);
        assert_eq!(std::mem::offset_of!(super::msg_info, msglen), 32);
        assert_eq!(std::mem::offset_of!(super::msg_info, srcmsglen), 40);
    }
}
