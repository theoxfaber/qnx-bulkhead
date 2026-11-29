/*
 * fault-probe: one client operation with a 3 s timeout, printed on one line.
 *   fault-probe write <path> <text>   write() the text
 *   fault-probe read  <path>          read() up to 64 bytes
 *   fault-probe stat  <path>          does the path resolve?
 * A blocked call is interrupted by SIGALRM (no SA_RESTART) and reported as
 * "timeout".
 */
#include <errno.h>
#include <fcntl.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static void on_alarm(int sig) { (void)sig; }

static int report_err(const char *what) {
    if (errno == EINTR)
        printf("%s: timeout (3 s)\n", what);
    else
        printf("%s: errno %d (%s)\n", what, errno, strerror(errno));
    return 0;
}

int main(int argc, char **argv) {
    if (argc < 3)
        return 2;
    struct sigaction sa;
    memset(&sa, 0, sizeof sa);
    sa.sa_handler = on_alarm; /* no SA_RESTART: blocked calls return EINTR */
    sigaction(SIGALRM, &sa, NULL);
    alarm(3);

    const char *op = argv[1], *path = argv[2];
    if (strcmp(op, "stat") == 0) {
        struct stat st;
        if (stat(path, &st) == 0)
            printf("stat: present\n");
        else if (errno == ENOENT)
            printf("stat: absent\n");
        else
            report_err("stat");
        return 0;
    }
    int fd = open(path, strcmp(op, "write") == 0 ? O_WRONLY : O_RDONLY);
    if (fd < 0)
        return report_err("open");
    if (strcmp(op, "write") == 0) {
        const char *text = argc > 3 ? argv[3] : "";
        ssize_t n = write(fd, text, strlen(text));
        if (n < 0)
            report_err("write");
        else
            printf("write: ok %zd bytes\n", n);
    } else {
        char buf[65] = {0};
        ssize_t n = read(fd, buf, 64);
        if (n < 0)
            report_err("read");
        else
            printf("read: ok \"%.*s\"\n", (int)strcspn(buf, "\n"), buf);
    }
    close(fd);
    return 0;
}
