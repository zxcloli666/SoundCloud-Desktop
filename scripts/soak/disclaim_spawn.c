#include <errno.h>
#include <signal.h>
#include <spawn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

extern int responsibility_spawnattrs_setdisclaim(posix_spawnattr_t *attrs, int disclaim);
extern char **environ;

static volatile sig_atomic_t child_pid = 0;

static void forward_signal(int sig) {
    pid_t target = (pid_t)child_pid;
    if (target > 0) {
        kill(target, sig);
    }
}

int main(int argc, char **argv) {
    if (argc < 2) {
        fprintf(stderr, "usage: disclaim_spawn <program> [args...]\n");
        return 2;
    }

    posix_spawnattr_t attr;
    if (posix_spawnattr_init(&attr) != 0) {
        fprintf(stderr, "posix_spawnattr_init failed\n");
        return 3;
    }
    if (responsibility_spawnattrs_setdisclaim(&attr, 1) != 0) {
        posix_spawnattr_destroy(&attr);
        fprintf(stderr, "responsibility_spawnattrs_setdisclaim failed\n");
        return 4;
    }

    signal(SIGTERM, forward_signal);
    signal(SIGINT, forward_signal);
    signal(SIGHUP, forward_signal);

    pid_t pid = 0;
    int rc = posix_spawnp(&pid, argv[1], NULL, &attr, &argv[1], environ);
    posix_spawnattr_destroy(&attr);
    if (rc != 0) {
        fprintf(stderr, "posix_spawnp(%s) failed: %s\n", argv[1], strerror(rc));
        return 127;
    }

    child_pid = (sig_atomic_t)pid;
    fprintf(stderr, "SOAK_HOST_PID=%d\n", (int)pid);
    fflush(stderr);

    int status = 0;
    while (waitpid(pid, &status, 0) < 0) {
        if (errno != EINTR) {
            return 1;
        }
    }
    if (WIFEXITED(status)) {
        return WEXITSTATUS(status);
    }
    if (WIFSIGNALED(status)) {
        return 128 + WTERMSIG(status);
    }
    return 1;
}
