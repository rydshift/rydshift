//! Covers: fixtures_islands::island_numbering.
//! An island numbers its C library's constants as the target its program is compiled for does:
//! the `libc` crate's errors, flags, families and options are the program's, an error the host
//! fails with carries the program's number, and a socket's family, type, options and flags each
//! cross to the host and back as the host numbers them.

use std::fs::File;
use std::io;
use std::net::{SocketAddr, UdpSocket};

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

/// The `libc` crate's numbers of names of each family.
pub fn island_constants() -> String {
    set_aside!();
    format!(
        "errors {} {} {} {} {}, open {:#x} {:#x} {:#x} {:#x}, sockets {} {} {} {} {} {}",
        libc::ENOENT,
        libc::EAGAIN,
        libc::EINVAL,
        libc::ECONNREFUSED,
        libc::EADDRINUSE,
        libc::O_NONBLOCK,
        libc::O_CREAT,
        libc::O_APPEND,
        libc::O_CLOEXEC,
        libc::AF_INET,
        libc::AF_INET6,
        libc::SOCK_STREAM,
        libc::SOCK_DGRAM,
        libc::SOL_SOCKET,
        libc::SO_REUSEADDR,
    )
}

/// The number of the error opening a file that is not there fails with, which is the `libc`
/// crate's, and what its kind is.
pub fn island_missing(path: &str) -> String {
    set_aside!();
    match File::open(path) {
        Ok(_) => "opened".to_owned(),
        Err(error) => format!(
            "{:?} {:?} {}",
            error.raw_os_error(),
            error.kind(),
            error.raw_os_error() == Some(libc::ENOENT)
        ),
    }
}

/// An error made of the `libc` crate's number, as the island's standard library reads it.
pub fn island_made() -> String {
    set_aside!();
    let error = io::Error::from_raw_os_error(libc::ECONNREFUSED);
    format!("{:?} {}", error.kind(), error)
}

/// A datagram socket's family, the error it holds, and one sent to itself with its flags.
pub fn island_socket() -> String {
    set_aside!();
    let shown = (|| -> io::Result<_> {
        let socket = UdpSocket::bind("127.0.0.1:0")?;
        let address = socket.local_addr()?;
        socket.set_nonblocking(true)?;
        let waiting = socket
            .recv_from(&mut [0_u8; 4])
            .map_err(|error| error.raw_os_error());
        socket.set_nonblocking(false)?;
        socket.send_to(b"one", address)?;
        let mut peeked = [0_u8; 3];
        let (count, from) = socket.peek_from(&mut peeked)?;
        Ok((
            matches!(address, SocketAddr::V4(_)),
            socket.take_error()?.map(|error| error.raw_os_error()),
            waiting.map(|(count, _)| count),
            count,
            from == address,
            peeked,
        ))
    })();
    format!("{shown:?} {}", libc::EAGAIN)
}

pub fn main() {
    println!("constants: {}", island_constants());
    let missing = std::env::temp_dir().join(format!(
        "rydshift-island-numbering-{}/missing",
        std::process::id()
    ));
    println!("missing: {}", island_missing(&missing.to_string_lossy()));
    let program = File::open(&missing)
        .err()
        .and_then(|error| error.raw_os_error());
    println!("program: {program:?}");
    println!("made: {}", island_made());
    println!("socket: {}", island_socket());
}
