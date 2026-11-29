//! QNX 8.0 POSIX-layer (`iofunc`) attribute and handler table abstractions.
//!
//! This module will hold safe wrappers around:
//! - `iofunc_attr_init_sized` (`IoAttr::new`)
//! - `iofunc_func_init` (`IoFuncs::with_defaults`)
//! - `resmgr_connect_funcs_t` and `resmgr_io_funcs_t`
//! - `io_read` / `io_write` handler traits and default fallbacks (`iofunc_read_default`, `iofunc_write_default`)

/// Wrapper around QNX `iofunc_attr_t` (per-name device attributes).
#[derive(Debug)]
pub struct IoAttr {
    _marker: (),
}

/// Wrapper around QNX `resmgr_connect_funcs_t` and `resmgr_io_funcs_t` tables.
#[derive(Debug)]
pub struct IoFuncs {
    _marker: (),
}

/// Trait for custom `_IO_READ` / `_IO_WRITE` resource-manager handlers.
///
/// Mirrors the `resmgr_io_funcs_t` `read` and `write` callback shapes:
/// `int (*)(resmgr_context_t *ctp, io_read_t *msg, RESMGR_OCB_T *ocb)`.
pub trait IoHandler {
    /// Handles a client `read()` (`_IO_READ`) request.
    fn io_read(&mut self, max_bytes: usize) -> Result<usize, i32>;

    /// Handles a client `write()` (`_IO_WRITE`) request.
    fn io_write(&mut self, data: &[u8]) -> Result<usize, i32>;
}

impl IoAttr {
    /// Initializes an `iofunc_attr_t` with `mode` via `iofunc_attr_init_sized`.
    pub fn new(mode: u32) -> Self {
        let _ = mode;
        // Intent: allocate and initialize iofunc_attr_t via iofunc_attr_init_sized(..., sizeof(iofunc_attr_t)).
        todo!()
    }
}

impl IoFuncs {
    /// Populates connect and I/O function tables with POSIX defaults via `iofunc_func_init`.
    pub fn with_defaults() -> Self {
        // Intent: call iofunc_func_init(_RESMGR_CONNECT_NFUNCS, ..., _RESMGR_IO_NFUNCS, ...).
        todo!()
    }

    /// Registers a custom `io_read` handler in `resmgr_io_funcs_t.read`.
    pub fn set_read_handler<H: IoHandler>(&mut self) {
        // Intent: install an extern "C" trampoline for resmgr_io_funcs_t.read delegating to H::io_read.
        todo!()
    }

    /// Registers a custom `io_write` handler in `resmgr_io_funcs_t.write`.
    pub fn set_write_handler<H: IoHandler>(&mut self) {
        // Intent: install an extern "C" trampoline for resmgr_io_funcs_t.write delegating to H::io_write.
        todo!()
    }
}
