//! Resource managers: serve a path such as `/dev/rustecho` so that ordinary
//! `open`/`read`/`write` calls from any process become messages to Rust code.
//!
//! ```no_run
//! use qnx_ipc::resmgr::{Builder, Device};
//! use qnx_ipc::Result;
//!
//! struct Echo(Vec<u8>);
//!
//! impl Device for Echo {
//!     fn read(&mut self, offset: u64, buf: &mut [u8]) -> Result<usize> {
//!         let start = (offset as usize).min(self.0.len());
//!         let n = buf.len().min(self.0.len() - start);
//!         buf[..n].copy_from_slice(&self.0[start..start + n]);
//!         Ok(n)
//!     }
//!     fn write(&mut self, _offset: u64, data: &[u8]) -> Result<usize> {
//!         self.0 = data.to_vec();
//!         Ok(data.len())
//!     }
//! }
//!
//! fn main() -> Result<()> {
//!     Builder::new("/dev/rustecho")
//!         .permissions(0o666)
//!         .attach(Echo(Vec::new()))?
//!         .run()?;
//!     unreachable!()
//! }
//! ```
//!
//! # How it maps onto the C framework
//!
//! `attach` builds one heap-pinned, `#[repr(C)]` block that the C library
//! keeps pointers into for as long as the path is registered:
//!
//! ```text
//! Pin<Box<Inner<D>>> {
//!     attr:          iofunc_attr_t,          // MUST be first: passed as the resmgr handle,
//!                                            // recovered in callbacks from ocb->attr
//!     connect_funcs: resmgr_connect_funcs_t, // iofunc_func_init defaults
//!     io_funcs:      resmgr_io_funcs_t,      // defaults + read/write trampolines for D
//!     device:        D,
//! }
//! ```
//!
//! The `read`/`write` trampolines are `extern "C"` functions generic over `D`.
//! They:
//! 1. run `iofunc_read_verify` / `iofunc_write_verify` (permissions, open mode),
//! 2. reject unsupported `xtype` values with `ENOSYS`,
//! 3. for writes, pull payload bytes that did not fit in the receive buffer
//!    with `resmgr_msgget`,
//! 4. call `D::read` / `D::write` inside `catch_unwind` (a panic becomes `EIO`),
//! 5. advance `ocb->offset`, update access/modify times, and reply.
//!
//! `run` is a single-threaded `dispatch_block` / `dispatch_handler` loop, so
//! `&mut D` is sound without locking. A thread-pool variant needs `D: Sync`
//! plus the `iofunc` attribute lock and is a later milestone.

use crate::error::Result;
use std::convert::Infallible;
use std::marker::PhantomData;

/// The behaviour behind a resource-manager path.
///
/// Every method has a sensible default, so a device implements only what it
/// supports. Unsupported operations return `ENOSYS` to the client.
pub trait Device: 'static {
    /// Handles `read()`: fill `buf` with data starting at `offset` and return
    /// the byte count (`0` means end of file).
    fn read(&mut self, offset: u64, buf: &mut [u8]) -> Result<usize> {
        let _ = (offset, buf);
        Err(crate::Errno::new(libc::ENOSYS))
    }

    /// Handles `write()`: consume `data` written at `offset` and return how
    /// many bytes were accepted.
    fn write(&mut self, offset: u64, data: &[u8]) -> Result<usize> {
        let _ = (offset, data);
        Err(crate::Errno::new(libc::ENOSYS))
    }

    /// Reported as `st_size` by `stat()`/`ls -l`.
    fn size(&self) -> u64 {
        0
    }
}

/// Configures a path before it is registered.
#[derive(Debug, Clone)]
#[allow(dead_code)] // fields are consumed once `attach` is implemented (M2)
pub struct Builder {
    path: String,
    permissions: u32,
}

/// A registered path served by a [`Device`].
///
/// Dropping it unregisters the path (`resmgr_detach`) and destroys the
/// dispatch handle (`dispatch_destroy`).
pub struct ResourceManager<D: Device> {
    _device: PhantomData<D>,
}

impl Builder {
    /// Starts configuring a resource manager for `path` (e.g. `/dev/rustecho`).
    pub fn new(path: impl Into<String>) -> Self {
        Builder {
            path: path.into(),
            permissions: 0o666,
        }
    }

    /// Unix permission bits for the node (default `0o666`).
    pub fn permissions(mut self, mode: u32) -> Self {
        self.permissions = mode & 0o7777;
        self
    }

    /// Registers the path in the pathname space and returns the manager.
    ///
    /// Requires the `PROCMGR_AID_PATHSPACE` ability (root, by default).
    pub fn attach<D: Device>(self, device: D) -> Result<ResourceManager<D>> {
        let _ = device;
        todo!("dispatch_create, iofunc_func_init, iofunc_attr_init_sized(S_IFCHR | perms), resmgr_attach, dispatch_context_alloc")
    }
}

impl<D: Device> ResourceManager<D> {
    /// Serves requests on the current thread until an unrecoverable error.
    pub fn run(self) -> Result<Infallible> {
        todo!("loop: dispatch_block + dispatch_handler")
    }

    /// Serves one request, then returns. Useful in tests and custom loops.
    pub fn run_once(&mut self) -> Result<()> {
        todo!("dispatch_block; dispatch_handler")
    }
}
