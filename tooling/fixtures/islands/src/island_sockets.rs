//! An island's sockets are the host's: a TCP connection over loopback carries bytes both ways and
//! ends when one side shuts down, a datagram arrives from where it was sent, a name resolves as
//! the host resolves it, a read past its timeout fails as the host's does, and a connection to a
//! port no one listens on is refused.

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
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

pub fn main() {
    println!("tcp: {}", island_tcp());
    println!("timeout: {}", island_timeout());
    println!("refused: {}", island_refused());
    println!("udp: {}", island_udp());
    println!("resolved: {}", island_resolve());
}
