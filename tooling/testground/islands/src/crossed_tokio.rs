//! Covers: fixtures_islands::island_tokio.
//! tokio in an island: a runtime of several threads whose I/O driver the host's sockets wake, and
//! tasks that sleep and join.

use std::io;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::aside::set_aside;

/// An echo between two tasks over loopback, and sleeping tasks joined in the order they were
/// spawned.
fn echoed() -> io::Result<(String, Vec<u64>)> {
    set_aside!();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await?;
            let mut message = Vec::new();
            socket.read_to_end(&mut message).await?;
            socket.write_all(&message).await
        });
        let mut client = tokio::net::TcpStream::connect(address).await?;
        client.write_all(b"echoed").await?;
        client.shutdown().await?;
        let mut answer = String::new();
        client.read_to_string(&mut answer).await?;
        server.await.map_err(io::Error::other)??;
        let sleeping: Vec<_> = [30_u64, 10, 20]
            .into_iter()
            .map(|milliseconds| {
                tokio::spawn(async move {
                    tokio::time::sleep(Duration::from_millis(milliseconds)).await;
                    milliseconds
                })
            })
            .collect();
        let mut joined = Vec::new();
        for task in sleeping {
            joined.push(task.await.map_err(io::Error::other)?);
        }
        Ok((answer, joined))
    })
}

pub fn main() {
    match echoed() {
        Ok((answer, joined)) => println!("echoed {answer:?}, joined {joined:?}"),
        Err(error) => println!("failed: {:?}", error.kind()),
    }
}
