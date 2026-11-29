//! QNX 8.0 aarch64le implementation over the bindgen-generated `ffi_aarch64`.

use super::ffi_aarch64 as ffi;
use super::Device;
use crate::error::{Errno, Result};
use crate::sys;
use std::ffi::{c_int, c_long, c_uint, CString};
use std::mem::{size_of, zeroed};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

const EOK: c_int = 0;
/// `_RESMGR_NOREPLY` (`INT_MIN + 0`, sys/resmgr.h:211): the handler replied itself.
const RESMGR_NOREPLY: c_int = c_int::MIN;
/// `_RESMGR_DETACH_ALL` (sys/resmgr.h:235).
const RESMGR_DETACH_ALL: c_uint = 0;
/// `_RESMGR_FLAG_SELF` (sys/resmgr.h:228): allow resolving names to itself.
const RESMGR_FLAG_SELF: c_uint = 0x0200;
/// Largest single read/write served; larger requests are answered partially,
/// which POSIX read()/write() callers already handle.
const MAX_IO: usize = 64 * 1024;

/// Everything the C library holds pointers into. `attr` must be the first
/// field: the framework hands it back as `ocb->attr`, and we cast that pointer
/// to `*mut Inner<D>`.
#[repr(C)]
struct Inner<D> {
    attr: ffi::iofunc_attr_t,
    connect_funcs: ffi::resmgr_connect_funcs_t,
    io_funcs: ffi::resmgr_io_funcs_t,
    device: D,
}

pub(super) struct Registration<D: Device> {
    dpp: *mut ffi::dispatch_t,
    ctp: *mut ffi::dispatch_context_t,
    id: c_int,
    /// Owned (from `Box::into_raw`), freed in `Drop`. Held raw rather than as
    /// a `Box` because C code and the trampolines access it through raw
    /// pointers while we're inside `dispatch_handler`.
    inner: *mut Inner<D>,
}

fn last_errno() -> Errno {
    Errno::new(
        std::io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or(libc::EIO),
    )
}

/// `_RESMGR_CONNECT_NFUNCS` / `_RESMGR_IO_NFUNCS` (sys/resmgr.h:166, 209):
/// `(sizeof(table) - sizeof(unsigned)) / sizeof(void *)`.
const fn nfuncs<T>() -> c_uint {
    ((size_of::<T>() - size_of::<c_uint>()) / size_of::<*const ()>()) as c_uint
}

/// `_IO_READ_GET_NBYTES(msg)` (sys/iofunc.h:231, 64-bit size_t branch):
/// the low 32 bits, plus `nbytes_hi << 32` when the message is `_IO_READ64`.
unsafe fn read_nbytes(msg: *const ffi::io_read_t) -> u64 {
    // SAFETY: caller passes the framework's message; `i` and `i64_` overlap
    // by design (sys/iomsg.h:462), and `i64_` is only read for _IO_READ64.
    unsafe {
        let lo = u64::from((*msg).i.nbytes);
        if u32::from((*msg).i.type_) == ffi::_io__Uint16types__IO_READ64 {
            lo | (u64::from((*msg).i64_.nbytes_hi) << 32)
        } else {
            lo
        }
    }
}

/// `_IO_WRITE_GET_NBYTES(msg)` (sys/iofunc.h:232), as for [`read_nbytes`].
unsafe fn write_nbytes(msg: *const ffi::io_write_t) -> u64 {
    // SAFETY: as for read_nbytes (sys/iomsg.h:427).
    unsafe {
        let lo = u64::from((*msg).i.nbytes);
        if u32::from((*msg).i.type_) == ffi::_io__Uint16types__IO_WRITE64 {
            lo | (u64::from((*msg).i64_.nbytes_hi) << 32)
        } else {
            lo
        }
    }
}

fn to_off_t(n: u64) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

impl<D: Device> Registration<D> {
    pub(super) fn attach(path: &str, perms: u32, allow_self: bool, device: D) -> Result<Self> {
        let cpath = CString::new(path).map_err(|_| Errno::new(libc::EINVAL))?;

        // SAFETY: the three C structs are plain data (integers, pointers,
        // Option<fn>), for which all-zero is valid; they are fully initialised
        // by iofunc_func_init / iofunc_attr_init_sized below.
        let inner = Box::into_raw(Box::new(Inner {
            attr: unsafe { zeroed() },
            connect_funcs: unsafe { zeroed() },
            io_funcs: unsafe { zeroed() },
            device,
        }));

        // SAFETY: `inner` is a valid, exclusively owned allocation. Pointers
        // into it given to resmgr_attach stay valid until Drop, which detaches
        // before freeing. On every error path we detach/destroy what was
        // created and free `inner`.
        unsafe {
            let i = &mut *inner;
            ffi::iofunc_func_init(
                nfuncs::<ffi::resmgr_connect_funcs_t>(),
                &mut i.connect_funcs,
                nfuncs::<ffi::resmgr_io_funcs_t>(),
                &mut i.io_funcs,
            );
            // As in QNX's "Sample code for handling _IO_READ messages", the
            // same handler serves both the 32- and 64-bit message forms.
            i.io_funcs.read = Some(io_read::<D>);
            i.io_funcs.read64 = Some(io_read::<D>);
            i.io_funcs.write = Some(io_write::<D>);
            i.io_funcs.write64 = Some(io_write::<D>);
            ffi::iofunc_attr_init_sized(
                &mut i.attr,
                ffi::S_IFCHR | perms,
                ptr::null_mut(),
                ptr::null_mut(),
                size_of::<ffi::iofunc_attr_t>(),
            );
            i.attr.nbytes = to_off_t(i.device.size());

            let dpp = ffi::dispatch_create();
            if dpp.is_null() {
                let e = last_errno();
                drop(Box::from_raw(inner));
                return Err(e);
            }
            let id = ffi::resmgr_attach(
                dpp,
                ptr::null_mut(),
                cpath.as_ptr(),
                ffi::_file_type__FTYPE_ANY,
                if allow_self { RESMGR_FLAG_SELF } else { 0 },
                &i.connect_funcs,
                &i.io_funcs,
                &mut i.attr,
            );
            if id == -1 {
                let e = last_errno();
                ffi::dispatch_destroy(dpp);
                drop(Box::from_raw(inner));
                return Err(e);
            }
            let ctp = ffi::dispatch_context_alloc(dpp);
            if ctp.is_null() {
                let e = last_errno();
                ffi::resmgr_detach(dpp, id, RESMGR_DETACH_ALL);
                ffi::dispatch_destroy(dpp);
                drop(Box::from_raw(inner));
                return Err(e);
            }
            Ok(Registration {
                dpp,
                ctp,
                id,
                inner,
            })
        }
    }

    pub(super) fn run_once(&mut self) -> Result<()> {
        // SAFETY: ctp was allocated for dpp and is only used by this thread.
        unsafe {
            let ctp = ffi::dispatch_block(self.ctp);
            if ctp.is_null() {
                let e = last_errno();
                return if e.raw() == libc::EINTR {
                    Ok(())
                } else {
                    Err(e)
                };
            }
            self.ctp = ctp;
            // -1 means "no handler / handler failed"; the framework has already
            // answered the client (e.g. ENOSYS), so the server just continues.
            ffi::dispatch_handler(self.ctp);
        }
        Ok(())
    }

    pub(super) fn device(&self) -> &D {
        // SAFETY: inner is valid until Drop; no handler runs while &self is held
        // outside run_once.
        unsafe { &(*self.inner).device }
    }
}

impl<D: Device> Drop for Registration<D> {
    fn drop(&mut self) {
        // SAFETY: detach first so no callback can run, then free in reverse
        // order of creation.
        unsafe {
            ffi::resmgr_detach(self.dpp, self.id, RESMGR_DETACH_ALL);
            ffi::dispatch_context_free(self.ctp);
            ffi::dispatch_destroy(self.dpp);
            drop(Box::from_raw(self.inner));
        }
    }
}

/// `_IO_READ` handler. Replies itself with the header-correct `MsgReply_r`
/// (the reply buffer is a local `Vec`, which must not outlive this call).
unsafe extern "C" fn io_read<D: Device>(
    ctp: *mut ffi::resmgr_context_t,
    msg: *mut ffi::io_read_t,
    ocb: *mut ffi::iofunc_ocb_t,
) -> c_int {
    // SAFETY: called by the resmgr framework with valid ctp/msg/ocb for a
    // binding created by our resmgr_attach, so ocb->attr points at
    // Inner<D>.attr (first field). Single-threaded dispatch: no aliasing.
    unsafe {
        let status = ffi::iofunc_read_verify(ctp, msg, ocb, ptr::null_mut());
        if status != EOK {
            return status;
        }
        if (*msg).i.xtype & ffi::_io_msg_xtypes__IO_XTYPE_MASK != ffi::_io_msg_xtypes__IO_XTYPE_NONE
        {
            return libc::ENOSYS;
        }
        let inner = (*ocb).attr.cast::<Inner<D>>();
        let requested = read_nbytes(msg);
        let want = usize::try_from(requested).unwrap_or(usize::MAX).min(MAX_IO);
        let offset = (*ocb).offset.max(0) as u64;
        let mut buf = vec![0u8; want];

        let n = match catch_unwind(AssertUnwindSafe(|| (*inner).device.read(offset, &mut buf))) {
            Ok(Ok(n)) => n.min(want),
            Ok(Err(e)) => return e.raw(),
            Err(_) => return libc::EIO,
        };
        (*ocb).offset += n as i64;
        if requested > 0 {
            (*inner).attr.flags |= ffi::IOFUNC_ATTR_ATIME | ffi::IOFUNC_ATTR_DIRTY_TIME;
        }
        // If the client vanished meanwhile there is nobody to report to.
        let _ = sys::MsgReply_r((*ctp).rcvid, n as c_long, buf.as_ptr().cast(), n);
        RESMGR_NOREPLY
    }
}

/// `_IO_WRITE` handler.
unsafe extern "C" fn io_write<D: Device>(
    ctp: *mut ffi::resmgr_context_t,
    msg: *mut ffi::io_write_t,
    ocb: *mut ffi::iofunc_ocb_t,
) -> c_int {
    // SAFETY: as for io_read.
    unsafe {
        let status = ffi::iofunc_write_verify(ctp, msg, ocb, ptr::null_mut());
        if status != EOK {
            return status;
        }
        if (*msg).i.xtype & ffi::_io_msg_xtypes__IO_XTYPE_MASK != ffi::_io_msg_xtypes__IO_XTYPE_NONE
        {
            return libc::ENOSYS;
        }
        let nbytes = write_nbytes(msg);
        // As in QNX's "Sample code for handling _IO_WRITE messages": reject a
        // write that claims more bytes than the client's message carries.
        let carried = usize::try_from((*ctp).info.srcmsglen)
            .unwrap_or(0)
            .saturating_sub((*ctp).offset)
            .saturating_sub(size_of::<ffi::io_write_t>());
        if nbytes > carried as u64 {
            return libc::EBADMSG;
        }
        let take = usize::try_from(nbytes).unwrap_or(usize::MAX).min(MAX_IO);
        let mut data = vec![0u8; take];
        // The payload follows the io_write_t header in the client's message.
        let got = ffi::resmgr_msgget(
            ctp,
            data.as_mut_ptr().cast(),
            take,
            size_of::<ffi::io_write_t>(),
        );
        if got < 0 {
            return last_errno().raw();
        }
        data.truncate(got as usize);

        let inner = (*ocb).attr.cast::<Inner<D>>();
        // ocb->ioflag is open()'s oflag + 1 (sys/iofunc.h:242); the +1 only
        // touches the access-mode bits, so O_APPEND is intact.
        let append = (*ocb).ioflag as u32 & ffi::O_APPEND != 0;
        let offset = if append {
            (*inner).attr.nbytes
        } else {
            (*ocb).offset
        }
        .max(0) as u64;

        let result = catch_unwind(AssertUnwindSafe(|| {
            let n = (*inner).device.write(offset, &data)?;
            Ok::<_, Errno>((n.min(data.len()), (*inner).device.size()))
        }));
        let (n, size) = match result {
            Ok(Ok(v)) => v,
            Ok(Err(e)) => return e.raw(),
            Err(_) => return libc::EIO,
        };
        (*ocb).offset = to_off_t(offset + n as u64);
        (*inner).attr.nbytes = to_off_t(size);
        (*inner).attr.flags |= ffi::IOFUNC_ATTR_MTIME
            | ffi::IOFUNC_ATTR_CTIME
            | ffi::IOFUNC_ATTR_DIRTY_TIME
            | ffi::IOFUNC_ATTR_DIRTY_SIZE;
        // _IO_SET_WRITE_NBYTES(ctp, n) == ctp->status = n (sys/iomsg.h:446)
        (*ctp).status = n as c_long;
        0 // _RESMGR_NPARTS(0): framework replies with ctp->status, no data
    }
}

#[cfg(test)]
mod layout {
    use super::*;
    use std::mem::offset_of;

    /// Values printed by `phase1/resmgr-layout.c` compiled with qcc (gcc) and
    /// run on QNX 8.0 aarch64le, guarding against clang/gcc disagreement in
    /// the bindgen output (which was generated with hand-supplied -D macros).
    #[test]
    fn layouts_match_qcc_on_target() {
        assert_eq!(size_of::<ffi::iofunc_attr_t>(), 128);
        assert_eq!(offset_of!(ffi::iofunc_attr_t, flags), 40);
        assert_eq!(offset_of!(ffi::iofunc_attr_t, nbytes), 56);
        assert_eq!(offset_of!(ffi::iofunc_attr_t, mode), 104);
        assert_eq!(size_of::<ffi::iofunc_ocb_t>(), 32);
        assert_eq!(offset_of!(ffi::iofunc_ocb_t, ioflag), 8);
        assert_eq!(offset_of!(ffi::iofunc_ocb_t, offset), 16);
        assert_eq!(size_of::<ffi::resmgr_context_t>(), 152);
        assert_eq!(offset_of!(ffi::resmgr_context_t, rcvid), 0);
        assert_eq!(offset_of!(ffi::resmgr_context_t, status), 112);
        assert_eq!(size_of::<ffi::io_write_t>(), 16);
        assert_eq!(size_of::<ffi::resmgr_io_funcs_t>(), 272);
        assert_eq!(offset_of!(ffi::resmgr_io_funcs_t, read), 8);
        assert_eq!(offset_of!(ffi::resmgr_io_funcs_t, write), 16);
        assert_eq!(nfuncs::<ffi::resmgr_connect_funcs_t>(), 9);
        assert_eq!(nfuncs::<ffi::resmgr_io_funcs_t>(), 33);
    }
}
