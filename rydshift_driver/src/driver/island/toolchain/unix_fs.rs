//! Unix's extensions of files in an island's standard library, as a program analysed for a unix
//! host has them: modes a file and a directory are created with, the whole status of a file
//! (`unix_platform_fs.rs.txt`), permissions a copy keeps, and owners set through the island's C
//! library, which its host sets, and a file's locks, which its host takes. No host of an island
//! makes a FIFO or changes its root: `mkfifo` and `chroot` fail as unsupported.

use std::path::Path;

use super::host_errors::{read, replaced, under, write};

/// An edit's file, under the standard library's source, the text it replaces, which the file holds
/// once, and what it becomes.
type Edit = (&'static [&'static str], &'static str, &'static str);

const FS: [&str; 5] = ["std", "src", "sys", "fs", "mod.rs"];
const UNIX: [&str; 5] = ["std", "src", "sys", "fs", "unix.rs"];

/// What changes where, under the standard library's source.
pub(super) const EDITS: [Edit; 14] = [
    (
        &FS,
        "        #[cfg(not(any(target_os = \"fuchsia\", target_os = \"wasi\")))]\n        pub use unix::chroot;",
        "        #[cfg(not(target_os = \"fuchsia\"))]\n        pub use unix::chroot;",
    ),
    (
        &FS,
        "        #[cfg(not(target_os = \"wasi\"))]\n        pub use unix::{chown, fchown, lchown, mkfifo};",
        "        pub use unix::{chown, fchown, lchown, mkfifo};",
    ),
    (
        &UNIX,
        "#[cfg(not(target_os = \"wasi\"))]\npub use crate::os::unix::fs::dirs::{ExtraHomeDirs, ExtraMediaDirs};",
        "pub use crate::os::unix::fs::dirs::{ExtraHomeDirs, ExtraMediaDirs};",
    ),
    (
        &UNIX,
        "#[cfg(target_os = \"wasi\")]\npub use crate::sys::fs::common::{ExtraHomeDirs, ExtraMediaDirs};\n",
        "",
    ),
    (
        &UNIX,
        "    #[cfg(not(target_os = \"wasi\"))]\n    pub fn mode(&self) -> u32 {",
        "    pub fn mode(&self) -> u32 {",
    ),
    (
        &UNIX,
        "    #[cfg(not(target_os = \"wasi\"))]\n    pub fn mode(&mut self, mode: u32) {",
        "    pub fn mode(&mut self, mode: u32) {",
    ),
    (
        &UNIX,
        "    #[cfg(not(target_os = \"wasi\"))]\n    pub fn set_mode(&mut self, mode: u32) {",
        "    pub fn set_mode(&mut self, mode: u32) {",
    ),
    (
        &UNIX,
        "#[cfg(any(target_os = \"espidf\", target_os = \"wasi\"))]\nfn open_to_and_set_permissions(",
        "#[cfg(target_os = \"espidf\")]\nfn open_to_and_set_permissions(",
    ),
    (
        &UNIX,
        "#[cfg(not(any(target_os = \"espidf\", target_os = \"wasi\")))]\nfn open_to_and_set_permissions(",
        "#[cfg(not(target_os = \"espidf\"))]\nfn open_to_and_set_permissions(",
    ),
    // `File::lock`.
    (
        &UNIX,
        "                target_vendor = \"apple\",\n            ) => {\n                cvt(unsafe { libc::flock(self.as_raw_fd(), libc::LOCK_EX) })?;",
        "                target_vendor = \"apple\",\n                target_os = \"wasi\",\n            ) => {\n                cvt(unsafe { flock(self.as_raw_fd(), LOCK_EX) })?;",
    ),
    // `File::lock_shared`.
    (
        &UNIX,
        "                target_vendor = \"apple\",\n            ) => {\n                cvt(unsafe { libc::flock(self.as_raw_fd(), libc::LOCK_SH) })?;",
        "                target_vendor = \"apple\",\n                target_os = \"wasi\",\n            ) => {\n                cvt(unsafe { flock(self.as_raw_fd(), LOCK_SH) })?;",
    ),
    // `File::try_lock`.
    (
        &UNIX,
        "                target_vendor = \"apple\",\n            ) => {\n                let result =\n                    cvt(unsafe { libc::flock(self.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) });",
        "                target_vendor = \"apple\",\n                target_os = \"wasi\",\n            ) => {\n                let result =\n                    cvt(unsafe { flock(self.as_raw_fd(), LOCK_EX | LOCK_NB) });",
    ),
    // `File::try_lock_shared`.
    (
        &UNIX,
        "                target_vendor = \"apple\",\n            ) => {\n                let result =\n                    cvt(unsafe { libc::flock(self.as_raw_fd(), libc::LOCK_SH | libc::LOCK_NB) });",
        "                target_vendor = \"apple\",\n                target_os = \"wasi\",\n            ) => {\n                let result =\n                    cvt(unsafe { flock(self.as_raw_fd(), LOCK_SH | LOCK_NB) });",
    ),
    // `File::unlock`.
    (
        &UNIX,
        "                target_vendor = \"apple\",\n            ) => {\n                cvt(unsafe { libc::flock(self.as_raw_fd(), libc::LOCK_UN) })?;",
        "                target_vendor = \"apple\",\n                target_os = \"wasi\",\n            ) => {\n                cvt(unsafe { flock(self.as_raw_fd(), LOCK_UN) })?;",
    ),
];

/// The owners of files, which the island's C library sets through its host, and what no host of an
/// island makes, added to the file system of the standard library.
pub(super) const OWNERS: &str = r#"
#[cfg(target_os = "wasi")]
pub use hosted_owners::{chown, chroot, fchown, lchown, mkfifo};

#[cfg(target_os = "wasi")]
mod hosted_owners {
    use libc::{c_char, c_int};

    use crate::io;
    use crate::path::Path;
    use crate::sys::cvt;
    use crate::sys::helpers::run_path_with_cstr;

    unsafe extern "C" {
        #[link_name = "chown"]
        fn c_chown(path: *const c_char, owner: libc::uid_t, group: libc::gid_t) -> c_int;
        #[link_name = "fchown"]
        fn c_fchown(fd: c_int, owner: libc::uid_t, group: libc::gid_t) -> c_int;
        #[link_name = "lchown"]
        fn c_lchown(path: *const c_char, owner: libc::uid_t, group: libc::gid_t) -> c_int;
    }

    pub fn chown(path: &Path, uid: u32, gid: u32) -> io::Result<()> {
        run_path_with_cstr(path, &|path| cvt(unsafe { c_chown(path.as_ptr(), uid, gid) }).map(|_| ()))
    }

    pub fn fchown(fd: c_int, uid: u32, gid: u32) -> io::Result<()> {
        cvt(unsafe { c_fchown(fd, uid, gid) })?;
        Ok(())
    }

    pub fn lchown(path: &Path, uid: u32, gid: u32) -> io::Result<()> {
        run_path_with_cstr(path, &|path| cvt(unsafe { c_lchown(path.as_ptr(), uid, gid) }).map(|_| ()))
    }

    pub fn chroot(dir: &Path) -> io::Result<()> {
        let _ = dir;
        Err(io::const_error!(io::ErrorKind::Unsupported, "chroot not supported by the host of an island"))
    }

    pub fn mkfifo(path: &Path, mode: u32) -> io::Result<()> {
        let (_, _) = (path, mode);
        Err(io::const_error!(io::ErrorKind::Unsupported, "mkfifo not supported by the host of an island"))
    }
}
"#;

/// `flock`, which the island's C library asks its host for, and its operations as Linux numbers
/// them, which the five locks of a file take where unix's do.
pub(super) const LOCKS: &str = r#"
#[cfg(target_os = "wasi")]
use hosted_locks::{LOCK_EX, LOCK_NB, LOCK_SH, LOCK_UN, flock};

#[cfg(target_os = "wasi")]
mod hosted_locks {
    use libc::c_int;

    pub const LOCK_SH: c_int = 1;
    pub const LOCK_EX: c_int = 2;
    pub const LOCK_NB: c_int = 4;
    pub const LOCK_UN: c_int = 8;

    unsafe extern "C" {
        pub fn flock(fd: c_int, operation: c_int) -> c_int;
    }
}
"#;

/// The status of a file unix's extensions read, beside unix's own module of them.
pub(super) const PLATFORM_SOURCE: &str = include_str!("unix_platform_fs.rs.txt");

/// Makes the island's standard library under `library` have unix's extensions of files.
pub(super) fn unix_files(library: &Path) -> Result<(), String> {
    for (parts, from, to) in EDITS {
        let file = under(library, parts);
        write(&file, &replaced(&read(&file)?, (from, to))?)?;
    }
    let file = under(library, &UNIX);
    let mut source = read(&file)?;
    source.push_str(OWNERS);
    source.push_str(LOCKS);
    write(&file, &source)?;
    let platform = under(library, &["std", "src", "os", "unix", "platform"]);
    std::fs::create_dir_all(&platform)
        .map_err(|error| format!("cannot create {}: {error}", platform.display()))?;
    write(&platform.join("fs.rs"), PLATFORM_SOURCE)
}
