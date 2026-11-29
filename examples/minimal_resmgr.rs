//! Example skeleton of a minimal QNX 8.0 resource manager (`/dev/mynull`).
//!
//! Mirrors the canonical C flow from `resmgr_attach()` in `API-REFERENCE.md`:
//! 1. `Dispatcher::create()` (`dispatch_create`)
//! 2. `IoFuncs::with_defaults()` (`iofunc_func_init`)
//! 3. `IoAttr::new(...)` (`iofunc_attr_init_sized`)
//! 4. `Dispatcher::attach_path(...)` (`resmgr_attach`)
//! 5. `Dispatcher::alloc_context()` (`dispatch_context_alloc`)
//! 6. `ctx.block()` + `ctx.handle()` loop (`dispatch_block` / `dispatch_handler`)

use qnx_ipc::iofunc::{IoAttr, IoFuncs};
use qnx_ipc::resmgr::{Dispatcher, ResmgrAttr};

fn run_resmgr() -> Result<(), i32> {
    // Intent: initialize dispatch handle, POSIX default tables, attribute struct, and run event loop.
    let _dpp = Dispatcher::create()?;
    let _funcs = IoFuncs::with_defaults();
    let mut _attr = IoAttr::new(0o666);
    let _resmgr_attr = ResmgrAttr {
        nparts_max: 1,
        msg_max_size: 2048,
    };
    todo!()
}

fn main() {
    // Intent: invoke run_resmgr() and report any QNX errno error on exit.
    let _ = run_resmgr();
}
