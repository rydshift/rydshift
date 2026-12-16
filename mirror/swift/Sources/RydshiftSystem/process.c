// What a forked child calls, on each platform the mirror runs on.

#include <errno.h>
#include <stddef.h>
#include <signal.h>
#include <unistd.h>

#if defined(__APPLE__)
#include <TargetConditionals.h>
#endif

#include "RydshiftSystem.h"

pid_t rydshift_fork(void) {
#if defined(__APPLE__) && (TARGET_OS_TV || TARGET_OS_WATCH)
    errno = ENOTSUP;
    return -1;
#else
    return fork();
#endif
}

int rydshift_default_sigpipe(void) { return signal(SIGPIPE, SIG_DFL) == SIG_ERR ? -1 : 0; }

int rydshift_ignore_sigpipe(void) { return signal(SIGPIPE, SIG_IGN) == SIG_ERR ? -1 : 0; }

extern char **environ;

int rydshift_execvp_in(const char *file, char *const argv[], char *const envp[]) {
    char **previous = environ;
    if (envp != NULL) environ = (char **)envp;
    execvp(file, argv);
    int failed = errno;
    environ = previous;
    return failed;
}
