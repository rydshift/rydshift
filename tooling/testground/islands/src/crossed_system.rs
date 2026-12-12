//! Covers: fixtures_islands::island_files, fixtures_islands::island_multicast, fixtures_islands::island_processes, fixtures_islands::island_sockets, fixtures_islands::island_system.
//! An island's files, children and sockets are the host's: what it writes is there to read, a
//! child it starts reads what it pipes and ends as the host's do, and a connection it makes over
//! loopback or a Unix socket's path, or between a pair, carries bytes both ways. A datagram sent to
//! a group reaches who joined it, and the processors are the host's. A function behind a cfg of the
//! system is the one the program has.

use std::io::{self, Read, Seek, SeekFrom, Write};
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream, UdpSocket};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixDatagram, UnixListener, UnixStream};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::aside::set_aside;

/// What a step gave, or the kind of error it failed with.
fn shown<T: std::fmt::Debug>(result: io::Result<T>) -> String {
    match result {
        Ok(value) => format!("{value:?}"),
        Err(error) => format!("failed: {:?}", error.kind()),
    }
}

/// A file written, overwritten in place, given a mode, listed, read back, locked through one open
/// against another and removed with its directory, under a directory of this run's own.
fn files() -> String {
    set_aside!();
    let directory = std::env::temp_dir().join(format!("rydshift-system-{}", std::process::id()));
    let done = (|| -> io::Result<_> {
        std::fs::create_dir_all(directory.join("nested"))?;
        let path = directory.join("nested").join("note.txt");
        let mut file = std::fs::File::create(&path)?;
        file.write_all(b"written in the island")?;
        file.seek(SeekFrom::Start(8))?;
        file.write_all(b"IN")?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640))?;
        let mode = std::fs::metadata(&path)?.permissions().mode() & 0o777;
        let listed: Vec<_> = std::fs::read_dir(directory.join("nested"))?
            .map(|entry| entry.map(|entry| entry.file_name()))
            .collect::<io::Result<_>>()?;
        let text = std::fs::read_to_string(&path)?;
        let missing = std::fs::read(directory.join("absent")).map_err(|error| error.kind());
        let first = std::fs::File::open(&path)?;
        let second = std::fs::File::open(&path)?;
        first.lock()?;
        let excluded = matches!(second.try_lock(), Err(std::fs::TryLockError::WouldBlock));
        drop(first);
        let let_go = second.try_lock().is_ok();
        drop(second);
        std::fs::remove_dir_all(&directory)?;
        Ok((
            format!("{mode:o}"),
            listed,
            text,
            missing,
            (excluded, let_go),
            Path::new(&directory).exists(),
        ))
    })();
    shown(done)
}

/// A child given text through a pipe, one killed, one that ends with a status of its own, and a
/// program that does not exist.
fn children() -> String {
    set_aside!();
    let done = (|| -> io::Result<_> {
        let mut child = Command::new("tr")
            .args(["a-z", "A-Z"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        child
            .stdin
            .take()
            .ok_or(io::ErrorKind::BrokenPipe)?
            .write_all(b"piped")?;
        let mut text = String::new();
        child
            .stdout
            .take()
            .ok_or(io::ErrorKind::BrokenPipe)?
            .read_to_string(&mut text)?;
        let piped = child.wait()?.success();
        let mut sleeping = Command::new("sleep").arg("30").spawn()?;
        sleeping.kill()?;
        let killed = sleeping.wait()?.signal();
        let status = Command::new("sh").args(["-c", "exit 3"]).status()?;
        let missing = Command::new("/nonexistent/program")
            .spawn()
            .map(|_| ())
            .map_err(|error| error.kind());
        Ok((
            text,
            piped,
            killed,
            status.code(),
            status.to_string(),
            missing,
        ))
    })();
    shown(done)
}

/// A connection and a datagram over loopback.
fn sockets() -> String {
    set_aside!();
    let done = (|| -> io::Result<_> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let mut client = TcpStream::connect(listener.local_addr()?)?;
        let (mut server, peer) = listener.accept()?;
        client.write_all(b"ping")?;
        let mut request = [0_u8; 4];
        server.read_exact(&mut request)?;
        server.write_all(b"pong")?;
        server.shutdown(Shutdown::Write)?;
        let mut answer = String::new();
        client.read_to_string(&mut answer)?;
        let sender = UdpSocket::bind("127.0.0.1:0")?;
        let receiver = UdpSocket::bind("127.0.0.1:0")?;
        sender.send_to(b"datagram", receiver.local_addr()?)?;
        let mut buffer = [0_u8; 16];
        let (read, from) = receiver.recv_from(&mut buffer)?;
        Ok((
            String::from_utf8_lossy(&request).into_owned(),
            answer,
            peer == client.local_addr()?,
            buffer.get(..read).map(<[u8]>::to_vec),
            from == sender.local_addr()?,
        ))
    })();
    shown(done)
}

/// A connection over a Unix socket's path, whose file stays once its listener is gone, and pairs
/// of streams and of datagrams.
fn unix_sockets() -> String {
    set_aside!();
    let path = std::env::temp_dir().join(format!("rydshift-crossed-{}.sock", std::process::id()));
    let done = (|| -> io::Result<_> {
        let listener = UnixListener::bind(&path)?;
        let mut client = UnixStream::connect(&path)?;
        let (mut server, _) = listener.accept()?;
        client.write_all(b"ping")?;
        client.shutdown(Shutdown::Write)?;
        let mut request = String::new();
        server.read_to_string(&mut request)?;
        drop(listener);
        let kept = path.exists();
        std::fs::remove_file(&path)?;
        let (mut first, mut second) = UnixStream::pair()?;
        first.write_all(b"pair")?;
        let mut paired = [0_u8; 4];
        second.read_exact(&mut paired)?;
        let (sender, receiver) = UnixDatagram::pair()?;
        sender.send(b"whole")?;
        let mut buffer = [0_u8; 3];
        let cut = receiver.recv(&mut buffer)?;
        Ok((
            request,
            kept,
            String::from_utf8_lossy(&paired).into_owned(),
            cut,
        ))
    })();
    shown(done)
}

/// A datagram sent to a group over loopback, a group joined twice and one never joined, and how
/// many threads the system runs at once.
fn groups() -> String {
    set_aside!();
    let done = (|| -> io::Result<_> {
        let group = Ipv4Addr::new(239, 77, 13, 9);
        let receiver = UdpSocket::bind("0.0.0.0:0")?;
        receiver.set_read_timeout(Some(std::time::Duration::from_secs(5)))?;
        receiver.join_multicast_v4(&group, &Ipv4Addr::LOCALHOST)?;
        let again = receiver.join_multicast_v4(&group, &Ipv4Addr::LOCALHOST);
        let sender = UdpSocket::bind("127.0.0.1:0")?;
        sender.send_to(b"to the group", (group, receiver.local_addr()?.port()))?;
        let mut buffer = [0_u8; 32];
        let (read, _) = receiver.recv_from(&mut buffer)?;
        receiver.leave_multicast_v4(&group, &Ipv4Addr::LOCALHOST)?;
        let left = receiver.leave_multicast_v4(&group, &Ipv4Addr::LOCALHOST);
        Ok((
            String::from_utf8_lossy(buffer.get(..read).unwrap_or_default()).into_owned(),
            again.map_err(|error| error.kind()),
            left.map_err(|error| error.kind()),
            std::thread::available_parallelism()?,
        ))
    })();
    shown(done)
}

#[cfg(unix)]
fn changed(metadata: &std::fs::Metadata) -> Option<bool> {
    use std::os::unix::fs::MetadataExt;
    Some(metadata.ctime() > 0)
}

#[cfg(not(unix))]
fn changed(_metadata: &std::fs::Metadata) -> Option<bool> {
    None
}

/// What the crate is compiled for, and what a function behind it reads of the root directory.
fn system() -> String {
    set_aside!();
    let read = std::fs::metadata("/").map(|root| changed(&root));
    format!(
        "{} {} {} {}",
        cfg!(unix),
        cfg!(any(target_os = "linux", target_os = "macos")),
        cfg!(any(target_os = "wasi", target_family = "wasm")),
        shown(read)
    )
}

pub fn main() {
    println!("files: {}", files());
    println!("children: {}", children());
    println!("sockets: {}", sockets());
    println!("unix sockets: {}", unix_sockets());
    println!("groups: {}", groups());
    println!("system: {}", system());
}
