/* Prints exactly what a client sees: write() result + errno, and st_size. */
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
int main(int argc, char **argv) {
    const char *path = "/dev/rustecho", *text = argc > 1 ? argv[1] : "x";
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
