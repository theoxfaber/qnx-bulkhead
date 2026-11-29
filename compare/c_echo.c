/*
 * c_echo: the same /dev echo device as examples/rustecho.rs, written in C the
 * way QNX's "Writing a Resource Manager" guide does it. Structure follows (but
 * does not copy) these SDP 8.0 doc pages:
 *   https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.resmgr/topic/skeleton_SIMPLE_ST_EG.html
 *   https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.resmgr/topic/read_write_Sample_IO_READ.html
 *   https://www.qnx.com/developers/docs/8.0/com.qnx.doc.neutrino.resmgr/topic/read_write_Sample_IO_WRITE.html
 *
 * Behaviour matches rustecho: write at offset (O_APPEND honoured), read back,
 * mode 0644, and writing "panic..." triggers a deliberate programming error,
 * here an assertion failure, the C counterpart of Rust's panic!.
 */
#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/iofunc.h>
#include <sys/dispatch.h>

#define MAX_IO (64 * 1024)

static resmgr_connect_funcs_t connect_funcs;
static resmgr_io_funcs_t io_funcs;
static iofunc_attr_t attr;
static char *store;
static size_t store_len;

static int io_read(resmgr_context_t *ctp, io_read_t *msg, RESMGR_OCB_T *ocb) {
    int status = iofunc_read_verify(ctp, msg, ocb, NULL);
    if (status != EOK)
        return status;
    if ((msg->i.xtype & _IO_XTYPE_MASK) != _IO_XTYPE_NONE)
        return ENOSYS;

    size_t off = (size_t)ocb->offset;
    size_t nleft = off < store_len ? store_len - off : 0;
    size_t nbytes = _IO_READ_GET_NBYTES(msg);
    if (nbytes > nleft)
        nbytes = nleft;
    int nparts = 0;
    if (nbytes > 0) {
        SETIOV(ctp->iov, store + off, nbytes);
        ocb->offset += nbytes;
        nparts = 1;
    }
    _IO_SET_READ_NBYTES(ctp, nbytes);
    if (msg->i.nbytes > 0)
        ocb->attr->flags |= IOFUNC_ATTR_ATIME;
    return _RESMGR_NPARTS(nparts);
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
    if (nbytes > MAX_IO)
        nbytes = MAX_IO;

    char *buf = malloc(nbytes ? nbytes : 1);
    if (buf == NULL)
        return ENOMEM;
    resmgr_msgget(ctp, buf, nbytes, sizeof(msg->i));

    /* Deliberate programming error, mirroring rustecho's panic!. */
    assert(!(nbytes >= 5 && memcmp(buf, "panic", 5) == 0));

    size_t off = (ocb->ioflag & O_APPEND) ? store_len : (size_t)ocb->offset;
    char *grown = realloc(store, off + nbytes ? off + nbytes : 1);
    if (grown == NULL) {
        free(buf);
        return ENOMEM;
    }
    store = grown;
    if (off > store_len)
        memset(store + store_len, 0, off - store_len);
    memcpy(store + off, buf, nbytes);
    store_len = off + nbytes;
    free(buf);
    fprintf(stderr, "c_echo: write offset %3zu <- %zu bytes (size now %zu)\n", off, nbytes, store_len);

    ocb->offset = (off_t)(off + nbytes);
    ocb->attr->nbytes = (off_t)store_len;
    _IO_SET_WRITE_NBYTES(ctp, nbytes);
    if (nbytes > 0)
        ocb->attr->flags |= IOFUNC_ATTR_MTIME | IOFUNC_ATTR_CTIME;
    return _RESMGR_NPARTS(0);
}

int main(int argc, char **argv) {
    (void)argc;
    dispatch_t *dpp = dispatch_create();
    if (dpp == NULL) {
        fprintf(stderr, "%s: Unable to allocate dispatch handle.\n", argv[0]);
        return EXIT_FAILURE;
    }
    resmgr_attr_t resmgr_attr;
    memset(&resmgr_attr, 0, sizeof resmgr_attr);
    resmgr_attr.nparts_max = 1;
    resmgr_attr.msg_max_size = 2048;

    iofunc_func_init(_RESMGR_CONNECT_NFUNCS, &connect_funcs, _RESMGR_IO_NFUNCS, &io_funcs);
    io_funcs.read = io_read;
    io_funcs.read64 = io_read;
    io_funcs.write = io_write;
    io_funcs.write64 = io_write;
    iofunc_attr_init(&attr, S_IFCHR | 0644, NULL, NULL);

    int id = resmgr_attach(dpp, &resmgr_attr, "/dev/c_echo", _FTYPE_ANY, 0,
                           &connect_funcs, &io_funcs, &attr);
    if (id == -1) {
        fprintf(stderr, "%s: Unable to attach name.\n", argv[0]);
        return EXIT_FAILURE;
    }
    fprintf(stderr, "c_echo: serving /dev/c_echo (pid %d)\n", getpid());

    dispatch_context_t *ctp = dispatch_context_alloc(dpp);
    while (1) {
        if ((ctp = dispatch_block(ctp)) == NULL) {
            fprintf(stderr, "block error\n");
            return EXIT_FAILURE;
        }
        dispatch_handler(ctp);
    }
    return EXIT_SUCCESS;
}
