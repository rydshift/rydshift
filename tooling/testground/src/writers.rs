//! Covers: fixtures::slice_writer, fixtures::writer_limits, fixtures::io_writers,
//! fixtures::capacity_requests.
//! `io::Write` beyond the standard streams: a crate's writer that takes part of what it is
//! handed, one that takes nothing, one with its own `write_all`, one that over-counts; a vector,
//! a deque and a mutable slice of bytes; the streams through generic code, `&mut`, a box and a
//! trait object. Room asked of a string, a vector, a deque and a heap, and the capacity overflow
//! where it does not fit.

use std::collections::{BinaryHeap, VecDeque};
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

fn fill<W: Write>(out: &mut W) -> usize {
    out.write(b"abc").unwrap_or(0)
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

fn writers() -> io::Result<()> {
    let mut partial = Partial {
        bytes: Vec::new(),
        calls: 0,
        limit: 3,
    };
    report(&mut partial, 42)?;
    println!(
        "{:?} {}",
        String::from_utf8_lossy(&partial.bytes),
        partial.calls
    );
    let mut buffer: Vec<u8> = Vec::new();
    report(&mut buffer, 7)?;
    buffer.write_all(b"tail")?;
    let count = buffer.write(b"abc")?;
    println!(
        "{:?} {count} {}",
        String::from_utf8_lossy(&buffer),
        buffer.len()
    );
    if let Err(error) = Refusing.write_all(b"xy") {
        println!("{:?} {error} {error:?}", error.kind());
    }
    if let Err(error) = write!(Refusing, "z{}", 1) {
        println!("{:?} {error}", error.kind());
    }
    println!("{:?}", Refusing.write_all(b""));
    let mut pieces = Pieces::default();
    write!(pieces, "a{}b{:>3}", 1, 'c')?;
    println!("{:?}", pieces.pieces);
    let stdout = io::stdout();
    report(&mut stdout.lock(), 9)?;
    report(&mut io::stdout(), 10)?;
    report(&mut &stdout, 11)?;
    report(&mut io::stderr().lock(), 12)?;
    println!("{}", io::stdout().write(b"direct\n")?);
    let mut boxed: Box<dyn Write> = Box::new(Vec::new());
    through_object(&mut boxed)?;
    through_object(&mut partial)?;
    let mut boxed_partial = Box::new(Partial {
        bytes: Vec::new(),
        calls: 0,
        limit: 2,
    });
    report(&mut boxed_partial, 3)?;
    println!(
        "{} {:?}",
        partial.calls,
        String::from_utf8_lossy(&boxed_partial.bytes)
    );
    let mut deque: VecDeque<u8> = VecDeque::from(*b"x");
    println!(
        "{} {:?}",
        fill(&mut deque),
        deque.into_iter().collect::<Vec<_>>()
    );
    let mut storage = [0u8; 5];
    let mut slice: &mut [u8] = &mut storage;
    println!("{} {}", fill(&mut slice), slice.len());
    println!(
        "{:?}",
        slice.write_all(b"xyz").map_err(|error| error.kind())
    );
    println!("{} {:?}", slice.len(), slice.write(b"more").ok());
    println!("{storage:?}");
    let mut buffer = [0u8; 4];
    let mut cursor: &mut [u8] = &mut buffer;
    let written = write!(cursor, "{}", 12);
    println!("{written:?} {} {buffer:?}", cursor.len());
    let mut vector = vec![7u8; 3];
    let mut window: &mut [u8] = &mut vector[1..];
    println!(
        "{:?} {:?} {vector:?}",
        window.flush().ok(),
        fill(&mut window)
    );
    Ok(())
}

fn room() {
    let mut text = String::with_capacity(4);
    text.push_str("room");
    text.reserve(16);
    text.reserve_exact(2);
    text.shrink_to_fit();
    text.shrink_to(1);
    let mut values: Vec<u64> = Vec::with_capacity(2);
    values.extend([1, 2, 3]);
    values.reserve(8);
    values.reserve_exact(1);
    values.shrink_to_fit();
    values.shrink_to(0);
    let mut deque: VecDeque<u8> = VecDeque::with_capacity(1);
    deque.extend([4, 5]);
    deque.reserve(3);
    deque.reserve_exact(1);
    deque.shrink_to_fit();
    let mut heap = BinaryHeap::with_capacity(1);
    heap.extend([6, 9, 7]);
    heap.reserve(2);
    heap.shrink_to(0);
    let mut units: Vec<()> = Vec::with_capacity(usize::MAX);
    units.push(());
    units.reserve(1);
    println!(
        "{text} {values:?} {deque:?} {:?} {}",
        heap.peek(),
        units.len()
    );
}

pub fn main() {
    if let Err(error) = writers() {
        println!("unexpected {error}");
    }
    room();
}

pub fn panic_case_formatter_failure() {
    let mut sink = Vec::new();
    let _ = write!(sink, "before {}", Failing);
}

pub fn panic_case_overcounting_writer() {
    let _ = OverCounting.write_all(b"xyz");
}

pub fn panic_case_string_past_isize() {
    let text = String::with_capacity(usize::MAX);
    println!("{text}");
}

pub fn panic_case_string_reserve_overflows() {
    let mut text = String::from("ab");
    text.reserve(usize::MAX);
}

pub fn panic_case_vector_past_isize() {
    let values: Vec<u32> = Vec::with_capacity(usize::MAX);
    println!("{}", values.len());
}

pub fn panic_case_vector_reserve_past_isize() {
    let mut values: Vec<u16> = vec![1];
    values.reserve_exact(usize::MAX);
}

pub fn panic_case_units_reserve_overflows() {
    let mut units: Vec<()> = vec![(), ()];
    units.reserve(usize::MAX);
}

pub fn panic_case_deque_reserve_overflows() {
    let mut deque = VecDeque::from([1_u8, 2]);
    deque.reserve(usize::MAX);
}

pub fn panic_case_heap_past_isize() {
    let heap: BinaryHeap<u64> = BinaryHeap::with_capacity(usize::MAX);
    println!("{}", heap.len());
}
