//! What changes in wasi-libc so that it numbers as the island does: each call into WASI answers
//! the island's error, what compares WASI's answer with WASI's names compares it with the island's,
//! each error the host answers is the island's, and a file's flags cross to WASI as WASI's. `poll`
//! asks for readiness by the names of reading and writing either standard gives them.

use std::path::Path;

use super::super::host_errors::{read, under, write};

/// An edit's file, under wasi-libc's source, the text it replaces, what it becomes, and how often
/// the file holds it.
type CEdit = (&'static [&'static str], &'static str, &'static str, usize);

const REAL: [&str; 3] = ["libc-bottom-half", "sources", "__wasilibc_real.c"];
const ISATTY: [&str; 3] = ["libc-bottom-half", "sources", "isatty.c"];
const PREOPENS: [&str; 3] = ["libc-bottom-half", "sources", "preopens.c"];
const CHDIR: [&str; 3] = ["libc-bottom-half", "sources", "chdir.c"];
const GETCWD: [&str; 3] = ["libc-bottom-half", "sources", "getcwd.c"];
const POSIX: [&str; 3] = ["libc-bottom-half", "sources", "posix.c"];
const IOCTL: [&str; 7] = [
    "libc-bottom-half",
    "cloudlibc",
    "src",
    "libc",
    "sys",
    "ioctl",
    "ioctl.c",
];
const POLL: [&str; 6] = [
    "libc-bottom-half",
    "cloudlibc",
    "src",
    "libc",
    "poll",
    "poll.c",
];
pub(super) const FCNTL: [&str; 6] = [
    "libc-bottom-half",
    "cloudlibc",
    "src",
    "libc",
    "fcntl",
    "fcntl.c",
];
pub(super) const OPENAT: [&str; 6] = [
    "libc-bottom-half",
    "cloudlibc",
    "src",
    "libc",
    "fcntl",
    "openat.c",
];
const ERRNO: [&str; 6] = [
    "libc-bottom-half",
    "cloudlibc",
    "src",
    "libc",
    "errno",
    "errno.c",
];

const ERRNO_HEADER: &str = "#include <errno.h>\n";
const NUMBERED_ERRNO_HEADER: &str = "#include <errno.h>\n#include <wasi/rydshift_numbering.h>\n";
const HOST_ERROR: &str = "    errno = error;";
const NUMBERED_HOST_ERROR: &str = "    errno = __rydshift_errno_from_wasi(error);";

/// What changes, and where.
pub(super) const EDITS: [CEdit; 22] = [
    (
        &REAL,
        "return (uint16_t) ret;",
        "return __rydshift_errno_from_wasi((uint16_t) ret);",
        32,
    ),
    (
        &REAL,
        "return (uint16_t)ret;",
        "return __rydshift_errno_from_wasi((uint16_t)ret);",
        12,
    ),
    (
        &REAL,
        "#include <string.h>\n",
        "#include <string.h>\n#include <wasi/rydshift_numbering.h>\n",
        1,
    ),
    (&ISATTY, "errno = __WASI_ERRNO_NOTTY;", "errno = ENOTTY;", 1),
    (
        &PREOPENS,
        "if (ret == __WASI_ERRNO_BADF)",
        "if (ret == EBADF)",
        1,
    ),
    (
        &IOCTL,
        "errno = event->error;",
        "errno = __rydshift_errno_from_wasi(event->error);",
        1,
    ),
    (&IOCTL, ERRNO_HEADER, NUMBERED_ERRNO_HEADER, 1),
    (
        &POLL,
        "if ((events & POLLRDNORM) != 0) {",
        "if ((events & (POLLIN | POLLRDNORM)) != 0) {",
        1,
    ),
    (
        &POLL,
        "if ((events & POLLWRNORM) != 0) {",
        "if ((events & (POLLOUT | POLLWRNORM)) != 0) {",
        1,
    ),
    (
        &POLL,
        "pollfd->revents |= POLLRDNORM;",
        "pollfd->revents |= pollfd->events & (POLLIN | POLLRDNORM);",
        1,
    ),
    (
        &POLL,
        "pollfd->revents |= POLLWRNORM;",
        "pollfd->revents |= pollfd->events & (POLLOUT | POLLWRNORM);",
        1,
    ),
    (
        &FCNTL,
        "        errno = error;\n        return -1;\n      }\n      return duplicate;",
        "        errno = __rydshift_errno_from_wasi(error);\n        return -1;\n      }\n      return duplicate;",
        1,
    ),
    (
        &FCNTL,
        "      return oflags;\n#elif",
        "      return __rydshift_open_flags_from_wasi(oflags);\n#elif",
        1,
    ),
    (
        &FCNTL,
        "__wasi_fdflags_t fs_flags = flags & 0xfff;",
        "__wasi_fdflags_t fs_flags = __rydshift_status_flags_to_wasi(flags) & 0xfff;",
        1,
    ),
    (&FCNTL, ERRNO_HEADER, NUMBERED_ERRNO_HEADER, 1),
    (
        &OPENAT,
        "int __wasilibc_nocwd_openat_nomode(int fd, const char *path, int oflag) {\n#if defined(__wasip1__)\n",
        "int __wasilibc_nocwd_openat_nomode(int fd, const char *path, int oflag) {\n#if defined(__wasip1__)\n  oflag = __rydshift_open_flags_to_wasi(oflag);\n",
        1,
    ),
    (&OPENAT, ERRNO_HEADER, NUMBERED_ERRNO_HEADER, 1),
    (&CHDIR, HOST_ERROR, NUMBERED_HOST_ERROR, 1),
    (&CHDIR, ERRNO_HEADER, NUMBERED_ERRNO_HEADER, 1),
    (
        &GETCWD,
        "      errno = error;",
        "      errno = __rydshift_errno_from_wasi(error);",
        1,
    ),
    (&GETCWD, ERRNO_HEADER, NUMBERED_ERRNO_HEADER, 1),
    (&POSIX, HOST_ERROR, NUMBERED_HOST_ERROR, 3),
];

/// One more in a file an edit before it changed, whose old text that edit does not touch.
pub(super) const POSIX_HEADER: CEdit = (&POSIX, ERRNO_HEADER, NUMBERED_ERRNO_HEADER, 1);

/// Where cloudlibc asserts that its errors are WASI's, how many assertions it makes, and how each
/// starts.
pub(super) const ASSERTIONS: (&[&str], usize, &str) = (&ERRNO, 76, "static_assert(");

/// Makes each edit in the wasi-libc of `source`.
pub(super) fn edited(source: &Path) -> Result<(), String> {
    for (parts, from, to, times) in EDITS.iter().chain([&POSIX_HEADER]) {
        let file = under(source, parts);
        let text = read(&file)?;
        let found = text.matches(from).count();
        if found != *times {
            return Err(format!(
                "rydshift: the island's {} holds {found} of a text it is numbered at, not {times}: {from}",
                file.display()
            ));
        }
        write(&file, &text.replace(from, to))?;
    }
    let (parts, expected, start) = ASSERTIONS;
    let file = under(source, parts);
    let text = read(&file)?;
    let kept: String = text
        .split_inclusive('\n')
        .filter(|line| !line.starts_with(start))
        .collect();
    let removed = text
        .split_inclusive('\n')
        .filter(|line| line.starts_with(start))
        .count();
    if removed != expected {
        return Err(format!(
            "rydshift: the island's {} makes {removed} assertions of WASI's errors, not {expected}",
            file.display()
        ));
    }
    write(&file, &kept)
}
