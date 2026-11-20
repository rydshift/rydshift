//! Covers: fixtures::read_buf_counts.
//! Reading into a `BorrowedBuf` through every kind of reader, what its cursor appends, advances
//! and initializes, what `read_to_end` reads of its spare room, the panic of a buffer replaced in
//! the place `with_unfilled_buf` lent, and the panics of a reader of the crate's whose counts pass
//! what it was handed: through `read_to_end`, `read_exact`, a `BufReader`, and `consume` past a
//! slice.

use std::io::{self, BorrowedBuf, BufRead, BufReader, Cursor, Read};
use std::mem::MaybeUninit;

/// A reader of the crate's that claims to have read `claimed` bytes of each buffer.
struct Lying {
    claimed: usize,
}

impl Read for Lying {
    fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
        Ok(self.claimed)
    }
}

fn borrowed() -> io::Result<()> {
    let mut storage = [MaybeUninit::<u8>::uninit(); 6];
    let mut buffer: BorrowedBuf<'_, u8> = BorrowedBuf::from(&mut storage[..]);
    println!(
        "{} {} {} {buffer:?}",
        buffer.capacity(),
        buffer.len(),
        buffer.is_init()
    );
    let mut source: &[u8] = b"abcd";
    source.read_buf(buffer.unfilled())?;
    println!("{:?} {} {:?}", buffer.filled(), buffer.len(), source);
    let mut cursor = Cursor::new(b"efghij".to_vec());
    cursor.read_buf(buffer.unfilled())?;
    println!("{:?} {}", buffer.filled(), cursor.position());
    buffer.clear();
    println!("{} {buffer:?}", buffer.len());
    let mut buffered = BufReader::with_capacity(3, &b"buffered"[..]);
    buffered.read_buf(buffer.unfilled())?;
    println!("{:?} {:?}", buffer.filled(), buffered.buffer());
    let mut chained = (&b"x"[..]).chain(&b"yz"[..]);
    let mut more = [MaybeUninit::<u8>::uninit(); 4];
    let mut target: BorrowedBuf<'_, u8> = BorrowedBuf::from(&mut more[..]);
    chained.read_buf(target.unfilled())?;
    println!("{:?}", target.filled());
    let mut exact = [MaybeUninit::<u8>::uninit(); 2];
    let mut wanted: BorrowedBuf<'_, u8> = BorrowedBuf::from(&mut exact[..]);
    println!(
        "{:?} {:?}",
        (&b"q"[..])
            .read_buf_exact(wanted.unfilled())
            .map_err(|error| error.kind()),
        wanted.filled()
    );
    // A reader of the crate's reads by Rust's default, which initializes the rest first.
    let mut lent = [MaybeUninit::<u8>::uninit(); 5];
    let mut honest: BorrowedBuf<'_, u8> = BorrowedBuf::from(&mut lent[..]);
    Lying { claimed: 2 }.read_buf(honest.unfilled())?;
    println!("{:?} {}", honest.filled(), honest.is_init());
    Ok(())
}

fn cursors() {
    let mut storage = [7_u8; 6];
    let mut buffer: BorrowedBuf<'_, u8> = BorrowedBuf::from(&mut storage[..]);
    let mut cursor = buffer.unfilled();
    println!(
        "{} {} {} {cursor:?}",
        cursor.capacity(),
        cursor.written(),
        cursor.is_init()
    );
    cursor.append(b"ab");
    println!("{} {}", cursor.capacity(), cursor.written());
    let mut again = cursor.reborrow();
    again.advance_checked(1);
    println!("{} {}", again.capacity(), again.written());
    let made = cursor.with_unfilled_buf(|inner| {
        let before = inner.capacity();
        inner.unfilled().append(b"z");
        before
    });
    println!(
        "{made} {} {:?}",
        cursor.written(),
        cursor.ensure_init().len()
    );
    println!("{:?} {}", buffer.filled(), buffer.len());
    let mut fresh = [MaybeUninit::<u8>::uninit(); 3];
    let mut unknown: BorrowedBuf<'_, u8> = BorrowedBuf::from(&mut fresh[..]);
    let mut writing = unknown.unfilled();
    let initialized = writing.ensure_init().to_vec();
    println!("{initialized:?} {}", writing.is_init());
    let from_cursor: BorrowedBuf<'_, u8> = BorrowedBuf::from(writing);
    println!("{from_cursor:?}");
}

fn to_end() -> io::Result<()> {
    let mut read = Vec::with_capacity(4);
    let count = (&b"read to the end"[..]).read_to_end(&mut read)?;
    println!(
        "{count} {:?} {}",
        String::from_utf8_lossy(&read),
        read.capacity() >= count
    );
    let mut text = String::new();
    let read_text = (&b"text"[..]).read_to_string(&mut text);
    println!("{read_text:?} {text:?}");
    Ok(())
}

pub fn main() {
    println!("{:?}", borrowed());
    cursors();
    println!("{:?}", to_end());
}
/// An append of more than the cursor has room for.
pub fn panic_case_cursor_append_past_room() {
    let mut storage = [0_u8; 2];
    let mut buffer: BorrowedBuf<'_, u8> = BorrowedBuf::from(&mut storage[..]);
    buffer.unfilled().append(b"abc");
}

/// A buffer put in the place of the one `with_unfilled_buf` lent.
pub fn panic_case_unfilled_buf_replaced() {
    let mut storage = [0_u8; 2];
    let mut buffer: BorrowedBuf<'_, u8> = BorrowedBuf::from(&mut storage[..]);
    buffer.unfilled().with_unfilled_buf(|inner| {
        *inner = BorrowedBuf::from(vec![0_u8; 1].leak());
    });
}

/// An advance past what is known to be initialized.
pub fn panic_case_cursor_advance_past_init() {
    let mut storage = [MaybeUninit::<u8>::uninit(); 2];
    let mut buffer: BorrowedBuf<'_, u8> = BorrowedBuf::from(&mut storage[..]);
    buffer.unfilled().advance_checked(1);
}

/// A count past the buffer it was handed, through `read_to_end`.
pub fn panic_case_read_to_end_count_past_buffer() {
    let mut read = Vec::new();
    let _ = Lying { claimed: 100_000 }.read_to_end(&mut read);
}

/// The same through `read_exact`.
pub fn panic_case_read_exact_count_past_buffer() {
    let mut buffer = [0_u8; 4];
    let _ = Lying { claimed: 9 }.read_exact(&mut buffer);
}

/// The same through a buffered reader, which fills its buffer from it.
pub fn panic_case_buf_reader_count_past_buffer() {
    let mut reader = BufReader::with_capacity(
        4,
        Lying {
            claimed: usize::MAX,
        },
    );
    let _ = reader.fill_buf();
}

/// Consuming more of a byte slice than it holds.
pub fn panic_case_consume_past_slice() {
    let mut source: &[u8] = b"ab";
    source.consume(3);
}
