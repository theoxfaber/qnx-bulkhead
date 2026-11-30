//! Generates the resource-manager FFI from the builder's own QNX SDP 8.0
//! headers. The bindings are not shipped in the repository: QNX's headers may
//! not be redistributed, so each builder generates them from their licensed SDP.
//!
//! Only for `aarch64-unknown-qnx` with `QNX_TARGET` set (source
//! `qnxsdp-env.sh`). Otherwise the resmgr module compiles its fallback, where
//! `Builder::attach` returns `ENOSYS`.
//!
//! The allowlists and `-D` flags match `bindgen/generate.sh`. clang does not
//! predefine the macros QNX's gcc does; the values are from
//! `qcc -Vgcc_ntoaarch64le -dM -E`.

use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(qnx_resmgr)");
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=bindgen/wrapper.h");
    println!("cargo::rerun-if-env-changed=QNX_TARGET");

    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    if os != "qnx" || arch != "aarch64" {
        return;
    }
    let Ok(qnx_target) = env::var("QNX_TARGET") else {
        println!(
            "cargo::warning=QNX_TARGET is not set (source qnxsdp-env.sh): building resmgr without \
             SDP bindings, so resmgr::Builder::attach returns ENOSYS"
        );
        return;
    };

    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("ffi_aarch64.rs");
    bindgen::Builder::default()
        .header("bindgen/wrapper.h")
        .allowlist_function(
            "dispatch_create|dispatch_destroy|dispatch_context_alloc|dispatch_context_free|\
             dispatch_block|dispatch_handler|resmgr_attach|resmgr_detach|resmgr_msgget|\
             iofunc_func_init|iofunc_attr_init_sized|iofunc_read_verify|iofunc_write_verify",
        )
        .allowlist_type(
            "iofunc_attr_t|iofunc_ocb_t|resmgr_context_t|io_read_t|io_write_t|\
             resmgr_connect_funcs_t|resmgr_io_funcs_t|dispatch_context_t|resmgr_attr_t",
        )
        .allowlist_type("_io_msg_xtypes|_io__Uint16types")
        .constified_enum("_io_msg_xtypes|_io__Uint16types")
        .allowlist_var("IOFUNC_ATTR_(ATIME|MTIME|CTIME|DIRTY_SIZE|DIRTY_TIME)|O_APPEND|S_IFCHR")
        .generate_comments(false)
        .clang_args([
            "--target=aarch64-unknown-nto-qnx8.0.0",
            "-D__QNXNTO__=1",
            "-D__QNX__=800",
            "-D__LITTLEENDIAN__=1",
            "-D__unix__=1",
            "-D__unix=1",
            "-D__ELF__=1",
            "-isystem",
            &format!("{qnx_target}/usr/include"),
        ])
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed on the QNX SDP 8.0 headers (is QNX_TARGET an SDP 8.0 install?)")
        .write_to_file(&out)
        .expect("could not write the generated bindings");
    println!("cargo::rustc-cfg=qnx_resmgr");
}
