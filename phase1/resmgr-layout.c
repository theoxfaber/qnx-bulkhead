/* qcc's (gcc's) view of the resmgr structs the Rust trampolines touch.
 * Compared against the sizes/offsets clang computes for the build.rs bindings. */
#include <sys/iofunc.h>
#include <sys/resmgr.h>
#include <sys/dispatch.h>
#include <stddef.h>
#include <stdio.h>
#define S(t) printf("size %-24s %zu\n", #t, sizeof(t))
#define O(t,f) printf("off  %-24s %zu\n", #t "." #f, offsetof(t, f))
int main(void) {
    S(iofunc_attr_t); O(iofunc_attr_t, flags); O(iofunc_attr_t, nbytes); O(iofunc_attr_t, mode);
    S(iofunc_ocb_t);  O(iofunc_ocb_t, attr); O(iofunc_ocb_t, ioflag); O(iofunc_ocb_t, offset);
    S(resmgr_context_t); O(resmgr_context_t, rcvid); O(resmgr_context_t, status);
    S(io_read_t); S(io_write_t); O(struct _io_write, nbytes); O(struct _io_write, xtype);
    S(resmgr_io_funcs_t); O(resmgr_io_funcs_t, read); O(resmgr_io_funcs_t, write);
    S(resmgr_connect_funcs_t); S(dispatch_context_t);
    printf("nfuncs connect %zu io %zu\n", (size_t)_RESMGR_CONNECT_NFUNCS, (size_t)_RESMGR_IO_NFUNCS);
    return 0;
}
