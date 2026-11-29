/*
 * c_fault: C twin of examples/fault_device.rs for the fault study
 * (compare/FAULTS.md). Same resource-manager structure as c_echo.c (after
 * QNX's "Writing a Resource Manager" guide). Reads return "ok\n"; writing a
 * fault name makes io_write commit that fault. Faults are matched one to one
 * with the Rust device; where C has no direct equivalent the closest
 * everyday C bug is used and named in FAULTS.md.
 */
#include <assert.h>
#include <errno.h>
#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/iofunc.h>
#include <sys/dispatch.h>

static resmgr_connect_funcs_t connect_funcs;
static resmgr_io_funcs_t io_funcs;
static iofunc_attr_t attr;
static const char reply_text[] = "ok\n";

static unsigned long recurse(volatile unsigned long n) {
    volatile unsigned long frame[64];
    frame[0] = n;
    return recurse(n + 1) + frame[0];
}

/* Returns 0, or an errno to answer the client with. */
static int commit_fault(const char *cmd, size_t len) {
    if (strcmp(cmd, "panic") == 0) {
        assert(!"explicit panic");
    } else if (strcmp(cmd, "index_oob") == 0) {
        static unsigned char table[16];
        volatile size_t i = len + 1000;
        fprintf(stderr, "c_fault: table[%zu] = %u\n", (size_t)i, table[i]);
    } else if (strcmp(cmd, "none_unwrap") == 0) {
        /* C counterpart of unwrap() on None: using a lookup result that is NULL. */
        const unsigned char *first_ff = memchr(cmd, 0xFF, len);
        fprintf(stderr, "c_fault: first 0xFF = %u\n", *(volatile const unsigned char *)first_ff);
    } else if (strcmp(cmd, "div_zero") == 0) {
        volatile unsigned d = 0, n = 100;
        fprintf(stderr, "c_fault: 100 / 0 = %u\n", n / d);
    } else if (strcmp(cmd, "int_overflow") == 0) {
        volatile uint32_t x = UINT32_MAX, one = 1;
        fprintf(stderr, "c_fault: UINT32_MAX + 1 = %u\n", (uint32_t)(x + one));
    } else if (strcmp(cmd, "stack_overflow") == 0) {
        fprintf(stderr, "c_fault: depth %lu\n", recurse(1));
    } else if (strcmp(cmd, "infinite_loop") == 0) {
        for (;;)
            __asm__ volatile("" ::: "memory");
    } else if (strcmp(cmd, "null_deref") == 0) {
        volatile const unsigned char *p = NULL;
        fprintf(stderr, "c_fault: *NULL = %u\n", *p);
    } else if (strcmp(cmd, "oom") == 0) {
        volatile size_t size = (size_t)64 << 30;
        void *mem = malloc(size);
        if (mem == NULL) {
            fprintf(stderr, "c_fault: malloc(64 GiB) returned NULL\n");
            return ENOMEM; /* the documented C pattern checks malloc */
        }
        fprintf(stderr, "c_fault: allocated 64 GiB\n");
        free(mem);
    }
    return 0;
}

static int io_read(resmgr_context_t *ctp, io_read_t *msg, RESMGR_OCB_T *ocb) {
    int status = iofunc_read_verify(ctp, msg, ocb, NULL);
    if (status != EOK)
        return status;
    if ((msg->i.xtype & _IO_XTYPE_MASK) != _IO_XTYPE_NONE)
        return ENOSYS;
    size_t off = (size_t)ocb->offset, total = sizeof reply_text - 1;
    size_t nbytes = _IO_READ_GET_NBYTES(msg);
    if (off >= total)
        nbytes = 0;
    else if (nbytes > total - off)
        nbytes = total - off;
    if (nbytes > 0)
        SETIOV(ctp->iov, (void *)(reply_text + off), nbytes);
    ocb->offset += nbytes;
    _IO_SET_READ_NBYTES(ctp, nbytes);
    return _RESMGR_NPARTS(nbytes > 0 ? 1 : 0);
}

static int io_write(resmgr_context_t *ctp, io_write_t *msg, RESMGR_OCB_T *ocb) {
    int status = iofunc_write_verify(ctp, msg, ocb, NULL);
    if (status != EOK)
        return status;
    if ((msg->i.xtype & _IO_XTYPE_MASK) != _IO_XTYPE_NONE)
        return ENOSYS;
    size_t nbytes = _IO_WRITE_GET_NBYTES(msg);
    if (nbytes > (size_t)ctp->info.srcmsglen - (size_t)ctp->offset - sizeof(io_write_t))
        return EBADMSG;
    char cmd[64] = {0};
    size_t take = nbytes < sizeof cmd - 1 ? nbytes : sizeof cmd - 1;
    resmgr_msgget(ctp, cmd, take, sizeof(msg->i));
    while (take > 0 && (cmd[take - 1] == '\n' || cmd[take - 1] == ' '))
        cmd[--take] = '\0';
    fprintf(stderr, "c_fault: write \"%s\"\n", cmd);
    int err = commit_fault(cmd, take);
    if (err != 0)
        return err;
    _IO_SET_WRITE_NBYTES(ctp, nbytes);
    return _RESMGR_NPARTS(0);
}

int main(int argc, char **argv) {
    const char *path = argc > 1 ? argv[1] : "/dev/fault_c";
    dispatch_t *dpp = dispatch_create();
    if (dpp == NULL)
        return EXIT_FAILURE;
    iofunc_func_init(_RESMGR_CONNECT_NFUNCS, &connect_funcs, _RESMGR_IO_NFUNCS, &io_funcs);
    io_funcs.read = io_read;
    io_funcs.read64 = io_read;
    io_funcs.write = io_write;
    io_funcs.write64 = io_write;
    iofunc_attr_init(&attr, S_IFCHR | 0666, NULL, NULL);
    if (resmgr_attach(dpp, NULL, path, _FTYPE_ANY, 0, &connect_funcs, &io_funcs, &attr) == -1) {
        fprintf(stderr, "c_fault: unable to attach %s\n", path);
        return EXIT_FAILURE;
    }
    fprintf(stderr, "c_fault: serving %s (pid %d)\n", path, getpid());
    dispatch_context_t *ctp = dispatch_context_alloc(dpp);
    for (;;) {
        if ((ctp = dispatch_block(ctp)) == NULL)
            return EXIT_FAILURE;
        dispatch_handler(ctp);
    }
}
