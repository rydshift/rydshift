//! tokio in an island: a runtime of several threads whose I/O driver the host's sockets wake, a
//! connection that echoes what it is sent, tasks that sleep and join, and a file written and read
//! through its blocking pool.

use std::io;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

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

/// A runtime of two worker threads, with its I/O and time drivers.
fn runtime() -> io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
}

/// A server task that echoes one message back, and a client that sends it.
pub fn island_echo() -> String {
    set_aside!();
    let echoed = runtime().and_then(|runtime| {
        runtime.block_on(async {
            let listener = TcpListener::bind("127.0.0.1:0").await?;
            let address = listener.local_addr()?;
            let server = tokio::spawn(async move {
                let (mut socket, _) = listener.accept().await?;
                let mut message = Vec::new();
                socket.read_to_end(&mut message).await?;
                socket.write_all(&message).await?;
                io::Result::Ok(message.len())
            });
            let mut client = TcpStream::connect(address).await?;
            client.write_all(b"echoed by a task").await?;
            client.shutdown().await?;
            let mut answer = String::new();
            client.read_to_string(&mut answer).await?;
            let length = server.await.map_err(io::Error::other)??;
            Ok((answer, length))
        })
    });
    shown(echoed)
}

/// Tasks that sleep for different times, joined in the order they were spawned.
pub fn island_sleeps() -> String {
    set_aside!();
    let slept = runtime().map(|runtime| {
        runtime.block_on(async {
            let tasks: Vec<_> = [30_u64, 10, 20]
                .into_iter()
                .map(|milliseconds| {
                    tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(milliseconds)).await;
                        milliseconds
                    })
                })
                .collect();
            let mut joined = Vec::new();
            for task in tasks {
                joined.push(task.await.map_err(|error| error.to_string()));
            }
            joined
        })
    });
    shown(slept)
}

/// A file written and read back through tokio's blocking pool.
pub fn island_file(path: &str) -> String {
    set_aside!();
    let path = path.to_owned();
    let read = runtime().and_then(|runtime| {
        runtime.block_on(async {
            tokio::fs::write(&path, "through the blocking pool").await?;
            let text = tokio::fs::read_to_string(&path).await?;
            tokio::fs::remove_file(&path).await?;
            Ok(text)
        })
    });
    shown(read)
}

/// A file of this run's own under the host's temporary directory.
pub fn island_scratch(name: &str) -> String {
    set_aside!();
    std::env::temp_dir()
        .join(format!("rydshift-{name}-{}", std::process::id()))
        .to_string_lossy()
        .into_owned()
}

pub fn main() {
    println!("echo: {}", island_echo());
    println!("sleeps: {}", island_sleeps());
    println!("file: {}", island_file(&island_scratch("tokio")));
}
