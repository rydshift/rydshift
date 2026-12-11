//! Unix's sockets in an island's standard library, as a program analysed for a unix host has them:
//! `std::os::unix::net`'s streams, listeners and datagrams, over the island's C library, which asks
//! its host for each (`sockets.c`). The `libc` crate the standard library is compiled with is given
//! the Unix family's address, `socketpair`, and an address's storage as large as the C library's.

use std::path::Path;

use super::host_errors::{read, replaced, under, write};
use super::{unchecked, vendored};

/// An edit's file, under its crate's source, the text it replaces, which the file holds once, and
/// what it becomes.
type Edit = (&'static [&'static str], &'static str, &'static str);

const ADDRESS: [&str; 6] = ["std", "src", "os", "unix", "net", "addr.rs"];
const SOCKET: [&str; 7] = ["std", "src", "sys", "net", "connection", "socket", "unix.rs"];

/// What changes in the standard library's source.
pub(super) const EDITS: [Edit; 4] = [
    (
        &ADDRESS,
        "#[cfg(not(unix))]\n#[allow(non_camel_case_types)]\nmod libc {",
        "#[cfg(not(any(unix, target_os = \"wasi\")))]\n#[allow(non_camel_case_types)]\nmod libc {",
    ),
    (
        &SOCKET,
        "    #[cfg(not(any(target_os = \"vxworks\", target_os = \"wasi\")))]\n    pub fn new_pair(",
        "    #[cfg(not(target_os = \"vxworks\"))]\n    pub fn new_pair(",
    ),
    (
        &SOCKET,
        "    #[cfg(not(target_os = \"wasi\"))]\n    pub fn send_with_flags(",
        "    pub fn send_with_flags(",
    ),
    (
        &SOCKET,
        "    #[cfg(not(target_os = \"wasi\"))]\n    pub fn write(&self, buf: &[u8]) -> io::Result<usize> {",
        "    pub fn write(&self, buf: &[u8]) -> io::Result<usize> {",
    ),
];

const P2: [&str; 3] = ["src", "wasi", "p2.rs"];

/// What changes in the `libc` crate's second version of WASI, as the island's C library lays it out.
pub(super) const LIBC: [Edit; 4] = [
    (
        &P2,
        "        pub ss_family: sa_family_t,\n        pub __ss_data: [c_char; 32],\n",
        "        pub ss_family: sa_family_t,\n        pub __ss_data: [c_char; 126],\n",
    ),
    (
        &P2,
        "    pub struct addrinfo {",
        "    #[repr(align(16))]\n    pub struct sockaddr_un {\n        pub sun_family: sa_family_t,\n        pub sun_path: [c_char; 108],\n    }\n\n    pub struct addrinfo {",
    ),
    (
        &P2,
        "pub const AF_INET6: c_int = 2;\n",
        "pub const AF_INET6: c_int = 2;\npub const AF_UNIX: c_int = 3;\n\npub const SOMAXCONN: c_int = 128;\n",
    ),
    (
        &P2,
        "    pub fn listen(socket: c_int, backlog: c_int) -> c_int;\n",
        "    pub fn listen(socket: c_int, backlog: c_int) -> c_int;\n    pub fn socketpair(domain: c_int, type_: c_int, protocol: c_int, sv: *mut c_int) -> c_int;\n",
    ),
];

/// Makes the island's standard library under `library` have unix's sockets.
pub(super) fn unix_sockets(library: &Path) -> Result<(), String> {
    for (parts, from, to) in EDITS {
        let file = under(library, parts);
        write(&file, &replaced(&read(&file)?, (from, to))?)?;
    }
    let libc = vendored(library, "libc")?;
    for (parts, from, to) in LIBC {
        let file = parts.iter().fold(libc.clone(), |path, part| path.join(part));
        write(&file, &replaced(&read(&file)?, (from, to))?)?;
    }
    unchecked(&libc)
}
