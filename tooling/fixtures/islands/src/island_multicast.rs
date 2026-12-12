//! An island's datagram sockets join groups as the host's do: a datagram sent to a group reaches
//! a socket that joined it and none that left, a group joined twice, one never joined, an address
//! that is no group's and an interface that does not exist are each refused with the system's own
//! error, and the limits of hops and the loop of both versions read back as they were set, or are
//! refused where the system refuses them. The system's name and its processors are the host's.

use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, TcpListener, TcpStream, UdpSocket};
use std::time::Duration;

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

/// What a step gave, or the system's number of the error it failed with.
fn shown<T: std::fmt::Debug>(result: io::Result<T>) -> String {
    match result {
        Ok(value) => format!("{value:?}"),
        Err(error) => format!("failed: {:?} {:?}", error.kind(), error.raw_os_error()),
    }
}

const GROUP: Ipv4Addr = Ipv4Addr::new(239, 77, 13, 5);
const OTHER: Ipv4Addr = Ipv4Addr::new(239, 77, 13, 6);
/// An interface no machine has: an address of those kept for documentation.
const NOWHERE: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 1);

/// A datagram sent to a group over loopback, received by a socket that joined it, and then by
/// none, once it left.
pub fn island_group() -> String {
    set_aside!();
    let done = (|| -> io::Result<_> {
        let receiver = UdpSocket::bind("0.0.0.0:0")?;
        receiver.set_read_timeout(Some(Duration::from_secs(5)))?;
        receiver.join_multicast_v4(&GROUP, &Ipv4Addr::LOCALHOST)?;
        let sender = UdpSocket::bind("127.0.0.1:0")?;
        sender.set_multicast_ttl_v4(1)?;
        let port = receiver.local_addr()?.port();
        let sent = sender.send_to(b"to the group", (GROUP, port))?;
        let mut buffer = [0_u8; 32];
        let (read, from) = receiver.recv_from(&mut buffer)?;
        let received = String::from_utf8_lossy(buffer.get(..read).unwrap_or_default()).into_owned();
        let from_sender = from == sender.local_addr()?;
        receiver.leave_multicast_v4(&GROUP, &Ipv4Addr::LOCALHOST)?;
        receiver.set_read_timeout(Some(Duration::from_millis(200)))?;
        sender.send_to(b"to no one", (GROUP, port))?;
        let after = receiver
            .recv_from(&mut buffer)
            .map_err(|error| error.kind());
        Ok((sent, received, from_sender, after.is_err()))
    })();
    shown(done)
}

/// What the system refuses of a group's joining and leaving, of version four.
pub fn island_refused_groups() -> Vec<String> {
    set_aside!();
    let Ok(socket) = UdpSocket::bind("0.0.0.0:0") else {
        return Vec::new();
    };
    let local = Ipv4Addr::LOCALHOST;
    vec![
        shown(socket.join_multicast_v4(&GROUP, &local)),
        shown(socket.join_multicast_v4(&GROUP, &local)),
        shown(socket.leave_multicast_v4(&OTHER, &local)),
        shown(socket.join_multicast_v4(&OTHER, &NOWHERE)),
        shown(socket.leave_multicast_v4(&GROUP, &NOWHERE)),
        shown(socket.join_multicast_v4(&local, &local)),
        shown(socket.leave_multicast_v4(&local, &local)),
        shown(socket.leave_multicast_v4(&GROUP, &local)),
        shown(socket.leave_multicast_v4(&GROUP, &local)),
    ]
}

/// The same of version six, through the interface numbered one, which is loopback's.
pub fn island_refused_groups_v6() -> Vec<String> {
    set_aside!();
    let Ok(socket) = UdpSocket::bind("[::]:0") else {
        return Vec::new();
    };
    let group = Ipv6Addr::new(0xff02, 0, 0, 0, 0, 0, 0x77, 0x13);
    vec![
        shown(socket.join_multicast_v6(&group, 1)),
        shown(socket.join_multicast_v6(&group, 1)),
        shown(socket.join_multicast_v6(&group, 999_999)),
        shown(socket.leave_multicast_v6(&group, 999_999)),
        shown(socket.join_multicast_v6(&Ipv6Addr::LOCALHOST, 0)),
        shown(socket.leave_multicast_v6(&Ipv6Addr::LOCALHOST, 0)),
        shown(socket.leave_multicast_v6(&group, 1)),
        shown(socket.leave_multicast_v6(&group, 1)),
    ]
}

/// The limits and the loop of a datagram socket of version four: what each is at first, what it
/// is set to, and what is refused.
pub fn island_limits() -> Vec<String> {
    set_aside!();
    let Ok(socket) = UdpSocket::bind("127.0.0.1:0") else {
        return Vec::new();
    };
    vec![
        shown(socket.ttl()),
        shown(socket.set_ttl(9).and_then(|()| socket.ttl())),
        shown(socket.set_ttl(0)),
        shown(socket.set_ttl(256)),
        shown(socket.multicast_ttl_v4()),
        shown(
            socket
                .set_multicast_ttl_v4(7)
                .and_then(|()| socket.multicast_ttl_v4()),
        ),
        shown(socket.set_multicast_ttl_v4(256)),
        shown(socket.multicast_loop_v4()),
        shown(
            socket
                .set_multicast_loop_v4(false)
                .and_then(|()| socket.multicast_loop_v4()),
        ),
        shown(socket.set_hop_limit_v6(5)),
        shown(socket.hop_limit_v6()),
    ]
}

/// The limits and the loop of sockets of version six, of a datagram socket, a stream and a
/// listener.
pub fn island_hop_limits() -> Vec<String> {
    set_aside!();
    let sockets = (|| -> io::Result<_> {
        let datagrams = UdpSocket::bind("[::1]:0")?;
        let listener = TcpListener::bind("[::1]:0")?;
        let stream = TcpStream::connect(listener.local_addr()?)?;
        Ok((datagrams, listener, stream))
    })();
    let (datagrams, listener, stream) = match sockets {
        Ok(sockets) => sockets,
        Err(error) => return vec![shown::<()>(Err(error))],
    };
    vec![
        shown(datagrams.hop_limit_v6()),
        shown(
            datagrams
                .set_hop_limit_v6(12)
                .and_then(|()| datagrams.hop_limit_v6()),
        ),
        shown(datagrams.multicast_hop_limit_v6()),
        shown(
            datagrams
                .set_multicast_hop_limit_v6(4)
                .and_then(|()| datagrams.multicast_hop_limit_v6()),
        ),
        shown(datagrams.multicast_loop_v6()),
        shown(
            datagrams
                .set_multicast_loop_v6(false)
                .and_then(|()| datagrams.multicast_loop_v6()),
        ),
        shown(
            listener
                .set_hop_limit_v6(33)
                .and_then(|()| listener.hop_limit_v6()),
        ),
        shown(
            stream
                .set_hop_limit_v6(44)
                .and_then(|()| stream.hop_limit_v6()),
        ),
    ]
}

/// The system's name, and how many threads it runs at once.
pub fn island_system() -> String {
    set_aside!();
    format!(
        "{} {}",
        shown(std::net::hostname()),
        shown(std::thread::available_parallelism())
    )
}

pub fn main() {
    println!("group: {}", island_group());
    println!("refused: {:#?}", island_refused_groups());
    println!("refused of version six: {:#?}", island_refused_groups_v6());
    println!("limits: {:#?}", island_limits());
    println!("hop limits: {:#?}", island_hop_limits());
    println!("system: {}", island_system());
}
