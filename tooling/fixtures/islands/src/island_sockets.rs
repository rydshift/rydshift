//! An island's sockets are the host's: a TCP connection over loopback carries bytes both ways and
//! ends when one side shuts down, a datagram arrives from where it was sent, a name resolves as
//! the host resolves it, a read past its timeout fails as the host's does, and a connection to a
//! port no one listens on is refused. Unix sockets are the host's too: a listener at a path, whose
//! file stays once it closes, and connected pairs of streams and of datagrams.

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
use std::path::PathBuf;
use std::time::Duration;

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

/// What a step gave, or the kind of error it failed with.
fn shown<T: std::fmt::Debug>(result: io::Result<T>) -> String {
    match result {
        Ok(value) => format!("{value:?}"),
        Err(error) => format!("failed: {:?}", error.kind()),
    }
}

/// A connection over loopback: a request, an answer, and the end the answering side shuts down.
pub fn island_tcp() -> String {
    set_aside!();
    let exchanged = (|| -> io::Result<_> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = listener.local_addr()?;
        let mut client = TcpStream::connect(address)?;
        let (mut server, peer) = listener.accept()?;
        client.set_nodelay(true)?;
        client.write_all(b"ping")?;
        let mut request = [0_u8; 4];
        server.read_exact(&mut request)?;
        server.write_all(b"pong")?;
        server.shutdown(Shutdown::Write)?;
        let mut answer = String::new();
        client.read_to_string(&mut answer)?;
        Ok((
            String::from_utf8_lossy(&request).into_owned(),
            answer,
            peer == client.local_addr()?,
            client.peer_addr()? == address,
            client.nodelay()?,
            address.ip().is_loopback(),
        ))
    })();
    shown(exchanged)
}

/// A read with nothing to read, which waits out its timeout.
pub fn island_timeout() -> String {
    set_aside!();
    let waited = (|| -> io::Result<_> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let client = TcpStream::connect(listener.local_addr()?)?;
        let (mut server, _) = listener.accept()?;
        server.set_read_timeout(Some(Duration::from_millis(50)))?;
        let mut byte = [0_u8; 1];
        let read = server.read(&mut byte).map_err(|error| error.kind());
        drop(client);
        let after = server.read(&mut byte)?;
        Ok((read, after, server.read_timeout()?))
    })();
    shown(waited)
}

/// A connection to a port that was listened on and no longer is.
pub fn island_refused() -> String {
    set_aside!();
    let refused = (|| -> io::Result<_> {
        let address = TcpListener::bind("127.0.0.1:0")?.local_addr()?;
        Ok(TcpStream::connect(address)
            .map(|_| ())
            .map_err(|error| error.kind()))
    })();
    shown(refused)
}

/// A connection given a time to be made in: to a port that is listened on, after which the socket
/// has no error, and to one that no longer is.
pub fn island_timed_connection() -> String {
    set_aside!();
    let connected = (|| -> io::Result<_> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = listener.local_addr()?;
        let client = TcpStream::connect_timeout(&address, Duration::from_secs(10))?;
        let error = client.take_error()?.map(|error| error.kind());
        drop(listener);
        let refused = TcpStream::connect_timeout(&address, Duration::from_secs(10))
            .map(|_| ())
            .map_err(|error| (error.kind(), error.to_string()));
        Ok((error, refused))
    })();
    shown(connected)
}

/// A datagram between two sockets on loopback.
pub fn island_udp() -> String {
    set_aside!();
    let sent = (|| -> io::Result<_> {
        let sender = UdpSocket::bind("127.0.0.1:0")?;
        let receiver = UdpSocket::bind("127.0.0.1:0")?;
        let length = sender.send_to(b"datagram", receiver.local_addr()?)?;
        let mut buffer = [0_u8; 32];
        let (read, from) = receiver.recv_from(&mut buffer)?;
        Ok((
            length,
            String::from_utf8_lossy(&buffer[..read]).into_owned(),
            from == sender.local_addr()?,
        ))
    })();
    shown(sent)
}

/// Whether `localhost` resolves to loopback alone, and what a literal address resolves to.
pub fn island_resolve() -> String {
    set_aside!();
    let local = ("localhost", 80)
        .to_socket_addrs()
        .map(|mut addresses| addresses.all(|address| address.ip().is_loopback()));
    let literal = "127.0.0.1:443".to_socket_addrs().map(|addresses| {
        addresses
            .map(|address| address.to_string())
            .collect::<Vec<_>>()
    });
    format!("{} {}", shown(local), shown(literal))
}

/// A path of this run's own for a Unix socket, with nothing at it.
fn socket_path(name: &str) -> io::Result<PathBuf> {
    let path = std::env::temp_dir().join(format!("rydshift-{name}-{}.sock", std::process::id()));
    match std::fs::remove_file(&path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(path),
    }
}

/// A connection to a listener at a path: a request, an answer, the end the answering side shuts
/// down, and the names each side has. The file stays once the listener is gone, and is bound to
/// by no other until it is removed.
pub fn island_unix_stream() -> String {
    set_aside!();
    let exchanged = (|| -> io::Result<_> {
        let path = socket_path("stream")?;
        let listener = UnixListener::bind(&path)?;
        let mut client = UnixStream::connect(&path)?;
        let (mut server, peer) = listener.accept()?;
        client.write_all(b"ping")?;
        let mut request = [0_u8; 4];
        server.read_exact(&mut request)?;
        server.write_all(b"pong")?;
        server.shutdown(Shutdown::Write)?;
        let mut answer = String::new();
        client.read_to_string(&mut answer)?;
        let named = Some(path.as_path());
        let names = (
            listener.local_addr()?.as_pathname() == named,
            client.peer_addr()?.as_pathname() == named,
            server.local_addr()?.as_pathname() == named,
            client.local_addr()?.is_unnamed(),
            peer.is_unnamed(),
        );
        drop(listener);
        let kept = path.exists();
        let again = UnixListener::bind(&path)
            .map(|_| ())
            .map_err(|error| error.kind());
        std::fs::remove_file(&path)?;
        let missing = UnixStream::connect(&path)
            .map(|_| ())
            .map_err(|error| error.kind());
        Ok((
            String::from_utf8_lossy(&request).into_owned(),
            answer,
            names,
            kept,
            again,
            missing,
        ))
    })();
    shown(exchanged)
}

/// A connected pair of streams: bytes each way, the end one side shuts down, a read past its
/// timeout, and a write once the other side is gone.
pub fn island_unix_pair() -> String {
    set_aside!();
    let exchanged = (|| -> io::Result<_> {
        let (mut first, mut second) = UnixStream::pair()?;
        first.write_all(b"hello")?;
        let mut greeting = [0_u8; 5];
        second.read_exact(&mut greeting)?;
        second.write_all(b"back")?;
        second.shutdown(Shutdown::Write)?;
        let mut answer = String::new();
        first.read_to_string(&mut answer)?;
        second.set_read_timeout(Some(Duration::from_millis(50)))?;
        let mut byte = [0_u8; 1];
        let waited = second.read(&mut byte).map_err(|error| error.kind());
        let unnamed = (
            first.local_addr()?.is_unnamed(),
            first.peer_addr()?.is_unnamed(),
        );
        drop(second);
        let broken = first.write(b"gone").map_err(|error| error.kind());
        Ok((
            String::from_utf8_lossy(&greeting).into_owned(),
            answer,
            waited,
            unnamed,
            broken,
        ))
    })();
    shown(exchanged)
}

/// A connected pair of datagram sockets: each datagram arrives whole and alone, one is cut to
/// the buffer it is read into, and a send once the other side is gone is refused.
pub fn island_unix_datagrams() -> String {
    set_aside!();
    let exchanged = (|| -> io::Result<_> {
        let (first, second) = UnixDatagram::pair()?;
        first.send(b"one")?;
        first.send(b"longer datagram")?;
        first.send(b"three")?;
        let mut buffer = [0_u8; 32];
        let read = second.recv(&mut buffer)?;
        let one = buffer.get(..read).map(<[u8]>::to_vec);
        let mut short = [0_u8; 6];
        let cut = second.recv(&mut short)?;
        let last = second.recv(&mut buffer)?;
        second.set_nonblocking(true)?;
        let empty = second.recv(&mut buffer).map_err(|error| error.kind());
        drop(second);
        let refused = first.send(b"lost").map_err(|error| error.kind());
        Ok((
            one,
            cut,
            String::from_utf8_lossy(&short).into_owned(),
            last,
            empty,
            refused,
        ))
    })();
    shown(exchanged)
}

pub fn main() {
    println!("tcp: {}", island_tcp());
    println!("timeout: {}", island_timeout());
    println!("refused: {}", island_refused());
    println!("timed connection: {}", island_timed_connection());
    println!("udp: {}", island_udp());
    println!("resolved: {}", island_resolve());
    println!("unix stream: {}", island_unix_stream());
    println!("unix pair: {}", island_unix_pair());
    println!("unix datagrams: {}", island_unix_datagrams());
}
