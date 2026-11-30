#!/bin/bash
# Write the resmgr bindings to target/bindgen/ffi_aarch64.rs for inspection.
# The crate itself generates them at build time (build.rs, same flags); they
# are not committed, because QNX's headers may not be redistributed.
# Run from macOS:  docker/run.sh bindgen/generate.sh
#
# clang 18 does not predefine the macros QNX's own gcc does, and the headers
# refuse to parse without them ("Endian not defined", "not configured for
# target"). The -D values below are copied from `qcc -Vgcc_ntoaarch64le -dM -E`.
set -euo pipefail
source "$HOME/qnx800/qnxsdp-env.sh" >/dev/null
cd "$(dirname "$0")/.."
OUT=target/bindgen/ffi_aarch64.rs
mkdir -p "$(dirname "$OUT")"

bindgen bindgen/wrapper.h \
  --allowlist-function 'dispatch_create|dispatch_destroy|dispatch_context_alloc|dispatch_context_free|dispatch_block|dispatch_handler|resmgr_attach|resmgr_detach|resmgr_msgget|iofunc_func_init|iofunc_attr_init_sized|iofunc_read_verify|iofunc_write_verify' \
  --allowlist-type 'iofunc_attr_t|iofunc_ocb_t|resmgr_context_t|io_read_t|io_write_t|resmgr_connect_funcs_t|resmgr_io_funcs_t|dispatch_context_t|resmgr_attr_t' \
  --allowlist-type '_io_msg_xtypes|_io__Uint16types' --constified-enum '_io_msg_xtypes|_io__Uint16types' \
  --allowlist-var 'IOFUNC_ATTR_(ATIME|MTIME|CTIME|DIRTY_SIZE|DIRTY_TIME)|O_APPEND|S_IFCHR' \
  --no-doc-comments \
  -o "$OUT" -- \
  --target=aarch64-unknown-nto-qnx8.0.0 \
  -D__QNXNTO__=1 -D__QNX__=800 -D__LITTLEENDIAN__=1 -D__unix__=1 -D__unix=1 -D__ELF__=1 \
  -isystem "$QNX_TARGET/usr/include"

echo "bindgen $(bindgen --version | cut -d' ' -f2): wrote $OUT ($(wc -l < "$OUT") lines)"
