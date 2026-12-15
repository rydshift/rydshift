// The calls `RydshiftSystem.h` declares, compiled with GNU's extensions.

#if defined(__linux__)

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <sched.h>
#include <spawn.h>
#include <stdio.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <unistd.h>

#include "RydshiftSystem.h"

// Declared by glibc only where GNU's extensions are not asked for, as `strerror_r` is then.
extern int __xpg_strerror_r(int code, char *buffer, size_t length);

static RydshiftStatxTime time_of(struct statx_timestamp time) {
    RydshiftStatxTime converted = {time.tv_sec, time.tv_nsec};
    return converted;
}

static int statx_of(int directory, const char *path, int flags, RydshiftStatx *found) {
    struct statx buffer;
    unsigned int mask = STATX_BASIC_STATS | STATX_BTIME;
    if (statx(directory, path, flags | AT_STATX_SYNC_AS_STAT, mask, &buffer) != 0) return -1;
    found->stx_blksize = buffer.stx_blksize;
    found->stx_nlink = buffer.stx_nlink;
    found->stx_uid = buffer.stx_uid;
    found->stx_gid = buffer.stx_gid;
    found->stx_mode = buffer.stx_mode;
    found->stx_ino = buffer.stx_ino;
    found->stx_size = buffer.stx_size;
    found->stx_blocks = buffer.stx_blocks;
    found->stx_atime = time_of(buffer.stx_atime);
    found->stx_btime = time_of(buffer.stx_btime);
    found->stx_ctime = time_of(buffer.stx_ctime);
    found->stx_mtime = time_of(buffer.stx_mtime);
    found->stx_rdev_major = buffer.stx_rdev_major;
    found->stx_rdev_minor = buffer.stx_rdev_minor;
    found->stx_dev_major = buffer.stx_dev_major;
    found->stx_dev_minor = buffer.stx_dev_minor;
    found->has_birth = (buffer.stx_mask & STATX_BTIME) != 0;
    return 0;
}

int rydshift_statx_path(const char *path, int follow, RydshiftStatx *found) {
    return statx_of(AT_FDCWD, path, follow ? 0 : AT_SYMLINK_NOFOLLOW, found);
}

int rydshift_statx_descriptor(int descriptor, RydshiftStatx *found) {
    return statx_of(descriptor, "", AT_EMPTY_PATH, found);
}

int rydshift_statx_entry(int directory, const char *name, RydshiftStatx *found) {
    return statx_of(directory, name, AT_SYMLINK_NOFOLLOW, found);
}

long rydshift_utime_omit(void) { return UTIME_OMIT; }

int rydshift_rename_noreplace(const char *from, const char *to) {
    return (int)syscall(SYS_renameat2, AT_FDCWD, from, AT_FDCWD, to, RENAME_NOREPLACE);
}

int rydshift_spawn_setsid(void) { return POSIX_SPAWN_SETSID; }

int rydshift_is_main_thread(void) { return getpid() == gettid(); }

int rydshift_strerror_r(int code, char *buffer, size_t length) {
    return __xpg_strerror_r(code, buffer, length);
}

int rydshift_affinity_count(void) {
    cpu_set_t set;
    CPU_ZERO(&set);
    if (sched_getaffinity(0, sizeof(cpu_set_t), &set) != 0) return -1;
    return CPU_COUNT(&set);
}

#endif
