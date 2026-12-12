//! Unix's sockets in an island's standard library, as a program analysed for a unix host has them:
//! `std::os::unix::net`'s streams, listeners and datagrams, over the island's C library, which asks
//! its host for each (`sockets.c`). The `libc` crate the standard library is compiled with is given
//! the Unix family's address, `socketpair`, the hop limit of version six's multicasts, the host's
//! name, and an address's storage as large as the C library's.

use std::path::Path;

use super::host_errors::{read, replaced, under, write};
use super::{unchecked, vendored};

/// An edit's file, under its crate's source, the text it replaces, which the file holds once, and
/// what it becomes.
type Edit = (&'static [&'static str], &'static str, &'static str);

const ADDRESS: [&str; 6] = ["std", "src", "os", "unix", "net", "addr.rs"];
const SOCKET: [&str; 7] = [
    "std",
    "src",
    "sys",
    "net",
    "connection",
    "socket",
    "unix.rs",
];
const SOCKETS: [&str; 7] = ["std", "src", "sys", "net", "connection", "socket", "mod.rs"];
const HOST_NAME: [&str; 6] = ["std", "src", "sys", "net", "hostname", "mod.rs"];

/// The condition each of the hop limits of version six is refused under, how many the standard
/// library's sockets have, and what it becomes: an island's host has them.
pub(super) const HOP_LIMITS: (&str, usize, &str) = (
    "all(target_os = \"wasi\", any(target_env = \"p2\", target_env = \"p3\")) => {",
    8,
    "all(target_os = \"wasi\", target_env = \"p3\") => {",
);

/// What changes in the standard library's source.
pub(super) const EDITS: [Edit; 5] = [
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
    (
        &HOST_NAME,
        "    all(target_family = \"unix\", not(target_os = \"espidf\")) => {",
        "    any(target_os = \"wasi\", all(target_family = \"unix\", not(target_os = \"espidf\"))) => {",
    ),
];

const P2: [&str; 3] = ["src", "wasi", "p2.rs"];

/// What changes in the `libc` crate's second version of WASI, as the island's C library lays it out.
pub(super) const LIBC: [Edit; 6] = [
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
    (
        &P2,
        "    pub fn freeaddrinfo(p: *mut addrinfo);\n",
        "    pub fn freeaddrinfo(p: *mut addrinfo);\n    pub fn gethostname(name: *mut c_char, len: size_t) -> c_int;\n",
    ),
    (
        &P2,
        "pub const IPV6_UNICAST_HOPS: c_int = 16;\n",
        "pub const IPV6_UNICAST_HOPS: c_int = 16;\npub const IPV6_MULTICAST_HOPS: c_int = 18;\n",
    ),
];

/// Makes the island's standard library under `library` have unix's sockets.
pub(super) fn unix_sockets(library: &Path) -> Result<(), String> {
    for (parts, from, to) in EDITS {
        let file = under(library, parts);
        write(&file, &replaced(&read(&file)?, (from, to))?)?;
    }
    let sockets = under(library, &SOCKETS);
    let source = read(&sockets)?;
    let (refused, expected, allowed) = HOP_LIMITS;
    let found = source.matches(refused).count();
    if found != expected {
        return Err(format!(
            "rydshift: the island's standard library refuses {found} hop limits of IPv6, where it refused {expected}"
        ));
    }
    write(&sockets, &source.replace(refused, allowed))?;
    let libc = vendored(library, "libc")?;
    for (parts, from, to) in LIBC {
        let file = parts
            .iter()
            .fold(libc.clone(), |path, part| path.join(part));
        write(&file, &replaced(&read(&file)?, (from, to))?)?;
    }
    unchecked(&libc)
}
