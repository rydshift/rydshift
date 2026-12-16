// What Linux's C library declares only for a program that asks for GNU's extensions, which
// Swift's Glibc module does not: each call as Rust's Unix library makes it. On every platform,
// what a forked child calls, which Swift declares nowhere or cannot call.

#ifndef RYDSHIFT_SYSTEM_H
#define RYDSHIFT_SYSTEM_H

#include <sys/types.h>

/// `fork`: 0 in the child, the child's number in the parent, -1 with `errno` set where it fails
/// and with `ENOTSUP` where the platform forbids it, as tvOS and watchOS do.
pid_t rydshift_fork(void);

/// `signal(SIGPIPE, SIG_DFL)`: -1 with `errno` set where it fails.
int rydshift_default_sigpipe(void);

/// `signal(SIGPIPE, SIG_IGN)`: -1 with `errno` set where it fails.
int rydshift_ignore_sigpipe(void);

/// `execvp` of `file` with `envp` as the environment where it is not null, put back after: the
/// `errno` it failed with.
int rydshift_execvp_in(const char *file, char *const argv[], char *const envp[]);

#if defined(__linux__)

#include <stddef.h>
#include <stdint.h>

/// A time `statx` gives.
typedef struct {
    int64_t tv_sec;
    uint32_t tv_nsec;
} RydshiftStatxTime;

/// What `statx` gives of a file, and whether it gave its birth time.
typedef struct {
    uint32_t stx_blksize;
    uint32_t stx_nlink;
    uint32_t stx_uid;
    uint32_t stx_gid;
    uint16_t stx_mode;
    uint64_t stx_ino;
    uint64_t stx_size;
    uint64_t stx_blocks;
    RydshiftStatxTime stx_atime;
    RydshiftStatxTime stx_btime;
    RydshiftStatxTime stx_ctime;
    RydshiftStatxTime stx_mtime;
    uint32_t stx_rdev_major;
    uint32_t stx_rdev_minor;
    uint32_t stx_dev_major;
    uint32_t stx_dev_minor;
    int has_birth;
} RydshiftStatx;

/// `statx` of `path`, following a link at its end where `follow` is not 0; -1 with `errno` set
/// where it fails.
int rydshift_statx_path(const char *path, int follow, RydshiftStatx *found);

/// `statx` of the open file `descriptor`.
int rydshift_statx_descriptor(int descriptor, RydshiftStatx *found);

/// `statx` of `name` in the open directory `directory`, following no link.
int rydshift_statx_entry(int directory, const char *name, RydshiftStatx *found);

/// The `tv_nsec` that leaves a time as it is in `futimens`.
long rydshift_utime_omit(void);

/// `renameat2` of `from` to `to` that refuses a target that exists; -1 with `errno` set where it
/// fails, `ENOSYS` where the kernel has none.
int rydshift_rename_noreplace(const char *from, const char *to);

/// `POSIX_SPAWN_SETSID`, which glibc declares only for GNU's extensions.
int rydshift_spawn_setsid(void);

/// Whether the calling thread is the process's first.
int rydshift_is_main_thread(void);

/// The XSI `strerror_r`, which Rust's libc binding calls: 0, or an error number.
int rydshift_strerror_r(int code, char *buffer, size_t length);

/// The processors `sched_getaffinity` lets the process run on, as `CPU_COUNT` counts them; -1
/// where the call fails.
int rydshift_affinity_count(void);

#endif

#endif
