//! `io::Write` on the standard streams and their locks: formatted text, bytes and flushes, each
//! write's result, and a lock handed to a function.

use std::io::{StdoutLock, Write};

fn report(out: &mut StdoutLock<'_>, value: u32) -> bool {
    writeln!(out, "value {value:>4}").is_ok()
}

#[expect(
    clippy::explicit_write,
    reason = "the fixture writes to a fresh handle of standard output through io::Write"
)]
pub fn main() {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    writeln!(out, "hello {}", 1).unwrap();
    println!("{}", report(&mut out, 42));
    out.write_all(b"bytes\n").unwrap();
    println!("{}", out.flush().is_ok());
    drop(out);
    write!(std::io::stdout(), "partial ").unwrap();
    std::io::stdout().flush().unwrap();
    println!("line");
    let stderr = std::io::stderr();
    writeln!(stderr.lock(), "to stderr").unwrap();
    std::io::stderr().write_all(b"raw stderr\n").unwrap();
    println!("{}", std::io::stderr().flush().is_ok());
}
