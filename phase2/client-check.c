/* Prints exactly what a client sees: write() result + errno, and st_size. */
#include <errno.h>
#include <stdlib.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
#include <sys/iomsg.h>
#include <sys/neutrino.h>

/* --raw: hand-built I/O messages sent straight to the fd (an fd is a
 * connection ID on QNX), to exercise paths normal read()/write() don't use. */
static int raw_checks(const char *path) {
    int fd = open(path, O_RDWR);
    if (fd < 0) { printf("open: %s (errno %d)\n", strerror(errno), errno); return 1; }

    struct { struct _io_write64 h; char data[9]; } w64 = {0};
    w64.h.type = _IO_WRITE64; w64.h.nbytes = 9; w64.h.nbytes_hi = 0;
    memcpy(w64.data, "via write", 9);
    long r = MsgSend(fd, &w64, sizeof w64.h + 9, NULL, 0);
    printf("_IO_WRITE64 nbytes=9: MsgSend -> %ld%s%s\n", r, r < 0 ? ", " : "", r < 0 ? strerror(errno) : "");

    lseek(fd, 0, SEEK_SET);
    struct _io_read64 r64 = {0};
    r64.type = _IO_READ64; r64.nbytes = 64; r64.nbytes_hi = 0;
    char buf[65] = {0};
    r = MsgSend(fd, &r64, sizeof r64, buf, 64);
    printf("_IO_READ64  nbytes=64: MsgSend -> %ld, data \"%.*s\"\n", r, r > 0 ? (int)r : 0, buf);

    struct { struct _io_write h; char data[5]; } lie = {0};
    lie.h.type = _IO_WRITE; lie.h.nbytes = 100;           /* claims 100 bytes ... */
    memcpy(lie.data, "short", 5);                         /* ... carries 5 */
    r = MsgSend(fd, &lie, sizeof lie.h + 5, NULL, 0);
    printf("_IO_WRITE claiming 100, carrying 5: MsgSend -> %ld, errno %d (%s)\n", r, errno, strerror(errno));
    close(fd);
    return 0;
}

int main(int argc, char **argv) {
    const char *path = getenv("DEV") ? getenv("DEV") : "/dev/rustecho";
    if (argc > 1 && strcmp(argv[1], "--raw") == 0) return raw_checks(path);
    const char *text = argc > 1 ? argv[1] : "x";
    struct stat st;
    if (stat(path, &st) == 0) printf("stat: st_size=%lld mode=%o\n", (long long)st.st_size, (unsigned)st.st_mode);
    int fd = open(path, O_WRONLY | O_TRUNC);
    if (fd < 0) { printf("open: %s (errno %d)\n", strerror(errno), errno); return 1; }
    ssize_t n = write(fd, text, strlen(text));
    if (n < 0) printf("write(\"%s\"): -1, errno %d (%s)\n", text, errno, strerror(errno));
    else printf("write(\"%s\"): %zd bytes\n", text, n);
    close(fd);
    if (stat(path, &st) == 0) printf("stat: st_size=%lld\n", (long long)st.st_size);
    return 0;
}
