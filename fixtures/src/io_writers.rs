//! `io::Write` beyond the standard streams: a crate's writer that takes part of what it is
//! handed, one that takes nothing, one that writes whole slices itself, a vector of bytes, the
//! streams handed to generic code, writers behind `&mut`, a box and a trait object, and the count
//! `write` gives.

use std::fmt;
use std::io::{self, Write};

struct Partial {
    bytes: Vec<u8>,
    calls: u32,
    limit: usize,
}

impl Write for Partial {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.calls += 1;
        let taken = buf.len().min(self.limit);
        self.bytes
            .extend_from_slice(buf.get(..taken).unwrap_or_default());
        Ok(taken)
    }

    fn flush(&mut self) -> io::Result<()> {
        println!("flushed after {} calls", self.calls);
        Ok(())
    }
}

struct Refusing;

impl Write for Refusing {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        Ok(0)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A writer whose `write_all` is its own, which `write_fmt` writes each piece by.
#[derive(Default)]
struct Pieces {
    pieces: Vec<String>,
}

impl Write for Pieces {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.pieces.push(format!("write {}", buf.len()));
        Ok(buf.len())
    }

    fn write_all(&mut self, buf: &[u8]) -> io::Result<()> {
        self.pieces.push(String::from_utf8_lossy(buf).into_owned());
        Ok(())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct Failing;

impl fmt::Display for Failing {
    fn fmt(&self, _formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        Err(fmt::Error)
    }
}

struct OverCounting;

impl Write for OverCounting {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        Ok(buf.len() + 2)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn report<W: Write>(out: &mut W, value: u32) -> io::Result<()> {
    writeln!(out, "value {value:>4}")?;
    out.write_all(b"raw ")?;
    let written = out.write(b"partial")?;
    writeln!(out, " {written}")?;
    out.flush()
}

fn through_object(out: &mut dyn Write) -> io::Result<()> {
    writeln!(out, "object {}", 1)?;
    let written = out.write(b"abc")?;
    writeln!(out, " {written}")
}

pub fn main() {
    let mut partial = Partial {
        bytes: Vec::new(),
        calls: 0,
        limit: 3,
    };
    report(&mut partial, 42).unwrap();
    println!(
        "{:?} {}",
        String::from_utf8_lossy(&partial.bytes),
        partial.calls
    );

    let mut buffer: Vec<u8> = Vec::new();
    report(&mut buffer, 7).unwrap();
    buffer.write_all(b"tail").unwrap();
    println!("{:?}", String::from_utf8_lossy(&buffer));
    let count = buffer.write(b"abc").unwrap();
    println!("{count} {}", buffer.len());

    let error = Refusing.write_all(b"xy").unwrap_err();
    println!("{:?} {error} {error:?}", error.kind());
    let error = write!(Refusing, "z{}", 1).unwrap_err();
    println!("{:?} {error}", error.kind());
    println!("{:?}", Refusing.write_all(b""));

    let mut pieces = Pieces::default();
    write!(pieces, "a{}b{:>3}", 1, 'c').unwrap();
    println!("{:?}", pieces.pieces);

    let stdout = io::stdout();
    report(&mut stdout.lock(), 9).unwrap();
    report(&mut io::stdout(), 10).unwrap();
    report(&mut &stdout, 11).unwrap();
    report(&mut io::stderr().lock(), 12).unwrap();
    println!("{}", io::stdout().write(b"direct\n").unwrap());

    let mut boxed: Box<dyn Write> = Box::new(Vec::new());
    through_object(&mut boxed).unwrap();
    through_object(&mut partial).unwrap();
    println!("{}", partial.calls);
    let mut boxed_partial = Box::new(Partial {
        bytes: Vec::new(),
        calls: 0,
        limit: 2,
    });
    report(&mut boxed_partial, 3).unwrap();
    println!("{:?}", String::from_utf8_lossy(&boxed_partial.bytes));
}

pub fn panic_case_formatter_failure() {
    let mut sink = Vec::new();
    let _ = write!(sink, "before {}", Failing);
}

pub fn panic_case_overcounting_writer() {
    let _ = OverCounting.write_all(b"xyz");
}
